use crate::{
    BTilePlacement, Error, GatedQueue, ObjectQuads, Result, TilePlacement, TlasBuild, to_word,
};
use branded_id::IdSlice;
use std::{sync::Arc, thread};
use ty_math::TyVector3F64;
use wgpu::{
    AccelerationStructureFlags, AccelerationStructureGeometryFlags,
    AccelerationStructureInstanceFlags, AccelerationStructureUpdateMode, Blas, BlasBuildEntry,
    BlasGeometries, BlasGeometrySizeDescriptors, BlasTriangleGeometry,
    BlasTriangleGeometrySizeDescriptor, BufferUsages, CommandEncoderDescriptor,
    CreateBlasDescriptor, CreateTlasDescriptor, Device, IndexFormat, PollType, Tlas, TlasInstance,
    VertexFormat,
    util::{BufferInitDescriptor, DeviceExt},
};

/// The most quads whose structures build in one submit. The scratch space
/// of every structure a submit builds lives until the submit ends. It
/// takes about as many bytes as the structures.
const BATCH: usize = 250_000;

/// A scene's placements as a TLAS for a hardware ray query. Each object's
/// BLAS holds its quads as two triangles each, so a hit's primitive halves
/// to its quad among its object's. An instance holds its object's first
/// quad among the scene's as its custom data. An object with no quad has
/// no instance.
///
/// The structures build on a thread of their own. The thread builds the
/// BLASes a batch of objects at a time and waits on each batch. It submits
/// the TLAS's build to `queue` last and ends without waiting on it. The
/// thread errs if a batch's submit or its wait fails.
///
/// The device must have ray queries. Panics unless the scene's quads
/// number under 2^24.
pub fn quad_tlas(
    device: &Device,
    queue: &GatedQueue,
    quads: Vec<ObjectQuads>,
    placements: &IdSlice<BTilePlacement, TilePlacement>,
) -> TlasBuild {
    let mut total = 0;

    let first_quads: Vec<_> = (quads.iter())
        .map(|object| {
            let first = (!object.faces.is_empty()).then(|| to_word(total));

            total += object.faces.len();

            first
        })
        .collect();

    assert!(total < 1 << 24, "a scene's quads number under 2^24");

    let blases: Vec<_> = (quads.iter())
        .map(|object| {
            if object.faces.is_empty() {
                return None;
            }

            let size = BlasTriangleGeometrySizeDescriptor {
                vertex_format: VertexFormat::Float32x3,
                vertex_count: to_word(object.positions.len()),
                index_format: Some(IndexFormat::Uint32),
                index_count: Some(to_word(object.indices.len())),
                flags: AccelerationStructureGeometryFlags::OPAQUE,
            };

            let blas = device.create_blas(
                &CreateBlasDescriptor {
                    label: Some("quads"),
                    flags: AccelerationStructureFlags::PREFER_FAST_TRACE,
                    update_mode: AccelerationStructureUpdateMode::Build,
                },
                BlasGeometrySizeDescriptors::Triangles {
                    descriptors: vec![size.clone()],
                },
            );

            Some((blas, size))
        })
        .collect();

    let instanced: Vec<_> = placements
        .iter()
        .filter(|placed| blases[placed.object.to_usize()].is_some())
        .collect();

    let mut tlas = device.create_tlas(&CreateTlasDescriptor {
        label: Some("placements"),
        max_instances: to_word(instanced.len().max(1)),
        flags: AccelerationStructureFlags::PREFER_FAST_TRACE,
        update_mode: AccelerationStructureUpdateMode::Build,
    });

    for (slot, TilePlacement { object, transform }) in instanced.into_iter().enumerate() {
        let object = object.to_usize();

        // Grid cells to world: rotation times scale, then position.
        let columns = [TyVector3F64::X, TyVector3F64::Y, TyVector3F64::Z]
            .map(|axis| transform.rotation * axis);
        let scale = transform.scale.to_array();
        let position = transform.position.to_array();
        let mut rows = [0.0; 12];

        for row in 0..3 {
            for column in 0..3 {
                rows[row * 4 + column] = (columns[column].to_array()[row] * scale[column]) as f32;
            }

            rows[row * 4 + 3] = position[row] as f32;
        }

        let (blas, _) = blases[object].as_ref().expect("the object has quads");

        tlas[slot] = Some(TlasInstance::new(
            blas,
            rows,
            first_quads[object].expect("the object has quads"),
            0xff,
            0,
            AccelerationStructureInstanceFlags::empty(),
        ));
    }

    let tlas = Arc::new(tlas);

    let thread = {
        let (device, queue, tlas) = (device.clone(), queue.clone(), Arc::clone(&tlas));

        thread::spawn(move || build(&device, &queue, &quads, &blases, &tlas))
    };

    TlasBuild::new(tlas, thread)
}

/// A BLAS and the sizes it was made for.
type SizedBlas = (Blas, BlasTriangleGeometrySizeDescriptor);

/// Builds each of `blases` from its object's quads, a batch at a time, then
/// `tlas`.
fn build(
    device: &Device,
    queue: &GatedQueue,
    quads: &[ObjectQuads],
    blases: &[Option<SizedBlas>],
    tlas: &Tlas,
) -> Result<()> {
    let mut first = 0;

    while first < quads.len() {
        let rest = &quads[first..];
        let mut count = rest[0].faces.len();

        // A batch holds one object at least, however many its quads.
        let objects = 1
            + (rest[1..].iter())
                .take_while(|object| {
                    count += object.faces.len();

                    count <= BATCH
                })
                .count();

        let batch = first..first + objects;

        blas_batch(device, queue, &quads[batch.clone()], &blases[batch])?;

        first += objects;
    }

    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
        label: Some("quad structures"),
    });

    encoder.build_acceleration_structures([], [tlas]);
    queue.submit([encoder.finish()]);

    Ok(())
}

/// Builds the BLAS of each of `objects` that holds a quad, `blases` beside
/// them, in one submit and waits on it.
fn blas_batch(
    device: &Device,
    queue: &GatedQueue,
    objects: &[ObjectQuads],
    blases: &[Option<SizedBlas>],
) -> Result<()> {
    let init = |label, contents: &[u8]| {
        device.create_buffer_init(&BufferInitDescriptor {
            label: Some(label),
            contents,
            usage: BufferUsages::BLAS_INPUT,
        })
    };

    let inputs: Vec<_> = (objects.iter().zip(blases))
        .filter_map(|(object, blas)| {
            let (blas, size) = blas.as_ref()?;

            let positions: Vec<_> = (object.positions.iter())
                .flat_map(|position| position.to_array())
                .collect();

            let vertices = init("quad vertices", bytemuck::cast_slice(&positions));
            let indices = init("quad indices", bytemuck::cast_slice(&object.indices));

            Some((blas, size, vertices, indices))
        })
        .collect();

    if inputs.is_empty() {
        return Ok(());
    }

    let entries: Vec<_> = (inputs.iter())
        .map(|(blas, size, vertices, indices)| BlasBuildEntry {
            blas,
            geometry: BlasGeometries::TriangleGeometries(vec![BlasTriangleGeometry {
                size,
                vertex_buffer: vertices,
                first_vertex: 0,
                vertex_stride: 12,
                index_buffer: Some(indices),
                first_index: Some(0),
                transform_buffer: None,
                transform_buffer_offset: None,
            }]),
        })
        .collect();

    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
        label: Some("quad structures"),
    });

    encoder.build_acceleration_structures(&entries, []);

    let submitted = queue.submit([encoder.finish()]).ok_or(Error::Submit)?;

    device
        .poll(PollType::Wait {
            submission_index: Some(submitted),
            timeout: None,
        })
        .map_err(Error::Poll)?;

    Ok(())
}

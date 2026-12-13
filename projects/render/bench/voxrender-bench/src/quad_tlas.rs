use crate::{
    BTilePlacement, Error, GatedQueue, ObjectQuads, Result, TilePlacement, TlasBuild, to_word,
};
use branded_id::IdSlice;
use std::thread;
use ty_math::TyVector3F64;
use wgpu::{
    AccelerationStructureFlags, AccelerationStructureGeometryFlags,
    AccelerationStructureUpdateMode, Blas, BlasBuildEntry, BlasGeometries,
    BlasGeometrySizeDescriptors, BlasTriangleGeometry, BlasTriangleGeometrySizeDescriptor,
    BufferUsages, CommandEncoderDescriptor, CreateBlasDescriptor, CreateTlasDescriptor, Device,
    IndexFormat, PollType, SubmissionIndex, VertexFormat,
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
/// The BLASes build on a thread of their own, a batch of objects at a
/// time. The thread waits on each batch, then compacts the batch's BLASes
/// and waits on the copies. It errs if a submit or a wait fails, or if a
/// BLAS does not become ready for compaction.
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

    let instances: Vec<_> = (placements.iter())
        .filter_map(|TilePlacement { object, transform }| {
            let object = object.to_usize();
            let first = first_quads[object]?;

            // Grid cells to world: rotation times scale, then position.
            let columns = [TyVector3F64::X, TyVector3F64::Y, TyVector3F64::Z]
                .map(|axis| transform.rotation * axis);
            let scale = transform.scale.to_array();
            let position = transform.position.to_array();
            let mut rows = [0.0; 12];

            for row in 0..3 {
                for column in 0..3 {
                    rows[row * 4 + column] =
                        (columns[column].to_array()[row] * scale[column]) as f32;
                }

                rows[row * 4 + 3] = position[row] as f32;
            }

            Some((object, rows, first))
        })
        .collect();

    let tlas = device.create_tlas(&CreateTlasDescriptor {
        label: Some("placements"),
        max_instances: to_word(instances.len().max(1)),
        flags: AccelerationStructureFlags::PREFER_FAST_TRACE,
        update_mode: AccelerationStructureUpdateMode::Build,
    });

    let thread = {
        let (device, queue) = (device.clone(), queue.clone());

        thread::spawn(move || blases(&device, &queue, &quads))
    };

    TlasBuild::new(tlas, instances, thread)
}

/// Each object's BLAS, which an object with no quad lacks.
fn blases(device: &Device, queue: &GatedQueue, quads: &[ObjectQuads]) -> Result<Vec<Option<Blas>>> {
    let mut blases = Vec::with_capacity(quads.len());

    while blases.len() < quads.len() {
        let rest = &quads[blases.len()..];
        let mut count = rest[0].faces.len();

        // A batch holds one object at least, however many its quads.
        let objects = 1
            + (rest[1..].iter())
                .take_while(|object| {
                    count += object.faces.len();

                    count <= BATCH
                })
                .count();

        blases.extend(blas_batch(device, queue, &rest[..objects])?);
    }

    Ok(blases)
}

/// Builds the BLAS of each of `objects` that holds a quad in one submit and
/// waits on it, then compacts the BLASes.
fn blas_batch(
    device: &Device,
    queue: &GatedQueue,
    objects: &[ObjectQuads],
) -> Result<Vec<Option<Blas>>> {
    let init = |label, contents: &[u8]| {
        device.create_buffer_init(&BufferInitDescriptor {
            label: Some(label),
            contents,
            usage: BufferUsages::BLAS_INPUT,
        })
    };

    let built: Vec<_> = (objects.iter())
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
                    flags: AccelerationStructureFlags::PREFER_FAST_TRACE
                        | AccelerationStructureFlags::ALLOW_COMPACTION,
                    update_mode: AccelerationStructureUpdateMode::Build,
                },
                BlasGeometrySizeDescriptors::Triangles {
                    descriptors: vec![size.clone()],
                },
            );

            let positions: Vec<_> = (object.positions.iter())
                .flat_map(|position| position.to_array())
                .collect();

            let vertices = init("quad vertices", bytemuck::cast_slice(&positions));
            let indices = init("quad indices", bytemuck::cast_slice(&object.indices));

            Some((blas, size, vertices, indices))
        })
        .collect();

    let entries: Vec<_> = (built.iter().flatten())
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

    if entries.is_empty() {
        return Ok(built.iter().map(|_| None).collect());
    }

    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
        label: Some("quad structures"),
    });

    encoder.build_acceleration_structures(&entries, []);

    let submitted = queue.submit([encoder.finish()]).ok_or(Error::Submit)?;

    wait(device, submitted)?;

    drop(entries);

    let built: Vec<_> = (built.into_iter())
        .map(|built| built.map(|(blas, ..)| blas))
        .collect();

    // A built BLAS becomes ready at the device's next poll.
    for blas in built.iter().flatten() {
        blas.prepare_compaction_async(|_| ());
    }

    device.poll(PollType::Poll).map_err(Error::Poll)?;

    if !built.iter().flatten().all(Blas::ready_for_compaction) {
        return Err(Error::Compact);
    }

    // A compaction's copy waits for the queue's next submit. A TLAS built
    // behind a copy can trace the wrong faces on Metal, as wgpu's issue
    // 9215 has it, so the batch waits on the copies.
    let compacted: Vec<_> = (built.iter())
        .map(|blas| (blas.as_ref()).map(|blas| queue.ungated().compact_blas(blas)))
        .collect();

    let submitted = queue.submit([]).ok_or(Error::Submit)?;

    wait(device, submitted)?;

    Ok(compacted)
}

/// Waits on `submitted`.
fn wait(device: &Device, submitted: SubmissionIndex) -> Result<()> {
    device
        .poll(PollType::Wait {
            submission_index: Some(submitted),
            timeout: None,
        })
        .map_err(Error::Poll)?;

    Ok(())
}

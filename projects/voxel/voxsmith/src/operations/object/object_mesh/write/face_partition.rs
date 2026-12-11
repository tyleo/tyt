use crate::{
    Error, Result,
    operations::object::{ArrayDomain, Atlases, Landing, MeshElement, MeshRecord, ProgramRun},
};
use branded_id::{IdVec, U32Id};
use meshdoc::BMeshPrimitive;
use vox_value_language::Components;

/// The faces each primitive draws. The selects route every face to exactly
/// one primitive.
pub struct FacePartition {
    faces: IdVec<BMeshPrimitive, Vec<usize>>,
}

impl FacePartition {
    /// Routes `geometry`'s faces by the selects `run` evaluated, each read at
    /// the faces with lower domains climbing in.
    pub(crate) fn derive(
        record: &MeshRecord,
        run: &ProgramRun<'_>,
        atlases: &Atlases<'_>,
    ) -> Result<Self> {
        let mut faces: IdVec<BMeshPrimitive, Vec<usize>> =
            IdVec::from_vec(vec![Vec::new(); record.primitives.len()]);

        let mut takers: Vec<Option<U32Id<BMeshPrimitive>>> =
            vec![None; atlases.cell_count(ArrayDomain::Face)];

        for checked in run.destinations {
            let destination = &checked.destination;

            if destination.landing != Landing::Select {
                continue;
            }

            let MeshElement::PrimitiveSelect { primitive_id } = destination.element else {
                unreachable!("a select destination rises from a primitive's select");
            };

            let value = run.value(checked)?;

            let Components::Bool(entries) = value.components() else {
                unreachable!("the destinations checked a select is a bool");
            };

            for (face, taker) in takers.iter_mut().enumerate() {
                let entry =
                    atlases.cell_entry(ArrayDomain::Face, value.domain(), face, |left, right| {
                        entries[left] == entries[right]
                    });

                if !entries[entry] {
                    continue;
                }

                if let Some(other_id) = *taker {
                    return Err(Error::mesh_record(
                        destination.element.clone(),
                        format!("takes face {face}, which primitive {other_id} takes too"),
                    ));
                }

                *taker = Some(primitive_id);
                faces[primitive_id.to_usize_id()].push(face);
            }
        }

        if let Some(face) = takers.iter().position(Option::is_none) {
            return Err(Error::mesh_record(
                MeshElement::Primitives,
                format!("leaves face {face} to no primitive, as no select takes it"),
            ));
        }

        Ok(FacePartition { faces })
    }

    /// The faces primitive `primitive_id` draws, in emission order.
    pub(crate) fn faces(&self, primitive_id: U32Id<BMeshPrimitive>) -> &[usize] {
        &self.faces[primitive_id.to_usize_id()]
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Error,
        operations::object::{
            ArrayDomain, Atlases, CheckedRecord, Computation, ComputedBinding, FacePartition,
            MeshElement, MeshRecord, Method, PrimitiveRecord, Swatches, TextureShape,
        },
    };
    use branded_id::{IdRange, IdVec, U32Id};
    use ty_math::TyVector3U32;
    use voxcore::{VoxMain, VoxObject, VoxPalette, VoxValuePool, material::METALLIC};
    use voxsurface::mesh_grid;

    /// A main whose one palette carries `metallic`, and a 2x1x1 bar painted
    /// with its two materials.
    fn painted() -> (VoxMain, VoxObject) {
        let mut main: VoxMain = VoxMain::default();
        let metals = main.retain_value_pool(VoxValuePool::float(vec![1.0, 0.0]).unwrap());

        let mut palette = VoxPalette::default();
        palette
            .retain_property(METALLIC.to_owned(), metals)
            .unwrap();
        let material_ids = [
            palette.retain_material(vec![U32Id::from_u32(0)]).unwrap(),
            palette.retain_material(vec![U32Id::from_u32(1)]).unwrap(),
        ];
        let palette_id = main.retain_palette(palette).unwrap();

        let mut object = VoxObject::new("bar".to_owned(), TyVector3U32::new(2, 1, 1)).unwrap();
        object.retain_layer(palette_id).unwrap();
        for (x, material_id) in (0..).zip(material_ids) {
            let voxel_id = object.voxel_id(TyVector3U32::new(x, 0, 0)).unwrap();
            object.retain_voxel(voxel_id, &[material_id]).unwrap();
        }

        (main, object)
    }

    /// The culled bar's faces routed by `selects` under `program`, or the
    /// element the check or the routing fails on.
    fn routed(program: &str, selects: &[&str]) -> Result<Vec<Vec<usize>>, MeshElement> {
        let (main, object) = painted();
        let swatches = Swatches::resolve(&main, &object).unwrap();
        let culled = mesh_grid(&object, Method::Culled);
        let record = MeshRecord {
            method: Method::Culled,
            texture_shape: TextureShape::Pot,
            scene_scale: 1.0,
            computed_bindings: vec![
                ComputedBinding {
                    name: "ao".to_owned(),
                    computation: Computation::Occlusion,
                },
                ComputedBinding {
                    name: "faceIndex".to_owned(),
                    computation: Computation::Index(ArrayDomain::Face),
                },
            ],
            program: program.to_owned(),
            materials: IdVec::default(),
            primitives: IdVec::from_vec(
                selects
                    .iter()
                    .map(|&select| PrimitiveRecord::new(None, select.to_owned()))
                    .collect(),
            ),
            files: Vec::new(),
            mesh_extras: Vec::new(),
        };
        let partition = CheckedRecord::check(&swatches, &record).and_then(|checked_record| {
            let run = checked_record.run(&object, &swatches, &culled)?;
            let atlases = Atlases::new(TextureShape::Pot, &swatches, &culled);
            FacePartition::derive(&record, &run, &atlases)
        });

        match partition {
            Ok(partition) => Ok(IdRange::from_len(selects.len())
                .map(|primitive_id| partition.faces(primitive_id).to_vec())
                .collect()),

            Err(Error::MeshRecord { element, .. }) => Err(element),

            Err(error) => panic!("expected a record error, got {error}"),
        }
    }

    #[test]
    fn each_select_takes_its_faces_and_lower_domains_climb_in() {
        let faces = routed(
            "shiny = metallic > 0; dull = !shiny; low = faceIndex < 5u32;",
            &["shiny", "dull && !low", "dull && low"],
        )
        .unwrap();

        // The culled bar's ten faces alternate between its two voxels. The
        // face bool splits the dull voxel's five again.
        assert_eq!(faces, [vec![0, 2, 4, 6, 8], vec![5, 7, 9], vec![1, 3]]);
    }

    #[test]
    fn an_unclaimed_or_twice_claimed_face_errors() {
        assert_eq!(routed("", &["false"]).unwrap_err(), MeshElement::Primitives);
        assert_eq!(
            routed("shiny = metallic > 0;", &["true", "shiny"]).unwrap_err(),
            MeshElement::PrimitiveSelect {
                primitive_id: U32Id::from_u32(1)
            }
        );
    }

    #[test]
    fn a_select_that_is_no_face_bool_errors() {
        for select in ["metallic", "ao > 0.5"] {
            assert_eq!(
                routed("", &[select]).unwrap_err(),
                MeshElement::PrimitiveSelect {
                    primitive_id: U32Id::from_u32(0)
                },
                "{select}"
            );
        }
    }
}

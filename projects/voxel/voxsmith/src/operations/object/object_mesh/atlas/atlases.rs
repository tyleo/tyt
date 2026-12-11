use crate::{
    Result,
    operations::object::{ArrayDomain, AtlasLayout, MeshGeometry, Swatches, TextureShape},
};
use branded_id::UsizeId;
use ty_math::TyVector2F64;
use vox_value_language::Domain;

/// The atlases over one geometry, each laid out on demand, and each face's
/// cell on them.
pub struct Atlases<'a> {
    shape: TextureShape,

    swatches: &'a Swatches<'a>,

    geometry: &'a MeshGeometry,
}

impl<'a> Atlases<'a> {
    /// The atlases of `shape` over `geometry` whose faces draw from `swatches`.
    pub(crate) fn new(
        shape: TextureShape,
        swatches: &'a Swatches<'a>,
        geometry: &'a MeshGeometry,
    ) -> Self {
        Atlases {
            shape,
            swatches,
            geometry,
        }
    }

    /// The cells on the `domain` atlas.
    pub(crate) fn cell_count(&self, domain: ArrayDomain) -> usize {
        match domain {
            ArrayDomain::Corner | ArrayDomain::Face => self.geometry.quad_count(),
            ArrayDomain::Swatch => self.swatches.count(),
            ArrayDomain::Voxel => self.swatches.voxel_swatch_ids().len(),
        }
    }

    /// The `domain` atlas's layout.
    pub(crate) fn layout(&self, domain: ArrayDomain) -> Result<AtlasLayout> {
        AtlasLayout::shape(domain, self.cell_count(domain), self.shape)
    }

    /// The one entry of a `value_domain` value that `cell` of the `domain`
    /// atlas reads. The merge rules keep a cell's pieces to entries that
    /// `agree`.
    pub(crate) fn cell_entry(
        &self,
        domain: ArrayDomain,
        value_domain: Domain,
        cell: usize,
        agree: impl Fn(usize, usize) -> bool,
    ) -> usize {
        let mut entries = self.cell_entries(domain, value_domain, cell).into_iter();

        let entry = entries.next().expect("a cell reads an entry");

        assert!(
            entries.all(|other| agree(entry, other)),
            "a cell's pieces agree on the entry it reads"
        );

        entry
    }

    /// The entries of a `value_domain` value that `cell` of the `domain` atlas
    /// reads, one per voxel piece where a face climbs a lower value in. A
    /// corner value reads by texel.
    fn cell_entries(&self, domain: ArrayDomain, value_domain: Domain, cell: usize) -> Vec<usize> {
        let swatch_of = |voxel_entry: usize| {
            self.swatches.voxel_swatch_ids()[UsizeId::from_usize(voxel_entry)]
                .to_usize_id()
                .to_usize()
        };

        match (value_domain, domain) {
            (Domain::Plain, _) => vec![0],

            (Domain::Swatch, ArrayDomain::Swatch)
            | (Domain::Voxel, ArrayDomain::Voxel)
            | (Domain::Face, ArrayDomain::Corner | ArrayDomain::Face) => vec![cell],

            (Domain::Swatch, ArrayDomain::Voxel) => vec![swatch_of(cell)],

            (Domain::Swatch | Domain::Voxel, ArrayDomain::Corner | ArrayDomain::Face) => {
                self.geometry.face_cells[cell]
                    .iter()
                    .map(|&voxel_id| {
                        let voxel_entry = self
                            .swatches
                            .voxel_entry_id(voxel_id)
                            .to_usize_id()
                            .to_usize();

                        match value_domain {
                            Domain::Swatch => swatch_of(voxel_entry),
                            _ => voxel_entry,
                        }
                    })
                    .collect()
            }

            (Domain::Corner, _)
            | (Domain::Face, ArrayDomain::Swatch | ArrayDomain::Voxel)
            | (Domain::Voxel, ArrayDomain::Swatch) => {
                unreachable!("a cell reads a value at or below its atlas")
            }
        }
    }

    /// The cell face `face` occupies on the `domain` atlas. The merge rules
    /// keep a face on the swatch atlas to one swatch and a face on the voxel
    /// atlas to one voxel.
    fn cell(&self, domain: ArrayDomain, face: usize) -> usize {
        match domain {
            ArrayDomain::Corner | ArrayDomain::Face => face,

            ArrayDomain::Swatch | ArrayDomain::Voxel => {
                self.cell_entry(ArrayDomain::Face, domain.into(), face, |left, right| {
                    left == right
                })
            }
        }
    }

    /// One UV per vertex of `faces` on the `domain` atlas.
    pub(crate) fn uvs(&self, domain: ArrayDomain, faces: &[usize]) -> Result<Vec<TyVector2F64>> {
        let layout = self.layout(domain)?;

        Ok(faces
            .iter()
            .flat_map(|&face| {
                let cell = self.cell(domain, face);
                (0..4).map(move |corner| layout.uv(cell, corner))
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        operations::object::{ArrayDomain, Atlases, Method, Swatches, TextureShape},
        test_utilities::live_object,
    };
    use ty_math::TyVector2F64;
    use voxcore::VoxMain;
    use voxsurface::mesh_grid;

    #[test]
    fn each_atlas_counts_its_own_cells_and_places_every_vertex() {
        let main: VoxMain = VoxMain::default();
        let object = live_object([2, 1, 1], &[[0, 0, 0], [1, 0, 0]]);
        let swatches = Swatches::resolve(&main, &object).unwrap();
        let culled = mesh_grid(&object, Method::Culled);
        let atlases = Atlases::new(TextureShape::Pot, &swatches, &culled);
        let faces: Vec<usize> = (0..culled.quad_count()).collect();

        // One swatch, two voxels, ten faces, and ten corner blocks.
        for (domain, width, height) in [
            (ArrayDomain::Corner, 8, 8),
            (ArrayDomain::Face, 4, 4),
            (ArrayDomain::Swatch, 1, 1),
            (ArrayDomain::Voxel, 2, 2),
        ] {
            let layout = atlases.layout(domain).unwrap();
            assert_eq!(
                (layout.width(), layout.height()),
                (width, height),
                "{domain}"
            );
            assert_eq!(atlases.uvs(domain, &faces).unwrap().len(), 40, "{domain}");
        }

        // Every face of the one swatch reads its one texel.
        assert!(
            atlases
                .uvs(ArrayDomain::Swatch, &faces)
                .unwrap()
                .iter()
                .all(|&uv| uv == TyVector2F64::new(0.5, 0.5))
        );

        // The last face sits at cell 9 of the face atlas, and its corners
        // go around cell 9's block on the corner atlas.
        assert_eq!(
            atlases.uvs(ArrayDomain::Face, &faces).unwrap()[36],
            TyVector2F64::new(0.375, 0.625)
        );
        assert_eq!(
            &atlases.uvs(ArrayDomain::Corner, &faces).unwrap()[36..],
            [
                TyVector2F64::new(2.5 / 8.0, 4.5 / 8.0),
                TyVector2F64::new(3.5 / 8.0, 4.5 / 8.0),
                TyVector2F64::new(3.5 / 8.0, 5.5 / 8.0),
                TyVector2F64::new(2.5 / 8.0, 5.5 / 8.0),
            ]
        );
    }

    #[test]
    fn a_face_reads_the_texel_of_the_voxel_it_covers() {
        let main: VoxMain = VoxMain::default();
        let object = live_object([2, 1, 1], &[[0, 0, 0], [1, 0, 0]]);
        let swatches = Swatches::resolve(&main, &object).unwrap();
        let culled = mesh_grid(&object, Method::Culled);
        let atlases = Atlases::new(TextureShape::Line, &swatches, &culled);
        let faces: Vec<usize> = (0..culled.quad_count()).collect();

        let uvs = atlases.uvs(ArrayDomain::Voxel, &faces).unwrap();

        let mut cells: Vec<f64> = uvs.iter().map(|uv| uv.x).collect();
        cells.sort_by(f64::total_cmp);
        cells.dedup();
        assert_eq!(cells, [0.25, 0.75]);
        assert_eq!(
            uvs.iter().filter(|uv| uv.x == 0.25).count(),
            20,
            "each voxel's five faces read its texel"
        );
    }
}

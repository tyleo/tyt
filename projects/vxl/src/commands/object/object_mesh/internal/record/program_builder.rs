use crate::{Error, Result, commands::MeshProfile, parse_fragment};
use std::collections::BTreeSet;
use ty_preferences::{ProfileMerge, ProfileSet};
use voxsmith::operations::object::{Computation, ComputedBinding};

/// Joins the program from its fragments and gathers the computed bindings, the
/// flags' first and then each landed profile's.
pub struct ProgramBuilder<'a> {
    merge: Option<ProfileMerge<'a, MeshProfile>>,

    computed: Vec<ComputedBinding>,

    hand_computed: usize,

    fragments: Vec<String>,
}

impl<'a> ProgramBuilder<'a> {
    /// A builder over `profiles` holding the flags' `computed` bindings.
    pub(crate) fn new(
        profiles: Option<&'a ProfileSet<MeshProfile>>,
        computed: Vec<ComputedBinding>,
    ) -> Self {
        ProgramBuilder {
            merge: profiles.map(ProfileMerge::new),
            hand_computed: computed.len(),
            computed,
            fragments: Vec::new(),
        }
    }

    /// Appends the `--value` fragment `text`.
    pub(crate) fn push_value(&mut self, text: &str) -> Result<()> {
        self.fragments.push(parse_fragment("--value", text)?);

        Ok(())
    }

    /// Lands the profile `name`, which `origin` asks for, with its imports. A
    /// landed profile computing one name twice errors.
    pub(crate) fn land_profile(&mut self, origin: &str, name: &str) -> Result<()> {
        let order = (self.merge.as_mut())
            .expect("a profile flag loads the profiles")
            .land(origin, name, Some("valuesFrom"))?;

        for (name, profile) in order {
            let bindings = (profile.compute_index.bindings())
                .map(|(domain, bound)| (bound, Computation::Index(domain)))
                .chain(
                    (profile.compute_occlusion.0.iter())
                        .map(|bound| (bound.as_str(), Computation::Occlusion)),
                )
                .chain(
                    (profile.compute_voxel_position.0.iter())
                        .map(|bound| (bound.as_str(), Computation::VoxelPosition)),
                );
            let mut bound_names = BTreeSet::new();

            for (bound, computation) in bindings {
                if !bound_names.insert(bound) {
                    return Err(Error::usage(format!(
                        "the profile `{name}` computes `{bound}` twice"
                    )));
                }

                self.push_profile_computed(&name, bound, computation);
            }

            self.fragments.extend(
                profile
                    .values
                    .iter()
                    .map(|fragment| fragment.as_str().to_owned()),
            );
        }

        Ok(())
    }

    /// The joined program and the computed bindings.
    pub(crate) fn finish(self) -> Result<(String, Vec<ComputedBinding>)> {
        if let Some(merge) = self.merge {
            merge.finish()?;
        }

        Ok((self.fragments.join("\n"), self.computed))
    }

    /// Adds a computed binding of the landed profile `name`. A name the flags
    /// compute keeps the flags' binding, and a profile's binding replaces the
    /// binding of a profile it imports.
    fn push_profile_computed(&mut self, name: &str, bound: &str, computation: Computation) {
        if self.computed[..self.hand_computed]
            .iter()
            .any(|binding| binding.name == bound)
        {
            return;
        }

        let stands = (self.merge.as_mut())
            .expect("a landed profile loads the profiles")
            .claim(
                Some("valuesFrom"),
                name,
                format!("the computed binding `{bound}`"),
            );

        if !stands {
            return;
        }

        let binding = ComputedBinding {
            name: bound.to_owned(),
            computation,
        };

        match self
            .computed
            .iter_mut()
            .find(|binding| binding.name == bound)
        {
            Some(earlier) => *earlier = binding,
            None => self.computed.push(binding),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        commands::{ProgramBuilder, built_in_profiles},
        profile_set_from_json,
    };
    use std::collections::BTreeSet;
    use ty_preferences::ProfileSet;
    use vox_value_language::{Dimension, Domain, Scalar, Type, TypeEnvironment, check, parse};
    use voxcore::material::{
        BASE_COLOR, EMISSIVE_COLOR, EMISSIVE_STRENGTH, IOR, METALLIC, OCCLUSION_STRENGTH,
        ROUGHNESS, TRANSMISSION,
    };
    use voxsmith::operations::object::{ArrayDomain, Computation, ComputedBinding};

    #[test]
    fn imports_land_depth_first_and_each_profile_once() {
        let profiles = ProfileSet::layered(built_in_profiles(), []);
        let mut builder = ProgramBuilder::new(Some(&profiles), Vec::new());

        builder.land_profile("--profile", "pbr").unwrap();
        builder.land_profile("--values-from", "orm").unwrap();

        let (program, _) = builder.finish().unwrap();
        let bindings: Vec<_> = program
            .lines()
            .map(|line| line.split(" = ").next().unwrap())
            .collect();

        assert_eq!(
            bindings,
            [
                "baseColor",
                "occlusionStrength",
                "roughness",
                "metallic",
                "emissiveColor",
                "emissiveStrength",
                "albedo",
                "orm",
                "maxStrength",
                "emissive",
                "white",
            ]
        );
    }

    #[test]
    fn the_built_ins_read_the_recommended_material_properties() {
        let profiles = ProfileSet::layered(built_in_profiles(), []);
        let mut builder = ProgramBuilder::new(Some(&profiles), Vec::new());

        builder.land_profile("--profile", "pbr").unwrap();

        let (program, _) = builder.finish().unwrap();
        let swatch = |dimension| Type {
            domain: Domain::Swatch,
            dimension,
            scalar: Scalar::F64,
        };
        let environment = TypeEnvironment {
            types: [
                (BASE_COLOR, Dimension::Vec4),
                (EMISSIVE_COLOR, Dimension::Vec3),
                (EMISSIVE_STRENGTH, Dimension::Vec1),
                (IOR, Dimension::Vec1),
                (METALLIC, Dimension::Vec1),
                (OCCLUSION_STRENGTH, Dimension::Vec1),
                (ROUGHNESS, Dimension::Vec1),
                (TRANSMISSION, Dimension::Vec1),
            ]
            .into_iter()
            .map(|(name, dimension)| (name.to_owned(), swatch(dimension)))
            .collect(),
        };
        let checked = check(parse(&program).unwrap(), &environment).unwrap();

        // A read of a name no earlier binding defines reaches the palette. An
        // unbound `default` never counts as a read, so a stale property name
        // drops out of the set instead of passing as its fallback.
        let mut bound = BTreeSet::new();
        let mut properties = BTreeSet::new();
        for (name, expression) in checked.bindings() {
            properties.extend(
                expression
                    .reads()
                    .names
                    .into_iter()
                    .filter(|read| !bound.contains(read.as_str())),
            );
            bound.insert(name);
        }

        assert_eq!(
            properties,
            [
                BASE_COLOR,
                EMISSIVE_COLOR,
                EMISSIVE_STRENGTH,
                METALLIC,
                OCCLUSION_STRENGTH,
                ROUGHNESS,
            ]
            .map(str::to_owned)
            .into()
        );
    }

    #[test]
    fn a_computed_name_keeps_the_flags_binding_and_two_computations_collide() {
        let profiles = profile_set_from_json(&[
            ("face", r#"{ "computeIndex": { "face": "ao" } }"#),
            ("occlusion", r#"{ "computeOcclusion": "ao" }"#),
            (
                "twice",
                r#"{ "computeOcclusion": "ao", "computeVoxelPosition": "ao" }"#,
            ),
        ]);

        let hand = vec![ComputedBinding {
            name: "ao".to_owned(),
            computation: Computation::Index(ArrayDomain::Voxel),
        }];
        let mut builder = ProgramBuilder::new(Some(&profiles), hand.clone());
        builder.land_profile("--profile", "occlusion").unwrap();
        assert_eq!(builder.finish().unwrap().1, hand);

        let mut builder = ProgramBuilder::new(Some(&profiles), Vec::new());
        builder.land_profile("--profile", "face").unwrap();
        builder.land_profile("--values-from", "occlusion").unwrap();
        let error = builder.finish().unwrap_err().to_string();
        assert!(
            error.contains(
                "the profiles `face` and `occlusion` both set the computed binding `ao`, and \
                 neither imports the other"
            ),
            "{error}"
        );

        let mut builder = ProgramBuilder::new(Some(&profiles), Vec::new());
        let error = builder
            .land_profile("--profile", "twice")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("the profile `twice` computes `ao` twice"),
            "{error}"
        );
    }
}

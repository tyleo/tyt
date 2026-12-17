use crate::{ProfileError, ProfileSet};
use std::collections::BTreeSet;

/// A depth-first walk landing profiles after the profiles they import, each
/// once.
pub struct ImportWalk<'p, 'w, P> {
    profiles: &'p ProfileSet<P>,

    /// Each import list of a profile beside the key holding it.
    edges: &'w dyn Fn(&'p P) -> Vec<(&'w str, &'p [String])>,

    /// The profiles landed already, which the walk leaves out with their
    /// imports.
    landed: &'w mut BTreeSet<String>,

    /// The import chain the walk is inside, outermost first.
    visiting: Vec<String>,

    /// The key each profile of `visiting` imports the next one through.
    keys: Vec<&'w str>,

    order: Vec<(String, &'p P)>,
}

impl<'p, 'w, P> ImportWalk<'p, 'w, P> {
    /// A walk over `profiles` following `edges`. It skips the profiles in
    /// `landed` and adds each one it lands.
    pub fn new(
        profiles: &'p ProfileSet<P>,
        edges: &'w dyn Fn(&'p P) -> Vec<(&'w str, &'p [String])>,
        landed: &'w mut BTreeSet<String>,
    ) -> Self {
        ImportWalk {
            profiles,
            edges,
            landed,
            visiting: Vec::new(),
            keys: Vec::new(),
            order: Vec::new(),
        }
    }

    /// Lands the profile `name`, which `asked_by` asks for, after its imports.
    /// An undefined profile and an import cycle error.
    pub fn visit(&mut self, asked_by: &str, name: &str) -> Result<(), ProfileError> {
        if let Some(start) = self.visiting.iter().position(|visited| visited == name) {
            return Err(ProfileError::Cycle {
                chain: (self.visiting[start..].iter().cloned())
                    .chain([name.to_owned()])
                    .collect(),
                keys: (self.keys[start..].iter())
                    .map(|key| (*key).to_owned())
                    .collect(),
            });
        }

        if self.landed.contains(name) {
            return Ok(());
        }

        let profile = self.profiles.get(asked_by, name)?;

        self.visiting.push(name.to_owned());

        for (key, imports) in (self.edges)(profile) {
            self.keys.push(key);

            for import in imports {
                self.visit(&format!("the profile `{name}`'s {key}"), import)?;
            }

            self.keys.pop();
        }

        self.visiting.pop();
        self.landed.insert(name.to_owned());
        self.order.push((name.to_owned(), profile));

        Ok(())
    }

    /// The profiles the walk landed, each after its imports.
    pub fn finish(self) -> Vec<(String, &'p P)> {
        self.order
    }
}

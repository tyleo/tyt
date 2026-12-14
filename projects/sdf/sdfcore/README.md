# sdfcore

The in-memory signed distance field model at the bottom of the SDF stack. Each
SDF format has a `-sdfcore` bridge crate that reads its documents into an
`SdfMain` and writes one back out.

## Architecture

`SdfState` holds a model's tables: 3D shapes, 2D shapes, fonts, materials,
`shades` calls, patterns, steps, the parts' objects and hierarchy nodes, and
clips. Each table is an `IdVec` keyed by a branded id. An entry references
another entry by that entry's id. `root_hierarchy_node_ids` lists the nodes at
the top of the hierarchy.

Each table's entry type records one call per variant, with every argument
present. `SdfShape3d::Box` holds the corners and the rounding of a `box` call. A
step holds an `SdfStepMaterial`, which picks a material or a pattern. A font
points to a font file or to an installed face, or it holds the glyphs for its
texts.

## Validation

`SdfMain::new` takes a state and validates it with `SdfState::validate`, whose
docs list the rules. The model never edits the state, so a reader of an
`SdfMain` can trust every id it meets. Validation covers the references, the
finiteness of every number, repeated names, a key on every track, and the form
of each rotation track value. Validation leaves the arguments' values unchecked,
a track's times and targets included. Counts and seeds hold integer types, and
every other number is an `f64`.

An `Error` reports the broken rule with the entries involved. An `SdfEntryId`
displays as `table[index]`, which points to the entry in a document.

# Dependencies

A library crate takes what it needs from outside through traits. Its code
always compiles. Its caller picks the implementation. The voxj crates show
the pattern: `voxj`, `voxj-codec`, and `voxj-voxcore`.

## The pattern

1. **One trait per capability, split by use site.** A crate declares a small
   trait for each thing it needs from outside, in its own types.
   `voxj::DecodeBase64` has one method,
   `decode_base64(&self, text: &str) -> Result<Vec<u8>, String>`. Encode and
   decode are separate traits because different functions use them. One
   type can still implement both. The traits live one per file in a
   `pub mod dependencies`
2. **Each function is bound on exactly the traits it uses.** It takes
   `dependencies: &D` first, as in
   `from_voxj_file<D: DecodeBase64>(dependencies: &D, file: &VoxjFile)`. A
   policy the crate needs from outside, such as voxj's size cost, is a trait
   method instead of a closure
3. **One `DependenciesImpl` behind the default `impl` feature.** A unit
   struct implements all of the crate's traits. `impl` is the only feature
   that pulls in third-party crates. The struct lives in the crate that owns
   the traits. A higher crate's impl also implements the lower crate's
   traits by delegating, so one value serves the family.
   `voxj_codec::DependenciesImpl` implements `voxj::DecodeBase64` by calling
   voxj's
4. **Bridges connect crates that don't know each other.** `voxj-voxcore`
   depends on voxj and voxcore with default features off. Neither of those
   depends on the other. A bridge has no impl of its own. Its `impl` feature
   only forwards to theirs
5. **The outermost caller picks the implementation.** voxsmith's
   `DependenciesImpl` implements `voxrender::Render` by calling
   `voxrender-cpu`. voxconv's `DependenciesImpl` hands each format its
   dependencies through an associated type, such as
   `VoxjDependencies::Voxj`, because the format families share trait names
   like `DecodePng`. Lower crates never choose

## Rules

1. Every module compiles under any set of features
2. No feature changes behavior
3. Nothing injected is an `Option`
4. An error carries a dependency's failure as a `String`, never the
   dependency's error type
5. Tests that need the impl are gated `#[cfg(all(test, feature = "impl"))]`
6. `cargo tree -p <crate> --no-default-features -e normal` shows that the
   lean build pulls none of the impl's crates

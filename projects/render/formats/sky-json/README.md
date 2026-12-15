# sky-json

Core Rust types for a pixel-art sky's two formats:

1. Sky Json (`.sky.json`), baked skies, each whole under the key a renderer picks it by. The images are PNGs beside the document
2. Sky Config Json (`.skyconfig.json`), the recipe a sky bakes from: tables of bases, layers, sprites, and skies that reference each other by index, with names other files read entries by

`SkyEntry` says where a renderer's sky comes from, as a render profile writes it: a sky of a `.sky.json` by its key, or a sky written in place. The types are the data model, with optional `serde` support behind the `serde` feature. A property the JSON can leave out stays a required Rust field that the reader fills with its default. The `validation` module checks a parsed document's references and ranges. The images themselves are a reader's to check as it loads them. Behind the `load` feature, `load::load_sky_entry` reads a sky entry's sky and its images as the pixels a renderer draws.

See the [voxel sky plan's formats](../../../../doc/plan/closed/voxel-sky/formats.md) for the formats.

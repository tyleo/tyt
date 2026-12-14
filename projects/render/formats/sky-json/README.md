# sky-json

Core Rust types for a pixel-art sky's two formats, each a set of tables that reference each other by index, with names other files read entries by:

1. Sky Json (`.sky.json`), a baked sky: images, backgrounds, sprites, and skies. The images are PNGs beside the document
2. Sky Config Json (`.skyconfig.json`), the recipe a sky bakes from: bases, layers, sprites, and skies

The types are the data model, with optional `serde` support behind the `serde` feature. `validation::validate_sky_json_file` and `validation::validate_skyconfig_json_file` check a parsed document's references and ranges. The images themselves are a reader's to check as it loads them. Behind the `load` feature, `load::load_sky` reads one sky of a `.sky.json` with its images, the pixels a renderer draws.

See the [voxel sky plan's formats](../../../../doc/plan/open/voxel-sky/formats.md) for the formats.

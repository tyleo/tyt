# skygen-wasm

[skygen](../skygen/README.md) as WebAssembly, for the [sky editor](../../tools/sky-editor/README.md), so the editor previews the sky a bake writes. `build.sh` builds it into the editor's `skygen.js`, which holds the module gzipped as base64 so the page works opened from a file.

The module exports plain functions over its memory, with no generated glue:

1. `input(length)` gives a buffer of `length` bytes for the page to write into
2. `add_image(path_length, width, height)` keeps an image the recipe names: the buffer holds its path, then its RGBA pixels
3. `clear_images()` forgets them
4. `generate(recipe_length, sky_length)` generates a sky: the buffer holds the recipe's JSON, then the sky's name. It returns the length of its output
5. `output()` points at the output: a little-endian `u32` header length, the header's JSON, then the faces' RGBA pixels and each sprite's

The header holds `error`, or `faceWidth`, `strength`, `palette`, `colorsUsed`, `sprites`, and `placements`.

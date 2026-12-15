# skygen

Generates a pixel-art sky from a Sky Config Json (`.skyconfig.json`) recipe: a cube's six faces or an equirectangular image pixelated to a palette, and the sprites the sky places over it, each its own image. `generate_sky` takes a parsed recipe, a sky's name, the background's kind, and a way to read the images the recipe references, so the same code runs in the sky editor as WebAssembly and in `vxl sky-doc bake`.

Its math is plain IEEE arithmetic and `libm`, so a sky comes out the same byte for byte on every target, WebAssembly included.

See the [voxel sky plan's formats](../../../doc/plan/closed/voxel-sky/formats.md) for the formats.

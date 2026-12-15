# Pixel sky editor

`index.html` makes pixel-art skies for the [voxel sky](../../../doc/plan/closed/voxel-sky/README.md). Open it in a browser. It draws with [skygen](../../render/skygen/README.md), the generator `vxl sky-doc bake` runs, so the view shows the pixels a bake writes. `skygen.js` holds skygen as WebAssembly. [skygen-wasm](../../render/skygen-wasm/README.md)'s `build.sh` rebuilds it, and the pre-commit hook fails a commit whose staged copy is stale. A viewer looks around inside the cube with nearest-pixel sampling.

## What it makes

- A sky: color stops by elevation and a haze band at the horizon, or an equirectangular panorama, which goes through the same pixelate stage
- Layers over the sky in any number and order: floating cumulus, cloud sheets in a few flat tones shaded toward the light, and stars
- A sun or moon sprite in its own pixel grid, placed where the light comes from. It draws over every layer, and once baked it follows the scene's sun

A sky saves as its recipe, a `.skyconfig.json` that loads back in, as the [formats](../../../doc/plan/closed/voxel-sky/formats.md) show. `vxl sky-doc bake` turns the recipe into the files renderers read. The editor shows one sky with at most one sprite, and a recipe it can't show fails to load rather than lose a part. Saving works when the page is opened from a file. The page also keeps its last settings in the browser.

## The cube

Faces are square with power-of-two sides. The cross puts +Y on top, -Y on the bottom, and -X, -Z, +X, +Z across the middle row, so -Z, the forward direction, is the front face. Azimuth 0 faces +Z and 90 faces +X.

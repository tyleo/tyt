# Pixel sky editor

`index.html` makes pixel-art skyboxes for the [voxel sky](../../../doc/plan/open/voxel-sky/README.md). It is one page with no build step: open it in a browser. A WebGL 2 shader draws each cube face at four samples a pixel each way. JavaScript then shrinks the faces in linear light and picks a palette in OKLab. It dithers the sky between each pixel's two nearest colors and cleans up stray pixels. A viewer looks around inside the cube with nearest-pixel sampling.

## What it makes

- A sky: color stops by elevation and a haze band at the horizon, or an imported equirectangular panorama, which goes through the same pixelate stage
- Layers over the sky in any number and order: floating cumulus, cloud sheets in a few flat tones shaded toward the sun, and stars
- A sun or moon sprite in its own pixel grid, placed by the sun's direction, which draws over every layer and stops at the horizon

A sky saves as one PNG, `sky.png`: the cube in the cross layout with every layer merged, and the sprite in the cross's top right square. An option paints the sprite into the faces instead, which makes a plain cubemap any engine reads, at the cost of skewed sprite pixels near the cube's corners. The settings save as `sky.json`, a spec the page loads back in. Each layer can also save alone, to touch up in a paint program. Saving works when the page is opened from a file. The page also keeps its last settings in the browser.

## The cube

Faces are square with power-of-two sides. The cross puts +Y on top, -Y on the bottom, and -X, -Z, +X, +Z across the middle row, so -Z, the forward direction, is the front face. Azimuth 0 faces +Z and 90 faces +X.

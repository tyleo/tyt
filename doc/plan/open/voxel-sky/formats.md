# Sky file formats

_Part of the [voxel sky plan](README.md)._

A sky has two formats, as a model has `.sdfj` and `.voxj`:

1. **`*.skyconfig.json`**, the recipe. The sky editor writes and loads it, and the bake reads it
2. **`*.sky.json`** and the images it names, the baked sky. Renderers and render profiles read it

Both take voxj's and sdfj's shape: a `version`, the content under `main.runtimeState`, entries in tables that reference each other by index, and `names` that other files read entries by.

## The recipe

```jsonc
// valley.skyconfig.json
{
  "version": 1,
  "main": {
    "runtimeState": {
      // colors by elevation, a haze at the horizon, and an optional panorama in their place:
      // "panorama": { "path": "noon-panorama.png", "turn": 0, "cap": 90 }
      "bases": [
        {
          "stops": [
            { "at": -90, "color": "#1e2b25" },
            { "at": -3, "color": "#3d554b" },
            { "at": 0, "color": "#9ec6ea" },
            { "at": 20, "color": "#6c9fd9" },
            { "at": 90, "color": "#2b5fae" }
          ],
          "haze": { "color": "#b5ccd3", "height": 5, "strength": 0.55 }
        }
      ],

      // or { "kind": "stars", "share": 0.006, "lowest": 3, "colors": ["#ffffff", "#b9c9ff"], "seed": 5 }
      "layers": [
        { "kind": "sheet", "cover": 0.36, "softness": 0.05, "billow": 1.6, "detail": 5, "size": 0.8, "tones": 2, "smoothing": 1, "lit": "#e3ecf7", "shadow": "#b5c9e1", "dark": 0.1, "haze": 9, "seed": 31 },
        { "kind": "cumulus", "count": 45, "lowest": 2, "highest": 35, "size": 1, "tones": 4, "smoothing": 0, "lit": "#fbf9f3", "shadow": "#a3b3c8", "dark": 0.45, "haze": 9, "seed": 11 }
      ],

      // or { "kind": "moon", "side": 15, "colors": [...], "phase": 0.3 }, or { "kind": "image", "path": "moon.png" }
      "sprites": [{ "kind": "disc", "side": 9, "colors": ["#fffdf0", "#ffe9c8", "#f4c784"] }],

      "skies": [
        {
          "face": 128,
          "base": 0,
          "layers": [0, 1],

          // the clouds' light, which needs no sprite
          "light": { "azimuth": 50, "elevation": 40, "color": "#fffdf0" },
          "sprites": [{ "sprite": 0, "azimuth": 50, "elevation": 40 }],

          // or { "kind": "fixed", "colors": ["#ffffff", ...] }
          "palette": { "kind": "fit", "count": 48 },
          "dither": 0.6,
          "strays": true,
          "strength": 1
        }
      ],
      "names": { "skies": { "valley-noon": 0 }, "sprites": { "sun": 0 } }
    }
  }
}
```

A sprite's `kind` names what paints it: a generator such as `disc` or `moon`, or `image` for hand-drawn pixels. A painted sprite's pixels are as wide on the sky as a face's at its middle. One recipe can hold several skies that share a base, layers, or sprites. The sky editor and the bake draw a recipe with one generator, so the editor shows the pixels a bake writes.

## The baked sky

```
valley-noon.sky.json
valley-noon/
  pos-x.png neg-x.png pos-y.png neg-y.png pos-z.png neg-z.png   128 by 128, opaque
  sun.png                                                       9 by 9, with alpha
```

```jsonc
// valley-noon.sky.json
{
  "version": 1,
  "main": {
    "runtimeState": {
      "images": [
        { "path": "valley-noon/pos-x.png" },
        { "path": "valley-noon/neg-x.png" },
        { "path": "valley-noon/pos-y.png" },
        { "path": "valley-noon/neg-y.png" },
        { "path": "valley-noon/pos-z.png" },
        { "path": "valley-noon/neg-z.png" },
        { "path": "valley-noon/sun.png" }
      ],
      // a cube's faces, or an equirectangular image
      "backgrounds": [{ "kind": "cube", "posX": 0, "negX": 1, "posY": 2, "negY": 3, "posZ": 4, "negZ": 5 }],

      // `width` is the angle across the sprite in degrees
      "sprites": [{ "image": 6, "width": 8.04 }],

      // the sun's rotation is azimuth 50 and elevation 40 as a quaternion
      "skies": [
        {
          "background": 0,
          "strength": 1,
          "sprites": [{ "sprite": 0, "rotation": [-0.31, 0.3971, 0.1445, 0.8517] }]
        }
      ],
      "names": { "skies": { "valley-noon": 0 }, "sprites": { "sun": 0 } }
    }
  }
}
```

An image's path is relative to the `*.sky.json`. Rotations are quaternions, as in voxj. The recipe's settings stay behind, and the smaller copies reflections read don't bake, since every renderer builds them from the background.

A background's `kind` is `cube`, six faces, or `equirect`, one image twice as wide as it is tall with -Z at its middle and the zenith along its top row. The bake picks the kind from the same recipe and writes an equirect four faces wide and two tall:

```jsonc
"images": [{ "path": "valley-noon-equirect/equirect.png" }, { "path": "valley-noon-equirect/sun.png" }],
"backgrounds": [{ "kind": "equirect", "image": 0 }],
"skies": [{ "background": 0, "strength": 1, "sprites": [...] }]
```

## Using a sky

```sh
vxl sky-doc bake valley.skyconfig.json --sky valley-noon --to valley-noon.sky.json
vxl sky-doc bake valley.skyconfig.json --sky valley-noon --background equirect --to valley-noon-equirect.sky.json
```

```jsonc
// a render profile in a .vxlconfig
"sky": {
  "path": "sky/valley-noon.sky.json",
  "sky": "valley-noon",

  // the sprite named "sun" takes the rotation of the rig's light 0
  "follow": { "sun": 0 }
}
```

## Open

1. Whether a `*.sky.json` holds one sky or several, as a recipe can

# Sky file formats

_Part of the [voxel sky plan](README.md)._

A sky has two formats, as a model has `.sdfj` and `.voxj`:

1. **`*.skyconfig.json`**, the recipe. The sky editor writes and loads it, and the bake reads it
2. **`*.sky.json`** and the images it names, the baked sky. Renderers and render profiles read it

Both take voxj's and sdfj's shape: a `version`, with the content under `main.runtimeState`. The recipe keeps its entries in tables that reference each other by index, with `names` that other files read entries by. The baked file holds each sky whole under the key a renderer picks it by.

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
  "version": 2,
  "main": {
    "runtimeState": {
      "skies": {
        "valley-noon": {
          "background": {
            "kind": "cube",
            "posX": "valley-noon/pos-x.png",
            "negX": "valley-noon/neg-x.png",
            "posY": "valley-noon/pos-y.png",
            "negY": "valley-noon/neg-y.png",
            "posZ": "valley-noon/pos-z.png",
            "negZ": "valley-noon/neg-z.png"
          },
          "strength": 1,
          // the sun's rotation is azimuth 50 and elevation 40 as a
          // quaternion, which it keeps in a scene with no sun to follow
          "sprites": [
            {
              "image": "valley-noon/sun.png",
              "width": 8.04,
              "rotation": [-0.31, 0.3971, 0.1445, 0.8517],
              "sun": true
            }
          ]
        }
      }
    }
  }
}
```

An image's path is relative to the `*.sky.json`. Rotations are quaternions, as in voxj. The recipe's settings stay behind, and the smaller copies reflections read don't bake, since every renderer builds them from the background.

### A sky

A sky has one shape in a `*.sky.json` and written in place in a [render profile](../../../ref/render/profile-language.md#skies):

```ts
/** A background and the sprites drawn over it. */
interface Sky {
  background:
    | { kind: "cube"; posX: string; negX: string; posY: string; negY: string; posZ: string; negZ: string }
    | { kind: "equirect"; image: string }
    | { kind: "color"; color: string };

  /** How much light the sky carries into reflections; omitted, `1`. */
  strength?: number;

  /** Drawn in order over the background; omitted, none. */
  sprites?: SkySprite[];
}

/** A square PNG on the sky. */
interface SkySprite {
  image: string;

  /** The angle across the sprite in degrees, above 0 and below 180. */
  width: number;

  /** A unit quaternion `[x, y, z, w]`. The sprite sits along its +Z with its image's up along its +Y. */
  rotation: [number, number, number, number];

  /** Whether the sprite is the sky's sun; omitted, `false`. */
  sun?: boolean;
}
```

A background's `kind` says which of three it holds. A `cube` holds six square faces. An `equirect` holds one image twice as wide as it is tall, with -Z at its middle and the zenith along its top row. The bake picks the kind from the same recipe and writes an equirect four faces wide and two tall:

```jsonc
"background": { "kind": "equirect", "image": "valley-noon-equirect/equirect.png" }
```

A `color` background holds one color in every direction, `#RRGGBB` or `#RRGGBBAA`, written by hand for a flat backdrop. It reflects like any other sky. A render keeps its alpha where no ray hits, so a clear color makes a cutout. A sky whose color is not opaque holds no sprites:

```jsonc
"flat": { "background": { "kind": "color", "color": "#9EC6EA" } }
```

A sprite marked `sun` sits where the scene's sun shines from: its first directional light. A recipe marks the sprite and the bake carries the mark. A sky holds at most one sun.

## Using a sky

```sh
vxl sky-doc bake valley.skyconfig.json --sky valley-noon --to valley-noon.sky.json
vxl sky-doc bake valley.skyconfig.json --sky valley-noon --background equirect --to valley-noon-equirect.sky.json
```

A file defines skies, and a renderer picks one. A render profile's `sky` picks a sky of a file or writes one in place. Its paths are relative to the `.vxlconfig`:

```jsonc
// .vxlconfig
{
  "object": {
    "render": {
      "profiles": {
        "noon": {
          "sky": { "kind": "file", "path": "sky/valley-noon.sky.json", "key": "valley-noon" }
        },
        "blue": {
          "sky": {
            "kind": "embedded",
            "value": { "background": { "kind": "color", "color": "#9EC6EA" } }
          }
        }
      }
    }
  }
}
```

`vxl object render` and the bench take the same JSON as `--sky`. A bench profile's `sky` takes it too. Shorter flags cover the common cases:

1. `--sky-file` with `--sky-key` picks a sky of a file
2. `--sky-background` writes a sky of one color
3. `--no-sky` turns the sky off. `vxl object render` then draws white and the bench draws its plain backdrop, as with no sky at all

A flag's sky replaces a profile's whole. The bench draws only opaque skies.

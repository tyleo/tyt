# Profile Language

_Part of the
[voxel rendering plan](../../plan/closed/voxel-rendering/README.md)._

A profile is a named piece of configuration whose elements stand for
[`vxl object render`](render.md) flags, and it can lay a [sky](#skies) behind
the scene, which no flag sets. `--profile` applies a profile whole,
`--views-from` applies only a profile's views, `--images-from` only its
images, and `--lights-from` only its light rig. Repeated `--profile` flags
[stack](#stacking) their profiles.
[Built-in profiles](#built-in-profiles) ship in the binary, so
`--profile turnaround` works before any `.vxlconfig` exists. The rest are
user-defined under `.vxlconfig`'s `object.render.profiles` key. A config
profile sharing a built-in's name replaces it wholesale. A profile can import
another profile's views with `viewsFrom`, its images with `imagesFrom`, and its
rig with `lightsFrom`.

## Schema

Profiles are written as jsonc; the block below gives their shape in TypeScript
notation, and the doc comments tie each element to the flag it mirrors.
[Loading](#loading) holds the checks that enforce the schema.

```ts
/** The `.vxlconfig` shape `vxl object render` reads. */
interface VxlConfig {
  /** The `object` commands' slice of `.vxlconfig`. */
  object?: {
    /** The `object render` command's slice. */
    render?: {
      /** The user-defined profiles, by name. */
      profiles?: Record<string, Profile>;
    };
  };
}

/** A profile; each element mirrors a `vxl object render` flag. */
interface Profile {
  /** One line the profile listings print beside the name. */
  description?: string;

  /** Mirrors `--width`. */
  width?: number;

  /** Mirrors `--height`. */
  height?: number;

  /** Mirrors `--background`; omitted, `#FFFFFF`. */
  background?: "transparent" | string;

  /** No flag mirrors it. Errors beside `background`. */
  sky?: SkyEntry;

  /** Mirrors `--occlusion`; omitted, `corner`. */
  occlusion?: "none" | "corner";

  /** Mirrors `--scene-scale`; omitted, `1`. */
  sceneScale?: number;

  /** Mirrors `--bloom-strength`; omitted, `0`, which skips the pass. */
  bloomStrength?: number;

  /** Mirrors `--bloom-radius`, a fraction of the shorter image side;
   *  omitted, `0.03`. */
  bloomRadius?: number;

  /** Mirrors `--bloom-threshold`, a level in linear light that an
   *  emission's brightest channel must exceed; omitted, `1`. */
  bloomThreshold?: number;

  /** Mirrors `--views-from` per entry; only the views travel. */
  viewsFrom?: string[];

  /** Mirrors the `--view-*` flags, keyed by name. */
  views?: Record<string, ViewEntry>;

  /** Mirrors `--images-from` per entry; only the images travel. */
  imagesFrom?: string[];

  /** Mirrors the `--image*` flags, keyed by the name that suffixes the file. */
  images?: Record<string, ImageEntry>;

  /** Mirrors `--lights-from` per entry; only the rig travels. */
  lightsFrom?: string[];

  /** Mirrors the `--light-*` flags, its list position the `<light-index>`. */
  lights?: LightEntry[];
}

type Vec3 = [number, number, number];
type Quat = [number, number, number, number];

/** A view. */
interface ViewEntry {
  /** Mirrors `--view-frame`, `--view-position`, and a rotation flag, or
   *  `--view-orbit` for the whole element. Omitted, the flags set it. */
  transform?: PoseTransform;

  /** Mirrors `--view-projection`; omitted, `perspective`. */
  projection?: "perspective" | "orthographic";

  /** Mirrors `--view-fov`, the vertical field of view; omitted, `35`.
   *  Errors under `orthographic`. */
  fov?: number;

  /** Mirrors `--view-scale`, the world units across the shorter image side
   *  under `orthographic`; omitted, `fit`. Errors under `perspective`. */
  scale?: number;

  /** Mirrors `--view-select`, hierarchy-path globs; omitted, the rendered
   *  objects. The subject that `subject` and `orbit` are about. */
  select?: string[];
}

/** An image the run writes. Mirrors `--image <image>`. */
interface ImageEntry {
  /** Mirrors `--image-kind`; omitted, `view`. */
  kind?: "view" | "sheet";

  /** Mirrors `--image-view`; omitted, the image's name. Errors on a
   *  `sheet`. */
  view?: string;

  /** Mirrors `--image-views` per entry. Errors on a `view` image. */
  views?: string[];

  /** Mirrors `--image-border-width` in pixels; omitted, `8`. Errors on a
   *  `view` image. */
  borderWidth?: number;

  /** Mirrors `--image-border-color`; omitted, `#808080`. Errors on a `view`
   *  image. */
  borderColor?: string;
}

/** A light. Mirrors `--light <light-index> <kind>`. */
type LightEntry =
  | {
      kind: "directional";
      /** Mirrors `--light-frame` and a rotation flag. Omitted, the flags
       *  set it. */
      transform?: RotationTransform;
      /** Mirrors `--light-shadow`; omitted, `per-corner`. */
      shadow?: "none" | "per-pixel" | "per-face" | "per-corner";
      /** Mirrors `--light-color`; omitted, `#FFFFFF`. */
      color?: string;
      /** Mirrors `--light-strength`; omitted, `1`. */
      strength?: number;
    }
  | {
      kind: "point";
      /** Mirrors `--light-frame` and `--light-position`, or
       *  `--light-orbit` for the whole element. Omitted, the flags set it. */
      transform?: PositionTransform;
      shadow?: "none" | "per-pixel" | "per-face" | "per-corner";
      color?: string;
      strength?: number;
      /** Mirrors `--light-range`, meters; omitted, no cutoff. */
      range?: number;
    }
  | {
      kind: "spot";
      /** Mirrors `--light-frame`, `--light-position`, and a rotation flag,
       *  or `--light-orbit` for the whole element. Omitted, the flags set
       *  it. */
      transform?: SpotTransform;
      shadow?: "none" | "per-pixel" | "per-face" | "per-corner";
      color?: string;
      strength?: number;
      range?: number;
      /** Mirrors `--light-cone`'s inner angle, degrees; omitted, `0`. */
      innerCone?: number;
      /** Mirrors `--light-cone`'s outer angle, degrees; omitted, `45`. */
      outerCone?: number;
    }
  | {
      kind: "hemisphere";
      /** Mirrors `--light-sky` and `--light-ground`; omitted, `#FFFFFF`. */
      sky?: string;
      ground?: string;
      strength?: number;
    };

/** A sky behind the scene. */
interface SkyEntry {
  /** The sky's PNG, relative to the directory of the `.vxlconfig` holding
   *  the profile. */
  image: string;

  /** How much light the sky's pixels carry into reflections; omitted,
   *  `1`. */
  strength?: number;

  /** The sprites, drawn in order over the cube. */
  sprites?: SkySpriteEntry[];
}

/** A square of the sky's image, laid on the sky in its own grid. */
interface SkySpriteEntry {
  /** The square's top left pixel and its side, in the image's pixels. */
  x: number;
  y: number;
  side: number;

  /** The angle across the sprite in degrees, below `180`. */
  width: number;

  /** Where the sprite sits. */
  placement: SkySpritePlacement;
}

/** Where a sprite sits: where a directional light of its rotation shines
 *  from, its up along the rotation's +Y. */
type SkySpritePlacement =
  /** A rotation in the world frame. */
  | { kind: "rotation"; rotation: Rotation }
  /** The rig's directional light at `index`, its list position. */
  | { kind: "light"; index: number };

/** A position and a rotation. Views. */
type PoseTransform =
  | { kind: "world"; position: Vec3; rotation: Rotation }
  | { kind: "subject"; position: Vec3; rotation: Rotation }
  /** Degrees. `distance` omitted, `fit`. `center` mirrors
   *  `--view-look-at` and takes a `distance` in meters; omitted, the
   *  subject's center. */
  | {
      kind: "orbit";
      azimuth: number;
      elevation: number;
      distance?: number | "fit";
      center?: Vec3;
    }
  /** `path` mirrors `--view-node`. */
  | { kind: "node"; path: string; position: Vec3; rotation: Rotation };

/** A rotation only. A directional light sits at its frame's origin. */
type RotationTransform =
  | { kind: "world"; rotation: Rotation }
  | { kind: "camera"; rotation: Rotation }
  /** `path` mirrors `--light-node`. */
  | { kind: "node"; path: string; rotation: Rotation };

/** A position only. Point lights. */
type PositionTransform =
  | { kind: "world"; position: Vec3 }
  | { kind: "subject"; position: Vec3 }
  | { kind: "camera"; position: Vec3 }
  /** Degrees. `distance` is required. */
  | { kind: "orbit"; azimuth: number; elevation: number; distance: number }
  /** `path` mirrors `--light-node`. */
  | { kind: "node"; path: string; position: Vec3 };

/** A position and a rotation in any frame. Spot lights. */
type SpotTransform =
  | { kind: "world"; position: Vec3; rotation: Rotation }
  | { kind: "subject"; position: Vec3; rotation: Rotation }
  | { kind: "camera"; position: Vec3; rotation: Rotation }
  /** Degrees. `distance` is required. An orbit faces the center. */
  | { kind: "orbit"; azimuth: number; elevation: number; distance: number }
  /** `path` mirrors `--light-node`. */
  | { kind: "node"; path: string; position: Vec3; rotation: Rotation };

/** Shared by every shape. Each form mirrors the `--view-*` and `--light-*`
 *  flag of its name. */
type Rotation =
  /** The form a node stores. */
  | { kind: "quaternion"; value: Quat }
  /** Fixed x, y, then z; `unit` omitted, `deg`. */
  | { kind: "euler"; value: Vec3; unit?: "deg" | "rad" }
  /** Aims -Z at a point in the frame; omitted, the frame's origin. */
  | { kind: "look-at"; target?: Vec3 }
  /** Azimuth from +Z toward +X, elevation toward +Y, facing the origin. */
  | { kind: "angles"; azimuth: number; elevation: number };
```

The defaults mirror the flags'. The frames and the rotation forms are the
[contract's transforms](contract.md#transforms), and a light's kind limits its
frames as `--light-frame` says. A profile entry can say what the flags cannot:
an `euler` rotation in radians, and a `look-at` with no `target`.

### Example

The block below shows the schema as a jsonc example: a placeholder marks where
a profile writes its names and values.

```jsonc
{
  "object": {
    "render": {
      "profiles": {
        "<name>": {
          "description": "<one line>",
          "width": 1024,
          "height": 1024,
          "background": "<transparent | #RRGGBB>",
          "occlusion": "<none | corner>",
          "sceneScale": 1.0,
          "bloomStrength": 1,
          "bloomRadius": 0.03,
          "bloomThreshold": 1,

          "viewsFrom": ["<profile>"],
          "views": {
            "<orbit-view>": {
              "transform": {
                "kind": "orbit",
                "azimuth": 45,
                "elevation": 30,
                "distance": "<fit | meters>",
                "center": [0, 1, 0],
              },
              "projection": "perspective",
              "fov": 35,
              "select": ["<glob>"],
            },
            "<posed-view>": {
              "transform": {
                "kind": "<world | subject>",
                "position": [0, 0, 10],
                "rotation": { "kind": "look-at", "target": [0, 0, 0] },
              },
              "projection": "orthographic",
              "scale": 8,
            },
            "<node-view>": {
              "transform": {
                "kind": "node",
                "path": "<glob>",
                "position": [0, 1, 5],
                "rotation": { "kind": "look-at" },
              },
            },
          },

          "imagesFrom": ["<profile>"],
          "images": {
            "<orbit-view>": {},
            "<one-view-image>": { "kind": "view", "view": "<posed-view>" },
            "<sheet-image>": {
              "kind": "sheet",
              "views": ["<orbit-view>", "<posed-view>", "<node-view>"],
              "borderWidth": 8,
              "borderColor": "#808080",
            },
          },

          "lightsFrom": ["<profile>"],
          "lights": [
            {
              "kind": "directional",
              // `node` adds "path": "<glob>".
              "transform": {
                "kind": "<world | camera | node>",
                "rotation": {
                  "kind": "angles",
                  "azimuth": -30,
                  "elevation": 30,
                },
              },
              "shadow": "<none | per-pixel | per-face | per-corner>",
              "color": "#FFFFFF",
              "strength": 2.5,
            },
            {
              "kind": "point",
              // `node` adds "path": "<glob>".
              "transform": {
                "kind": "<world | subject | camera | node>",
                "position": [0, 4, 0],
              },
              "range": 12,
            },
            {
              "kind": "spot",
              // `node` adds "path": "<glob>".
              "transform": {
                "kind": "<world | subject | camera | node>",
                "position": [0, 0, 0],
                "rotation": { "kind": "angles", "azimuth": 0, "elevation": 0 },
              },
              "innerCone": 20,
              "outerCone": 40,
              "range": 12,
            },
            {
              "kind": "hemisphere",
              "sky": "#FFFFFF",
              "ground": "#404040",
              "strength": 1,
            },
          ],
        },
      },
    },
  },
}
```

A rotation takes any of its four forms wherever one appears above:

```jsonc
{ "kind": "quaternion", "value": [0, 0, 0, 1] }
{ "kind": "euler", "value": [0, 37, 0], "unit": "deg" }
{ "kind": "look-at", "target": [0, 0, 0] }
{ "kind": "angles", "azimuth": 45, "elevation": 30 }
```

## Views, images, and lights

A profile holds three independent parts: views, images, and a rig. A view
places a camera. An image is a file the run writes, drawing one view or tiling
several into a sheet. A view no image draws never renders, so a profile can
hold views for others to import.

A run with no view and no image renders the built-in `hero` profile. A run
with views and no image errors, and one with no light uses the built-in
`studio` rig. `--profile turnaround --profile dusk` composes views and images
with a light rig.

A `--view-*` flag that creates a view also gives the view an image of its
name, so `--view-orbit close 30 20 fit` adds a close-up. Once a run gives an
`--image*` flag, the flags declare every image. A view a flag creates or
changes that no image draws errors.

A profile can import one part of another profile, the way a mesh profile's
`valuesFrom` imports values. `viewsFrom` imports views, `imagesFrom` imports
images, and `lightsFrom` imports a rig:

1. Imports land depth-first in list order, ahead of the profile's views,
   images, or rig
2. Only the imported part travels. The image settings and the other parts stay
   behind
3. A profile's views, images, and rig each land once, however many imports and
   `--profile` flags bring them
4. Imports resolve after the cascade merges, so a config that overrides `hero`
   changes `turnaround`
5. An imported element collides like a stack member's. A rig is one element,
   so a profile's rig comes from its `lights` or from one import
6. An import cycle errors

## Skies

A profile's `sky` lays a [sky](contract.md#sky) behind the scene. Its `image`
is the PNG the [sky editor](../../../projects/tools/sky-editor/README.md)
saves, relative to the `.vxlconfig` holding the profile. A sprite sits where a
directional light of its rotation shines from, so one that follows a light of
the rig marks where the light comes from. The editor's sun is a sprite
following a light whose `angles` take the sun's azimuth and elevation,
`2 * atan(side / face)` degrees wide for a `side`-pixel sun on `face`-pixel
faces. A run with a sky takes no background.

## Loading

The profiles resolve as a cascade: the built-ins, then each `.vxlconfig` in
the order the [mesh implementation notes](../mesh/implementation.md#ty-preferences)
lay out, the user's `~/.vxlconfig` first and then every directory from the
git root down to the working directory. Each profile name is read from the
last layer that supplies it, wholesale. The layers merge into one namespace
before `viewsFrom`, `imagesFrom`, and `lightsFrom` resolve.
`vxl profile object render list` prints the merged namespace grouped by the
file supplying each name, each name beside its `description`.

The checks split by when they run:

1. every run
   1. each `.vxlconfig` parsing
   2. the schema's shape, an unknown key erroring rather than skipping
   3. each value's range: a positive `width`, `height`, `sceneScale`, `fov`,
      `scale`, `range`, `bloomRadius`, and orbit distance, a `strength`, a
      cone angle, `bloomStrength`, and `bloomThreshold` of zero or more, and
      a `#RRGGBB` color
2. the profile stack applied whole
   1. every `--profile`, `--views-from`, `--images-from`, and `--lights-from`
      name resolving, listed once per flag
   2. the imports resolving without a cycle
   3. the stack merging, an element two members set erroring
3. the record
   1. every view holding a transform, from the stack or the flags, and every
      directional, point, or spot light likewise
   2. each image's name non-empty and free of path separators
   3. a view's frame `world`, `subject`, or `node`, a directional light's
      `world`, `camera`, or `node`, and a node path only under the `node`
      frame, which needs one
   4. `fov` under `perspective` and below 180 degrees, and `scale` under
      `orthographic`
   5. a spot light's inner cone angle below its outer, which is at most 90
      degrees
   6. each image holding only its kind's elements and drawing views the run
      sets
   7. at least one image, and an image drawing every view a flag touches
4. the render
   1. the selection matching objects, in a document holding some
   2. each view's `select` matching a rendered object
   3. each transform resolving: a look-at whose eye is its target errors, as
      does a `node` path matching no node path or several

## Built-in profiles

The built-ins are the bottom layer of the [cascade](#loading). The binary
embeds this section's map as data and parses it with the config deserializer
when a profile loads, so the built-ins take the same schema by construction:

```jsonc
{
  "hero": {
    "description": "One perspective view from the front-right-top",
    "views": {
      "hero": {
        "transform": { "kind": "orbit", "azimuth": 45, "elevation": 30 },
      },
    },
    "images": { "hero": {} },
  },

  "front": {
    "description": "One view of the front",
    "views": {
      "front": {
        "transform": { "kind": "orbit", "azimuth": 0, "elevation": 0 },
      },
    },
    "images": { "front": {} },
  },
  "back": {
    "description": "One view of the back",
    "views": {
      "back": {
        "transform": { "kind": "orbit", "azimuth": 180, "elevation": 0 },
      },
    },
    "images": { "back": {} },
  },
  "left": {
    "description": "One view of the left side",
    "views": {
      "left": {
        "transform": { "kind": "orbit", "azimuth": -90, "elevation": 0 },
      },
    },
    "images": { "left": {} },
  },
  "right": {
    "description": "One view of the right side",
    "views": {
      "right": {
        "transform": { "kind": "orbit", "azimuth": 90, "elevation": 0 },
      },
    },
    "images": { "right": {} },
  },
  "top": {
    "description": "One view from above with the front at the bottom of the image",
    "views": {
      "top": {
        "transform": { "kind": "orbit", "azimuth": 0, "elevation": 90 },
      },
    },
    "images": { "top": {} },
  },
  "bottom": {
    "description": "One view from below",
    "views": {
      "bottom": {
        "transform": { "kind": "orbit", "azimuth": 0, "elevation": -90 },
      },
    },
    "images": { "bottom": {} },
  },

  "turnaround": {
    "description": "The hero view and the four sides",
    "viewsFrom": ["hero", "front", "right", "back", "left"],
    "imagesFrom": ["hero", "front", "right", "back", "left"],
  },
  "review": {
    "description": "The hero view and orthographic front, right, back, and top views on one sheet with a bloom",
    "viewsFrom": ["hero", "front", "right", "back", "top"],
    "views": {
      "front": { "projection": "orthographic" },
      "right": { "projection": "orthographic" },
      "back": { "projection": "orthographic" },
      "top": { "projection": "orthographic" },
    },
    "images": {
      "review": {
        "kind": "sheet",
        "views": ["hero", "front", "right", "back", "top"],
      },
    },
    "bloomStrength": 1,
    "bloomRadius": 0.03,
    "bloomThreshold": 1,
  },

  // The key light's offset gives a box three distinct shades. A metal's
  // sides reflect the light ground. The shadow takes the default granularity.
  "studio": {
    "description": "A key light from the upper left over a hemisphere light",
    "lights": [
      {
        "kind": "directional",
        "transform": {
          "kind": "camera",
          "rotation": { "kind": "angles", "azimuth": -30, "elevation": 30 },
        },
        "color": "#FFFFFF",
        "strength": 2.5,
      },
      {
        "kind": "hemisphere",
        "sky": "#FFFFFF",
        "ground": "#C0C0C0",
        "strength": 1,
      },
    ],
  },

  // The strength of pi renders a white base color as white.
  "flat": {
    "description": "A shadowless headlight for judging color",
    "lights": [
      {
        "kind": "directional",
        "transform": {
          "kind": "camera",
          "rotation": { "kind": "angles", "azimuth": 0, "elevation": 0 },
        },
        "shadow": "none",
        "color": "#FFFFFF",
        "strength": 3.1416,
      },
    ],
  },

  // The bloom reads the emissive term alone. The rig stays free.
  "glow": {
    "description": "A bloom over the emissive materials, over any rig",
    "bloomStrength": 1,
    "bloomRadius": 0.03,
    "bloomThreshold": 1,
  },
}
```

The seven view profiles each hold one orbit view at `fit` and an image of it,
both named for the profile, so `--profile front --profile top` renders `front`
and `top` in one run. `top` and `bottom` look along the up axis, where -Z is
up, and the front sits at the bottom of the image. `turnaround` imports five of
them and holds nothing else. `review` imports five views, makes the four sides
orthographic for checking proportions, and tiles all five into one sheet.
`review` also takes `glow`'s bloom to show how each emissive material glows.

`studio` is one key light in the `camera` frame, from the upper left of
whoever is looking, over a hemisphere light. A light in the `camera` frame
follows every view, so each view of a turnaround lights the same way. The key
light sets no shadow granularity and takes `per-corner`. `flat` is a headlight
with no shadow, for judging color alone.

`glow` turns the [bloom](contract.md#bloom) on over the emissive materials.
With no view and no rig, it stacks over any of them:
`--profile turnaround --profile glow` renders the turnaround under `studio`
with the emissive materials glowing. `glow` errors over `review` because
`review` sets the same bloom. `--bloom-strength 0` turns `review`'s bloom off.

## User-defined profiles

Every other profile lives under `.vxlconfig`'s `object.render.profiles` key,
in the same schema, and may build on the built-ins. Three examples follow:

1. `dusk`: a low warm key light under a blue sky, a rig to compose with any
   view set
2. `iso`: an orthographic view from the front-left-top
3. `sheet`: `turnaround`'s views over `dusk`'s rig at 512 by 512 on a dark
   background, one profile for the whole run

```jsonc
{
  "object": {
    "render": {
      "profiles": {
        // The key light sits in the world frame, so it stays put as the
        // views orbit and the shadows fall one way across the turnaround.
        "dusk": {
          "description": "A low warm key light under a blue sky",
          "lights": [
            {
              "kind": "directional",
              "transform": {
                "kind": "world",
                "rotation": {
                  "kind": "angles",
                  "azimuth": 120,
                  "elevation": 10,
                },
              },
              "color": "#FFB070",
              "strength": 2,
            },
            {
              "kind": "hemisphere",
              "sky": "#4060A0",
              "ground": "#201810",
              "strength": 0.8,
            },
          ],
        },

        "iso": {
          "description": "An orthographic view from the front-left-top",
          "views": {
            "iso": {
              "transform": { "kind": "orbit", "azimuth": -45, "elevation": 30 },
              "projection": "orthographic",
            },
          },
        },

        // Every part imported; the profile adds the image settings alone.
        "small": {
          "description": "The turnaround under dusk at half size on a dark background",
          "width": 512,
          "height": 512,
          "background": "#202020",
          "viewsFrom": ["turnaround"],
          "imagesFrom": ["turnaround"],
          "lightsFrom": ["dusk"],
        },
      },
    },
  },
}
```

With the input `turret.voxj`, `--profile small` expands to

```sh
--width 512
--height 512
--background '#202020'
--view-orbit hero 45 30 fit      # viewsFrom: turnaround, then hero
--view-orbit front 0 0 fit
--view-orbit right 90 0 fit
--view-orbit back 180 0 fit
--view-orbit left -90 0 fit
--image hero                     # imagesFrom: turnaround, then hero
--image front
--image right
--image back
--image left
--light 0 directional            # lightsFrom: dusk
--light-frame 0 world
--light-angles 0 120 10
--light-color 0 '#FFB070'
--light-strength 0 2
--light 1 hemisphere
--light-sky 1 '#4060A0'
--light-ground 1 '#201810'
--light-strength 1 0.8
```

with the defaults elided, and under `--to png` writes `turret-hero.png`
through `turret-left.png` beside the input.

An explicit flag beats the profile: a hand-written flag replaces the element
claiming its destination, wherever it sits on the line. Two hand-written flags
colliding stays the error it always was, and a `--light-*` flag naming an index
the rig never declared still errors rather than growing the rig. A view's
transform is one element, so a flag posing a view replaces a profile's orbit
only with a whole pose. A rig is one element too: any `--light` declaration
replaces the stack's rig whole, where the other `--light-*` flags fill the
rig's lights element by element, so `--light-shadow 0 per-pixel` over `studio`
changes the key light's shadow alone.

## Stacking

Repeating `--profile` stacks the profiles in line order, so

```sh
vxl object render turret.voxj
  --profile front
  --profile top
  --profile flat
```

renders `front` and `top` under the `flat` headlight without a profile for
that combination. The views and the images merge by name, element by element,
and the lights as one rig. When two members set the same image setting, the
same element of one view or image, or the rig, the run errors and reports both.
`--views-from`, `--images-from`, and `--lights-from` join the stack with one
part each. The hand flags replace the
stack's elements as they replace one profile's.

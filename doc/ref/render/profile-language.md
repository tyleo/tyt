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

The checks run in four stages, so a mistake surfaces as early as it can. Every
run parses each `.vxlconfig` against the schema, where an unknown key or a
value out of range errors. Applying the stack resolves the profile names and
imports and merges the members. Lowering the stack and the flags into one
record checks that the views, lights, images, and sky fit together. The render
then checks the selection and resolves each transform against the document.

## Built-in profiles

The built-ins are the bottom layer of the [cascade](#loading). The binary
embeds them from
[`built_in_render_profiles.jsonc`](../../../projects/vxl/src/commands/object/object_render/internal/profile/built_in_render_profiles.jsonc)
and parses them with the config deserializer, so they take the same schema by
construction.

The seven view profiles each hold one orbit view at `fit` and an image of it,
both named for the profile, so `--profile front --profile top` renders `front`
and `top` in one run. `top` and `bottom` look along the up axis, where -Z is
up, and the front sits at the bottom of the image. `turnaround` imports five of
them and holds nothing else. `review` imports five views, makes the four sides
orthographic for checking proportions, and tiles all five into one sheet.
`review` also takes `glow`'s bloom to show how each emissive material glows.

`studio` is one key light in the `camera` frame, from the upper left of
whoever is looking, over a hemisphere light. A light in the `camera` frame
follows every view, so each view of a turnaround lights the same way. `flat`
is a headlight with no shadow, for judging color alone.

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

# Profile Language

_Part of the
[voxel rendering plan](../../plan/closed/voxel-rendering/README.md)._

A profile is a named piece of configuration whose elements stand for
[`vxl object render`](render.md) flags, among them a [sky](#skies) behind
the scene. `--profile` applies a profile whole,
`--views-from` applies only a profile's views, `--images-from` only its
images, and `--lights-from` only its light rig. Repeated `--profile` flags
[stack](#merging) their profiles.
[Built-in profiles](#built-in-profiles) ship in the binary, so
`--profile turnaround` works before any `.vxlconfig` exists. The rest are
user-defined under `.vxlconfig`'s `object.render.profiles` key. A profile can
build on other profiles with `basedOn`, import another profile's views with
`viewsFrom`, its images with `imagesFrom`, and its rig with `lightsFrom`. The
[profiles page](../profiles/README.md) holds the rules every profile type
shares.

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

  /** Mirrors `--profile` per entry: the profiles this one builds on. */
  basedOn?: string[];

  /** Mirrors `--to`; omitted, `terminal`. */
  to?: "terminal" | "png" | "mp4";

  /** Mirrors `--width`. */
  width?: number;

  /** Mirrors `--height`. */
  height?: number;

  /** Mirrors `--sky`: the [sky](#skies) behind the scene; omitted, white. */
  sky?: SkyEntry;

  /** Mirrors `--reflections`: what shiny surfaces reflect; omitted, the sky
   *  when the run sets one, else the rig's hemisphere lights. */
  reflections?: "hemisphere" | "sky";

  /** Mirrors `--occlusion`; omitted, `corner`. */
  occlusion?: "none" | "corner";

  /** Mirrors `--scene-scale`; omitted, `1`. */
  sceneScale?: number;

  /** Mirrors the `--bloom-*` flags: the [bloom](contract.md#bloom) over
   *  the emissive materials; omitted, the run skips the pass. */
  bloom?: Bloom;

  /** Mirrors `--still`, `--filmstrip`, or `--play`; omitted, the model at
   *  rest. */
  pose?: Pose;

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

  /** Mirrors the `--light-*` flags, its list position the `<light-index>`.
   *  `[]` sets a rig with no lights. */
  lights?: LightEntry[];
}

/** A bloom; each element mirrors a `--bloom-*` flag. */
interface Bloom {
  /** Mirrors `--bloom-strength`; omitted, `1`. `0` skips the pass. */
  strength?: number;

  /** Mirrors `--bloom-radius`, a fraction of the shorter image side;
   *  omitted, `0.03`. */
  radius?: number;

  /** Mirrors `--bloom-threshold`, a level in linear light that an
   *  emission's brightest channel must exceed; omitted, `1`. */
  threshold?: number;
}

/** The run's pose of the model. Mirrors the pose flag of its kind. */
type Pose =
  | {
      kind: "filmstrip";
      clip: string;
      /** 2 or more. */
      frames: number;
    }
  | {
      kind: "play";
      clip: string;
      /** Frames per second, 1 or more. */
      fps: number;
    }
  | {
      kind: "still";
      clip: string;
      /** Seconds into the clip, 0 or more. */
      seconds: number;
    };

type Vec3 = [number, number, number];
type Quat = [number, number, number, number];

/** A view. */
interface ViewEntry {
  /** Mirrors `--view-frame`, `--view-position`, and a rotation flag, or
   *  `--view-orbit` for the whole element. Omitted, the flags set it. */
  transform?: PoseTransform;

  /** Mirrors `--view-projection`, `--view-fov`, and `--view-scale`;
   *  omitted, `perspective` at its default field of view. */
  projection?: Projection;

  /** Mirrors `--view-select`, hierarchy-path globs; omitted, the rendered
   *  objects. The subject that `subject` and `orbit` are about. */
  select?: string[];
}

/** A view's projection. Mirrors `--view-projection <view> <kind>`. */
type Projection =
  | {
      kind: "perspective";
      /** Mirrors `--view-fov`, the vertical field of view in degrees;
       *  omitted, `35`. */
      fov?: number;
    }
  | {
      kind: "orthographic";
      /** Mirrors `--view-scale`, the world units across the shorter image
       *  side; omitted, `fit`. */
      scale?: number | "fit";
    };

/** An image the run writes. Mirrors `--image <image>` and
 *  `--image-kind <image> <kind>`. */
type ImageEntry =
  | {
      kind: "view";
      /** Mirrors `--image-view`; omitted, the image's name. */
      view?: string;
    }
  | {
      kind: "sheet";
      /** Mirrors `--image-views` per entry, the tiles in order. */
      views: string[];
      /** Mirrors `--image-border-width` in pixels; omitted, `8`. */
      borderWidth?: number;
      /** Mirrors `--image-border-color`; omitted, `#808080`. */
      borderColor?: string;
    };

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
with views and no image errors, and one with no rig uses the built-in `studio`
rig. `--profile turnaround --profile dusk` composes views and images with a
light rig.

An empty `lights` list sets a rig with no lights. The empty list claims the rig
like any other list, so a run under it takes no default rig and renders only the
emissive materials and the sky's reflections. A `--light` declaration still
replaces the empty list whole.

A `--view-*` flag that creates a view also gives the view an image of its
name, so `--view-orbit close 30 20 fit` adds a close-up. Once a run gives an
`--image*` flag, the flags declare every image. A view a flag creates or
changes that no image draws errors.

## Skies

A profile's `sky` lays a [sky](contract.md#sky) behind the scene. The sky
comes from a `*.sky.json` or is written in place:

```ts
/** Where a profile's sky comes from. */
type SkyEntry =
  /** The sky at `key` in the `*.sky.json` at `path`. */
  | { kind: "file"; path: string; key: string }
  /** A sky written in place. */
  | { kind: "embedded"; value: Sky };
```

A `*.sky.json` holds each of its skies in the `Sky` shape that the
[voxel sky plan's formats](../../plan/closed/voxel-sky/formats.md#a-sky) gives:
a background of one color, a cube, or an equirectangular image, under the
sky's sprites. Paths in either kind are relative to the directory of the
`.vxlconfig` holding the profile. A built-in profile has no directory, so it
has no sky. The sky's sun follows the rig's first directional light and
shows where the shadows say the sun is. The image keeps a color's alpha
where no ray hits.

A profile's `reflections` decides what shiny surfaces reflect: the sky, or the
rig's hemisphere lights while the sky fills the background. The
[render reference](render.md#options) holds the rule for a run without a sky.

## Output and pose

A profile's `to` decides where the images go. Its `pose` poses the model, and
any pose flag replaces it whole, whatever its kind. The
[render reference](render.md) holds the rules for each output and pose. A
profile that writes a clip's MP4s sets `to` and a play `pose`:

```jsonc
{
  "object": {
    "render": {
      "profiles": {
        "recoil-video": {
          "description": "The recoil clip at 30 frames per second",
          "to": "mp4",
          "pose": { "kind": "play", "clip": "recoil", "fps": 30 },
        },
      },
    },
  },
}
```

With the input `turret.voxj`, `--profile recoil-video` writes
`turret-recoil.mp4`, and

```sh
vxl object render turret.voxj
  --profile recoil-video
  --to png
  --still recoil 0.5
```

writes `turret-recoil-0.5.png` because the flags replace both settings.

## Loading

The profiles load as the [profiles page](../profiles/README.md#loading) lays
out, with the built-ins beneath every `.vxlconfig`.

The checks run in four stages, so a mistake surfaces as early as it can. Every
run parses each `.vxlconfig` against the schema, where an unknown key, a key the
entry's `kind` does not take, or a value out of range errors. So do an empty
`select` or `views` list, a spot's inner cone angle at or past its outer, and a
sheet listing a view twice. Applying the stack resolves the profile names and
imports and merges the members. Lowering the stack and the flags into one record
checks that the views, lights, images, sky, reflections, output, and pose fit
together. The render then checks the selection and resolves each transform
against the document.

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

`studio` is one key light in the `camera` frame, from the upper left of
whoever is looking, over a hemisphere light. A light in the `camera` frame
follows every view, so each view of a turnaround lights the same way. `flat`
is a headlight with no shadow, for judging color alone. `dark` is a rig with
no lights.

`glow` turns the [bloom](contract.md#bloom) on over the emissive materials.
With no view and no rig, it stacks over any of them:
`--profile turnaround --profile glow` renders the turnaround under `studio`
with the emissive materials glowing. `review` builds on `glow` to show how
each emissive material glows, so the two stack without an overlap.
`--bloom-strength 0` turns `review`'s bloom off.

## User-defined profiles

Every other profile lives under `.vxlconfig`'s `object.render.profiles` key,
in the same schema, and may build on the built-ins. Three examples follow:

1. `dusk`: a low warm key light under a blue sky, a rig to compose with any
   view set
2. `iso`: an orthographic view from the front-left-top
3. `small`: `turnaround`'s views over `dusk`'s rig at 512 by 512 on a clear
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
              "projection": { "kind": "orthographic" },
            },
          },
          "images": { "iso": { "kind": "view" } },
        },

        // Every part imported; the profile adds the image settings alone.
        "small": {
          "description": "The turnaround under dusk at half size on a clear background",
          "width": 512,
          "height": 512,
          "sky": {
            "kind": "embedded",
            "value": { "background": { "kind": "color", "color": "#FFFFFF00" } },
          },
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
--sky '{"kind": "embedded", "value": {"background": {"kind": "color", "color": "#FFFFFF00"}}}'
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

A view's projection and an image each take a `kind`, and the kind decides which
flags apply. `--view-fov front 50` under `review` errors because `review`'s
`front` is orthographic. The [flag reference](render.md#options) holds the
rules for changing a kind under `--view-projection` and `--image-kind`.

## Merging

Repeating `--profile` stacks the profiles, so

```sh
vxl object render turret.voxj
  --profile front
  --profile top
  --profile flat
```

renders `front` and `top` under the `flat` headlight without a profile for
that combination.

Each view merges by name, with its transform, its projection, and its `select`
as three separate elements. Each image merges by name as one element, and the
lights merge as one rig. Every setting outside the three parts, such as the
bloom, merges as one element. The [profiles page](../profiles/README.md#merging)
holds the rules that decide which setting wins.

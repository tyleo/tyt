import * as check from "./check.ts";
import { Material, trackValue } from "./material.ts";
import { Part } from "./part.ts";
import type { Axis, AxisRotation, Interpolation, Vec3 } from "./types.ts";

/** The root part, which a script reaches only through `root`. */
export class Root {
  /** The root part that `root` holds. */
  constructor() {
    Object.freeze(this);
  }
}

/** The part the steps and parts outside every part belong to. */
export const root: Root = new Root();

/** The fields a track holds before the builder writes its clip. */
export type TrackEntry =
  | RigidTrackEntry
  | FlipbookTrackEntry
  | PaletteTrackEntry;

/** A track made by `rigidTrack`. */
export interface RigidTrackEntry {
  readonly kind: "rigid";

  readonly part: Part | Root;

  readonly path: "offset" | "rotation";

  readonly interpolation: Interpolation;

  readonly times: readonly number[];

  /** A rotation takes the document's `{ axis, degrees }` form. */
  readonly values: readonly (Vec3 | readonly SdfjAxisRotation[])[];
}

/** An axis rotation as the document writes it. */
export interface SdfjAxisRotation {
  readonly axis: Axis;

  readonly degrees: number;
}

/** A track made by `flipbookTrack`. */
export interface FlipbookTrackEntry {
  readonly kind: "flipbook";

  readonly flipbook: Part;

  readonly times: readonly number[];

  readonly frames: readonly number[];
}

/** A track made by `paletteTrack`. */
export interface PaletteTrackEntry {
  readonly kind: "palette";

  readonly material: Material;

  readonly property: string;

  readonly interpolation: Interpolation;

  readonly times: readonly number[];

  readonly values: readonly unknown[];
}

/** The keys that drive one field of a part or one property of a material. */
export class Track {
  readonly #entry: TrackEntry;

  /** The track holding `entry`. */
  constructor(entry: TrackEntry) {
    this.#entry = entry;
    Object.freeze(this);
  }

  /** The fields `track` holds. */
  static entry(track: Track): TrackEntry {
    return track.#entry;
  }
}

/** The fields a clip holds before the builder writes it. */
export interface ClipEntry {
  readonly name: string;

  readonly tracks: readonly Track[];
}

/** Tracks that play together on one timeline. */
export class Clip {
  readonly #entry: ClipEntry;

  /** The clip holding `entry`. */
  constructor(entry: ClipEntry) {
    this.#entry = entry;
    Object.freeze(this);
  }

  /** The fields `clip` holds. */
  static entry(clip: Clip): ClipEntry {
    return clip.#entry;
  }
}

/** The clip `name` that plays `tracks`. */
export function clip(name: string, tracks: Track[]): Clip {
  const call = `clip ${JSON.stringify(check.text("clip name", name))}`;
  return new Clip({
    name,
    tracks: check.list(
      `${call} tracks`,
      tracks,
      "an array of Tracks",
      (trackPath, track) => check.instance(trackPath, track, Track),
    ),
  });
}

/**
 * The track that moves or turns `part`, which is `root`, a flipbook, or a
 * joint. A cubic rotation's tangents are angular velocities in degrees per
 * second.
 */
export function rigidTrack(
  part: Part | Root,
  path: "offset" | "rotation",
  interpolation: Interpolation,
  keys: { times: number[]; values: (Vec3 | AxisRotation[])[] },
): Track {
  const driven = part === root || part instanceof Part
    ? part
    : check.fail("rigidTrack part", "a Part or root", part);
  const label = driven instanceof Part
    ? JSON.stringify(Part.entry(driven).name)
    : "root";
  const field = check.rigidPath(`rigidTrack ${label} path`, path);
  const call = `rigidTrack ${label} ${field}`;
  const blend = check.interpolation(`${call} interpolation`, interpolation);
  const { times, items } = trackKeys(call, keys, "values");
  return new Track({
    kind: "rigid",
    part: driven,
    path: field,
    interpolation: blend,
    times,
    values: items.map((value, index) => {
      const itemPath = `${call} keys.values[${index}]`;
      return field === "offset" || isTangent(blend, index)
        ? check.vec3(itemPath, value)
        : check.list(
          itemPath,
          value,
          "an array of AxisRotations",
          (rotationPath, rotation) => {
            const [axis, degrees] = check.axisRotation(rotationPath, rotation);
            return { axis, degrees };
          },
        );
    }),
  });
}

/** The track that switches the frame `flipbook` shows. */
export function flipbookTrack(
  flipbook: Part,
  keys: { times: number[]; frames: number[] },
): Track {
  check.instance("flipbookTrack flipbook", flipbook, Part);
  const call = `flipbookTrack ${JSON.stringify(Part.entry(flipbook).name)}`;
  const { times, items } = trackKeys(call, keys, "frames");
  return new Track({
    kind: "flipbook",
    flipbook,
    times,
    frames: items.map((frame, index) =>
      check.wholeAtLeast(`${call} keys.frames[${index}]`, frame, 0)
    ),
  });
}

/**
 * The track that changes the property `property` of `material`. A color takes
 * hex text, and its tangents count linear light per second.
 */
export function paletteTrack(
  material: Material,
  property: string,
  interpolation: Interpolation,
  keys: { times: number[]; values: unknown[] },
): Track {
  check.instance("paletteTrack material", material, Material);
  const name = check.text("paletteTrack property", property);
  const call = `paletteTrack ${JSON.stringify(name)}`;
  const blend = check.interpolation(`${call} interpolation`, interpolation);
  const { times, items } = trackKeys(call, keys, "values");
  return new Track({
    kind: "palette",
    material,
    property: name,
    interpolation: blend,
    times,
    values: items.map((value, index) =>
      trackValue(
        `${call} keys.values[${index}]`,
        material,
        name,
        value,
        isTangent(blend, index),
      )
    ),
  });
}

/** The times of `keys` and the `itemKey` items that go with them. */
function trackKeys(
  call: string,
  keys: unknown,
  itemKey: "values" | "frames",
): { times: number[]; items: unknown[] } {
  if (!check.isPlainObject(keys)) {
    check.fail(`${call} keys`, `an object of times and ${itemKey}`, keys);
  }
  const unknownKey = Object.keys(keys).find((key) =>
    key !== "times" && key !== itemKey
  );
  if (unknownKey !== undefined) {
    throw new Error(`${call} keys hold no ${JSON.stringify(unknownKey)}`);
  }
  const times = check.list(
    `${call} keys.times`,
    keys.times,
    "an array of finite numbers",
    check.finite,
  );
  if (times.length === 0) {
    check.fail(
      `${call} keys.times`,
      "an array of at least one time",
      keys.times,
    );
  }
  const items = keys[itemKey];
  if (!Array.isArray(items)) {
    check.fail(`${call} keys.${itemKey}`, "an array", items);
  }
  return { times, items: [...items] };
}

/** Whether the value at `index` of a track under `interpolation` is a tangent. */
function isTangent(interpolation: Interpolation, index: number): boolean {
  return interpolation === "CUBICSPLINE" && index % 3 !== 1;
}

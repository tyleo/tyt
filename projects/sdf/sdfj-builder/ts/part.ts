import * as check from "./check.ts";
import { Step } from "./step.ts";
import type { AxisRotation, Vec3 } from "./types.ts";

/** The fields a part holds before the builder writes its node and objects. */
export type PartEntry = ListPartEntry | FlipbookPartEntry;

/** The fields that place a part. */
interface PartPlacement {
  /** The name of the part's node and objects. */
  readonly name: string;

  /** The joint the part turns about. */
  readonly pivot?: Vec3;

  /** The move of the part's steps, child parts, and pivot. */
  readonly offset?: Vec3;

  /** The rotations of the part about its pivot, in order. */
  readonly rotation?: readonly AxisRotation[];
}

/** A part made by `part`. */
export interface ListPartEntry extends PartPlacement {
  readonly kind: "node";

  /** Whether the part keeps its node when the hierarchy flattens. */
  readonly joint?: boolean;

  /** The part's steps and child parts in list order. */
  readonly list: readonly (Step | Part)[];
}

/** A part made by `flipbook`. */
export interface FlipbookPartEntry extends PartPlacement {
  readonly kind: "flipbook";

  /** The frame shown at rest, as an index into `frames`. Left out, the first. */
  readonly restFrame?: number;

  /** Each frame's steps in list order. */
  readonly frames: readonly (readonly Step[])[];
}

/** Steps, or frames of steps, that voxelize under a node turning about a joint. */
export class Part {
  readonly #entry: PartEntry;

  /** The part holding `entry`. */
  constructor(entry: PartEntry) {
    this.#entry = entry;
    Object.freeze(this);
  }

  /** The fields `part` holds. */
  static entry(part: Part): PartEntry {
    return part.#entry;
  }
}

/** The part `name` that voxelizes `list` and turns about `pivot`. */
export function part(
  name: string,
  options: {
    pivot?: Vec3;
    offset?: Vec3;
    rotation?: AxisRotation[];
    joint?: boolean;
  },
  list: (Step | Part)[],
): Part {
  const path = `part ${JSON.stringify(check.text("part name", name))}`;
  const option = check.knownOptions(path, options, [
    "pivot",
    "offset",
    "rotation",
    "joint",
  ]);
  return new Part({
    kind: "node",
    ...placement(path, name, option),
    joint: check.optional(`${path} joint`, option.joint, check.boolean),
    list: stepsAndParts(`${path} list`, list),
  });
}

/**
 * The part `name` that shows one of `frames` at a time and turns about
 * `pivot`. It shows the first frame at rest.
 */
export function flipbook(
  name: string,
  options: {
    pivot?: Vec3;
    offset?: Vec3;
    rotation?: AxisRotation[];
  },
  frames: Step[][],
): Part {
  const path = `flipbook ${JSON.stringify(check.text("flipbook name", name))}`;
  const option = check.knownOptions(path, options, [
    "pivot",
    "offset",
    "rotation",
  ]);
  return new Part({
    kind: "flipbook",
    ...placement(path, name, option),
    frames: nonEmpty(
      `${path} frames`,
      frames,
      "an array of at least one frame",
      check.list(
        `${path} frames`,
        frames,
        "an array of frames",
        (framePath, frame) =>
          nonEmpty(
            framePath,
            frame,
            "an array of at least one Step",
            check.list(
              framePath,
              frame,
              "an array of Steps",
              (stepPath, step) => check.instance(stepPath, step, Step),
            ),
          ),
      ),
    ),
  });
}

/** A copy of the array `value` of steps and parts. */
export function stepsAndParts(path: string, value: unknown): (Step | Part)[] {
  return check.list(
    path,
    value,
    "an array of Steps and Parts",
    (itemPath, item) =>
      item instanceof Step || item instanceof Part
        ? item
        : check.fail(itemPath, "a Step or a Part", item),
  );
}

/** The fields that place the part `name` from its options `option`. */
function placement(
  path: string,
  name: string,
  option: Readonly<Record<string, unknown>>,
): PartPlacement {
  return {
    name,
    pivot: check.optional(`${path} pivot`, option.pivot, check.vec3),
    offset: check.optional(`${path} offset`, option.offset, check.vec3),
    rotation: check.optional(
      `${path} rotation`,
      option.rotation,
      (rotationPath, value) =>
        check.list(
          rotationPath,
          value,
          "an array of AxisRotations",
          check.axisRotation,
        ),
    ),
  };
}

/** `items`, the checked copy of the array `value`, unless it is empty. */
function nonEmpty<T>(
  path: string,
  value: unknown,
  expectation: string,
  items: T[],
): T[] {
  return items.length > 0 ? items : check.fail(path, expectation, value);
}

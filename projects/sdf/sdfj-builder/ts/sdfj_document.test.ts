import assert from "node:assert/strict";
import { clip, rigidTrack, root } from "./clip.ts";
import type { Entry } from "./entry.ts";
import { Font } from "./font.ts";
import { libraryGlobals } from "./library.ts";
import { material } from "./material.ts";
import { modelList } from "./model_list.ts";
import { part } from "./part.ts";
import { putApiInScope } from "./put_api_in_scope.ts";
import { sphere } from "./primitives.ts";
import { text } from "./primitives2d.ts";
import { extrude } from "./profiles.ts";
import { sdfjDocument, type SdfjNames } from "./sdfj_document.ts";
import { sdfjJson } from "./sdfj_json.ts";
import { add } from "./step.ts";
import {
  ball,
  BALL_ENTRY,
  black,
  document,
  library,
  white,
} from "./test/tables.ts";

const OAK = { baseColor: "#8A5A2B", roughness: 0.8 };

const BARK = { baseColor: "#4A3020" };

const LEAF = { baseColor: "#3A7A2A" };

/** The `nodes` entry of a part that sets at most its `offset`. */
function node(
  name: string,
  childObjects: number[],
  childNodes: number[],
  offset = [0, 0, 0],
): Entry {
  return {
    kind: "node",
    name,
    pivot: [0, 0, 0],
    offset,
    rotation: [],
    joint: false,
    childObjects,
    childNodes,
  };
}

/** The `steps` entry of an `add` of `material`. */
function addEntry(name: string, shape: number, material: number): Entry {
  return {
    kind: "add",
    name,
    shape,
    material: { kind: "material", material },
  };
}

/** `names` with an empty map for each table it lacks. */
function names(names: Partial<SdfjNames>): SdfjNames {
  return {
    shapes3d: {},
    shapes2d: {},
    materials: {},
    patterns: {},
    steps: {},
    parts: {},
    clips: {},
    ...names,
  };
}

Deno.test("the chair writes the sdfj format's chair", async () => {
  putApiInScope([library("materials", [["oak", material(OAK)]])], [], {});
  const chair = await import("./test/chair.ts");
  const oak = (axis: string, seed: number) => ({
    kind: "grain",
    materials: [1, 2, 3],
    axis,
    period: 0.05,
    warp: 0.75 * 0.05,
    seed,
  });
  const pattern = (name: string, shape: number, pattern: number) => ({
    kind: "add",
    name,
    shape,
    material: { kind: "pattern", pattern },
  });
  assert.deepStrictEqual(sdfjJson(sdfjDocument("chair", modelList(chair))), {
    version: 1,
    main: {
      runtimeState: {
        shapes3d: [
          {
            kind: "lathe",
            points: [[0.0375, 0], [0.03, 0.15], [0.045, 0.225], [0.03, 0.425]],
            axis: "y",
            center: [0, 0, 0],
          },
          { kind: "translate", shape: 0, offset: [0.2, 0, 0.2] },
          { kind: "mirror", shape: 1, axes: "xz", center: [0, 0, 0] },
          {
            kind: "box",
            min: [-0.25, 0.425, -0.25],
            max: [0.25, 0.475, 0.25],
            round: 0,
          },
        ],
        shapes2d: [],
        fonts: [],
        materials: [
          {
            kind: "material",
            properties: {
              baseColor: {
                kind: "vec-4-float",
                value: [
                  0.25415209433082675,
                  0.10224173308810132,
                  0.024157632448504756,
                  1,
                ],
              },
              roughness: { kind: "float", value: 0.8 },
            },
          },
          { kind: "shade", shades: 0, index: 0 },
          { kind: "shade", shades: 0, index: 1 },
          { kind: "shade", shades: 0, index: 2 },
        ],
        shades: [{ base: 0, color: "baseColor", count: 3, spread: 0.05 }],
        patterns: [oak("y", 1), oak("x", 2)],
        steps: [pattern("legs", 2, 0), pattern("seat", 3, 1)],
        objects: [{ name: "chair", steps: [0, 1] }],
        nodes: [node("chair", [0], [])],
        rootNodes: [0],
        animations: [],
        names: names({ materials: { oak: 0 } }),
      },
    },
  });
});

Deno.test("the forest writes the sdfj format's forest", async () => {
  putApiInScope(
    [
      library("materials", [
        ["bark", material(BARK)],
        ["leaf", material(LEAF)],
      ]),
    ],
    [],
    {},
  );
  const forest = await import("./test/forest.ts");
  assert.deepStrictEqual(sdfjJson(sdfjDocument("forest", modelList(forest))), {
    version: 1,
    main: {
      runtimeState: {
        shapes3d: [
          {
            kind: "cylinder",
            a: [0, 0, 0],
            b: [0, 0.5, 0],
            radius: 0.05,
            round: 0,
          },
          { kind: "sphere", center: [0, 0.65, 0], radius: 0.25 },
          {
            kind: "ellipsoid",
            center: [0, 0.05, 0],
            radii: [0.05, 0.05, 0.075],
          },
        ],
        shapes2d: [],
        fonts: [],
        materials: [
          {
            kind: "material",
            properties: {
              baseColor: {
                kind: "vec-4-float",
                value: [
                  0.06847816984440017,
                  0.0295568344378088,
                  0.014443843596092545,
                  1,
                ],
              },
            },
          },
          {
            kind: "material",
            properties: {
              baseColor: {
                kind: "vec-4-float",
                value: [
                  0.042311410620809675,
                  0.1946178304415758,
                  0.02315336617811041,
                  1,
                ],
              },
            },
          },
          {
            kind: "material",
            properties: {
              baseColor: {
                kind: "vec-4-float",
                value: [
                  0.5775804404296506,
                  0.4793201831008268,
                  0.35153259950043936,
                  1,
                ],
              },
            },
          },
        ],
        shades: [],
        patterns: [],
        steps: [
          addEntry("trunk", 0, 0),
          addEntry("crown", 1, 1),
          addEntry("body", 2, 2),
        ],
        objects: [
          { name: "tree", steps: [0, 1] },
          { name: "rabbit", steps: [2] },
        ],
        nodes: [
          node("tree", [0], []),
          node("rabbit", [1], []),
          node("rabbit.1", [], [1], [0.15, 0, 0.15]),
          node("tree.1", [], [0, 2], [-0.75, 0, 0]),
          node("tree.2", [], [0], [0, 0, -0.5]),
          node("rabbit.2", [], [1], [-0.15, 0, 0.15]),
          node("tree.3", [], [0, 5], [0.75, 0, 0]),
          node("forest", [], [3, 4, 6]),
        ],
        rootNodes: [7],
        animations: [],
        names: names({ materials: { bark: 0, leaf: 1 } }),
      },
    },
  });
});

Deno.test("a shape feeding several steps writes one entry", () => {
  const { shapes3d, steps } = document([
    add("first", ball, white),
    add("second", ball, white),
  ]);
  assert.deepStrictEqual(shapes3d, [BALL_ENTRY]);
  assert.deepStrictEqual(steps, [
    addEntry("first", 0, 0),
    addEntry("second", 0, 0),
  ]);
});

Deno.test("a value built twice writes one entry", () => {
  const leg = () => part("leg", {}, [add("leg", sphere([0, 0, 0], 1), white)]);
  const { shapes3d, steps, objects } = document([leg(), leg()]);
  assert.deepStrictEqual(shapes3d, [BALL_ENTRY]);
  assert.deepStrictEqual(steps, [addEntry("leg", 0, 0)]);
  assert.deepStrictEqual(objects, [
    { name: "leg", steps: [0] },
    { name: "leg", steps: [0] },
  ]);
});

Deno.test("without interning a value built twice writes two entries", () => {
  const { shapes3d } = sdfjDocument(
    "model",
    [
      add("first", sphere([0, 0, 0], 1), white),
      add("second", sphere([0, 0, 0], 1), white),
    ],
    [],
    false,
  );
  assert.deepStrictEqual(shapes3d, [BALL_ENTRY, BALL_ENTRY]);
});

Deno.test("an empty model writes only its root node", () => {
  assert.deepStrictEqual(document([]).nodes, [node("model", [], [])]);
});

Deno.test("each named export writes its entry under its name", () => {
  const seat = add("seat", ball, white);
  const arm = part("arm", {}, [add("arm", ball, black)]);
  const hop = clip("hop", [
    rigidTrack(root, "offset", "STEP", { times: [0], values: [[0, 1, 0]] }),
  ]);
  const written = sdfjDocument("model", [seat], [
    ["arm", arm],
    ["hop", hop],
    ["seat", seat],
    ["snow", white],
    ["white", white],
  ]);
  assert.deepStrictEqual(written.materials, [
    {
      kind: "material",
      properties: { baseColor: { kind: "vec-4-float", value: [1, 1, 1, 1] } },
    },
    {
      kind: "material",
      properties: { baseColor: { kind: "vec-4-float", value: [0, 0, 0, 1] } },
    },
  ]);
  assert.deepStrictEqual(written.rootNodes, [0]);
  assert.deepStrictEqual(written.animations.map(({ name }) => name), ["hop"]);
  assert.deepStrictEqual(
    written.names,
    names({
      shapes3d: {},
      materials: { snow: 0, white: 0 },
      steps: { seat: 0 },
      parts: { arm: 1 },
      clips: { hop: 0 },
    }),
  );
});

Deno.test("two different entries taking one name errors", () => {
  const { mat } = libraryGlobals([library("woods", [["oak", white]])]);
  assert.throws(
    () => sdfjDocument("model", [add("seat", ball, mat.oak)], [["oak", black]]),
    { message: 'two different Materials take the name "oak"' },
  );
});

Deno.test("texts in one font write one fonts entry", () => {
  const sign = new Font({ kind: "installed", name: "sign", font: "Futura" });
  const letters = (string: string) =>
    extrude(text(sign, string, 0.1), { from: 0, to: 0.01 });
  const { fonts, shapes2d } = document([
    add("open", letters("OPEN"), white),
    add("shut", letters("SHUT"), white),
  ]);
  assert.deepStrictEqual(fonts, [Font.entry(sign)]);
  assert.deepStrictEqual(shapes2d.map(({ font }) => font), [0, 0]);
});

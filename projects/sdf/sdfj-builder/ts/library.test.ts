import assert from "node:assert/strict";
import { clip, paletteTrack, rigidTrack, root } from "./clip.ts";
import { Font } from "./font.ts";
import { libraryGlobals } from "./library.ts";
import { type Material, material } from "./material.ts";
import { flipbook, part } from "./part.ts";
import { cells, grain } from "./pattern.ts";
import { box } from "./primitives.ts";
import { text } from "./primitives2d.ts";
import type { Shape2d } from "./shape2d.ts";
import { extrude } from "./profiles.ts";
import {
  type NamedValue,
  type SdfjDocument,
  sdfjDocument,
} from "./sdfj_document.ts";
import { sdfjDocumentFromJson, sdfjJson } from "./sdfj_json.ts";
import { add, coat, paint } from "./step.ts";
import { ball, disk, library, white } from "./test/tables.ts";

const walnut = material({ baseColor: "#5C4033", roughness: 0.6 });

const leg = extrude(disk, { from: 0, to: 0.4 }).translate([0.15, 0, 0.15]);

const legs = add(
  "legs",
  leg.mirror("xz"),
  grain(walnut, 0.05, { axis: "y", seed: 1 }),
);

const tiles = cells([walnut], 0.1, {
  seed: 2,
  border: { material: white, width: 0.01 },
});

const stool = part("stool", { pivot: [0, 0.2, 0] }, [
  legs,
  coat("trim", walnut, 0.05, {
    sides: ["+y"],
    within: box([-1, 0, -1], [1, 1, 1]),
    onto: [legs],
  }),
  paint("tiles", ball, tiles, { onto: [legs] }),
  part("cushion", { offset: [0, 0.4, 0], rotation: [["y", 45]] }, [
    add("cushion", ball, white),
  ]),
]);

/** The library of the stool's exports. */
const WOODS = library("woods", [
  ["leg", leg],
  ["stool", stool],
  ["walnut", walnut],
]);

Deno.test("a library part writes the document the part wrote", () => {
  const { lib } = libraryGlobals([WOODS]);
  assert.deepStrictEqual(
    sdfjDocument("woods", [lib.parts.stool]),
    sdfjDocument("woods", [stool], [
      ["leg", leg],
      ["stool", stool],
      ["walnut", walnut],
    ]),
  );
});

Deno.test("a library flipbook keeps its frames and rest frame", () => {
  const flame = flipbook("flame", { pivot: [0, 1, 0] }, [
    [add("low", ball, white)],
    [add("high", ball, walnut)],
  ]);
  const flames = library("flames", [["flame", flame]]);
  const { nodes: [root, node] } = flames.document.main.runtimeState;
  const { lib } = libraryGlobals([{
    ...flames,
    document: sdfjJson({
      ...sdfjDocumentFromJson(flames.document),
      nodes: [root, { ...node, restFrame: 1 }],
    }),
  }]);
  const { nodes, objects } = sdfjDocument("model", [lib.parts.flame]);
  assert.deepStrictEqual(objects, [
    { name: "flame", steps: [0] },
    { name: "flame", steps: [1] },
  ]);
  assert.deepStrictEqual(nodes[0], {
    kind: "flipbook",
    name: "flame",
    pivot: [0, 1, 0],
    offset: [0, 0, 0],
    rotation: [],
    restFrame: 1,
    frames: [0, 1],
  });
});

const glow = material(
  { baseColor: "#5C4033", roughness: 0.6, emissiveStrength: 1 },
  { intern: false },
);

const lid = part("lid", { pivot: [0, 1, 0], joint: true }, [
  add("lid", ball, walnut),
]);

const chest = part("chest", {}, [add("lamp", ball, glow), lid]);

const open = clip("open", [
  rigidTrack(lid, "rotation", "LINEAR", {
    times: [0, 1],
    values: [[["x", 0]], [["x", -100]]],
  }),
  paletteTrack(glow, "emissiveStrength", "LINEAR", {
    times: [0, 1],
    values: [1, 4],
  }),
]);

/** The exports of the chest library. */
const CHEST_EXPORTS: [string, NamedValue][] = [
  ["chest", chest],
  ["glow", glow],
  ["open", open],
];

Deno.test("a library clip writes the document the clip wrote", () => {
  const { lib } = libraryGlobals([library("chests", CHEST_EXPORTS)]);
  assert.deepStrictEqual(
    sdfjDocument("chests", [lib.parts.chest, lib.clips.open]),
    sdfjDocument("chests", [chest, open], CHEST_EXPORTS),
  );
});

Deno.test("a library material a clip drives keeps its own entry", () => {
  const { mat } = libraryGlobals([library("chests", CHEST_EXPORTS), WOODS]);
  const entries = (copied: Material, twin: Material) =>
    sdfjDocument("model", [
      add("copied", ball, copied),
      add("twin", ball, twin),
    ]).materials.length;
  const walnutTwin = material({ baseColor: "#5C4033", roughness: 0.6 });
  const glowTwin = material({
    baseColor: "#5C4033",
    roughness: 0.6,
    emissiveStrength: 1,
  });
  assert.equal(entries(mat.walnut, walnutTwin), 1);
  assert.equal(entries(mat.glow, glowTwin), 2);
});

Deno.test("a library clip that drives its library's root part errors", () => {
  const hop = clip("hop", [
    rigidTrack(root, "offset", "STEP", { times: [0], values: [[0, 1, 0]] }),
  ]);
  const { lib } = libraryGlobals([library("hops", [["hop", hop]])]);
  assert.throws(() => lib.clips.hop, {
    message:
      `library "hops" animations[0] rigidTracks[0] drives the library's root part, which a copied clip cannot drive`,
  });
});

Deno.test("a library value reads once however often a model uses it", () => {
  const { lib, mat } = libraryGlobals([WOODS]);
  assert.equal(mat.walnut, lib.materials.walnut);
  assert.equal(lib.parts.stool, lib.parts.stool);
  const { materials, names } = sdfjDocument("model", [
    add("seat", ball, mat.walnut),
    add("back", ball, mat.walnut),
  ]);
  assert.deepStrictEqual(materials, [
    {
      kind: "material",
      properties: {
        baseColor: {
          kind: "vec-4-float",
          value: [
            0.10702310297826761,
            0.05126945837404324,
            0.033104766570885055,
            1,
          ],
        },
        roughness: { kind: "float", value: 0.6 },
      },
    },
  ]);
  assert.deepStrictEqual(names.materials, { walnut: 0 });
});

Deno.test("a later library wins a name", () => {
  const pale = library("pale", [["walnut", white]]);
  const { mat } = libraryGlobals([WOODS, pale]);
  const { materials } = sdfjDocument("model", [add("seat", ball, mat.walnut)]);
  assert.deepStrictEqual(materials, [
    {
      kind: "material",
      properties: { baseColor: { kind: "vec-4-float", value: [1, 1, 1, 1] } },
    },
  ]);
});

Deno.test("an entry takes every name its library gives it", () => {
  const { mat } = libraryGlobals([
    library("woods", [["walnut", walnut], ["wood", walnut]]),
  ]);
  const { names } = sdfjDocument("model", [add("seat", ball, mat.wood)]);
  assert.deepStrictEqual(names.materials, { walnut: 0, wood: 0 });
});

Deno.test("a library text brings its font", () => {
  const data = { unitsPerEm: 1000, capHeight: 700, glyphs: {}, kerning: {} };
  const futura = { kind: "embedded", name: "sign", data };
  const plex = { kind: "file", name: "label", path: "../fonts/plex.otf" };
  const { lib } = libraryGlobals([
    library("signs", [
      ["open", text(new Font(futura), "OPEN", 0.1)],
      ["hours", text(new Font(plex), "9 to 5", 0.04)],
    ]),
  ]);
  const raised = (shape: Shape2d) => extrude(shape, { from: 0, to: 0.01 });
  const { fonts, shapes2d } = sdfjDocument("model", [
    add("hours", raised(lib.shapes2d.hours), white),
    add("open", raised(lib.shapes2d.open), white),
  ]);
  assert.deepStrictEqual(fonts, [plex, futura]);
  assert.deepStrictEqual(shapes2d.map(({ font }) => font), [0, 1]);
});

Deno.test("reading a name no library holds errors", () => {
  const { lib, mat } = libraryGlobals([WOODS, library("props", [])]);
  assert.throws(() => mat.oak, {
    message: 'mat has no material "oak" in the libraries "woods", "props"',
  });
  assert.throws(() => lib.shapes3d.stool, {
    message:
      'lib.shapes3d has no 3D shape "stool" in the libraries "woods", "props"',
  });
  assert.throws(() => Reflect.get(lib, "part"), {
    message: 'lib has no table "part"',
  });
  assert.throws(() => libraryGlobals([WOODS]).lib.steps.legs, {
    message: 'lib.steps has no step "legs" in the library "woods"',
  });
});

Deno.test("a node a part cannot write errors", () => {
  const nodes = (edit: (document: SdfjDocument) => void) => {
    const document = sdfjDocumentFromJson(structuredClone(WOODS.document));
    edit(document);
    const woods = { name: "woods", document: sdfjJson(document) };
    return () => libraryGlobals([woods]).lib.parts.stool;
  };
  // The cushion writes nodes[1] and objects[0], and the stool writes nodes[2]
  // and objects[1].
  assert.throws(
    nodes((document) => {
      document.nodes[2] = {
        ...document.nodes[2],
        childObjects: [0, 1],
      };
    }),
    {
      message:
        'library "woods" nodes[2] holds 2 objects, and a part holds at most one',
    },
  );
  assert.throws(
    nodes((document) => {
      document.objects[1] = { ...document.objects[1], name: "seat" };
    }),
    {
      message:
        `library "woods" nodes[2] holds objects[1] named "seat", and a part's object takes the part's name "stool"`,
    },
  );
  assert.throws(
    nodes((document) => {
      document.objects[1] = { ...document.objects[1], steps: [] };
    }),
    {
      message:
        'library "woods" nodes[2] holds objects[1] with no steps, and a part writes an object only for its steps',
    },
  );
  assert.throws(
    nodes((document) => {
      document.nodes[1] = { ...document.nodes[1], childObjects: [1] };
    }),
    {
      message:
        'library "woods" nodes[1] shares objects[1] with nodes[2], and each part holds its own object',
    },
  );
});

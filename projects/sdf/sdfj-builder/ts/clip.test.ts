import assert from "node:assert/strict";
import {
  type Clip,
  clip,
  flipbookTrack,
  paletteTrack,
  rigidTrack,
  root,
} from "./clip.ts";
import { json, material } from "./material.ts";
import { flipbook, part } from "./part.ts";
import { sdfjDocument } from "./sdfj_document.ts";
import { add } from "./step.ts";
import { ball, black, white } from "./test/tables.ts";
import type { Vec3 } from "./types.ts";

const arm = part("arm", { pivot: [0.1, 0.4, 0], joint: true }, [
  add("arm", ball, white),
]);

const eyes = flipbook("eyes", {}, [
  [add("eyes", ball, white)],
  [add("lids", ball, black)],
]);

const glow = material(
  { baseColor: "#301010", emissiveColor: "#FF4030", tags: json(["lamp"]) },
  { intern: false },
);

/** The `animations` table of a model that places the arm and eyes. */
function animations(...clips: Clip[]) {
  return sdfjDocument("robot", [arm, eyes, add("bulb", ball, glow), ...clips])
    .animations;
}

Deno.test("rigidTrack writes its node, path, and keys", () => {
  const greet = clip("greet", [
    rigidTrack(arm, "rotation", "LINEAR", {
      times: [0, 0.25],
      values: [[["z", 0]], [["z", 60], ["x", 5]]],
    }),
    rigidTrack(root, "offset", "STEP", {
      times: [0, 0.25],
      values: [[0, 0, 0], [0, 0.1, 0]],
    }),
  ]);
  assert.deepStrictEqual(animations(greet), [{
    name: "greet",
    rigidTracks: [
      {
        node: 0,
        path: "rotation",
        interpolation: "LINEAR",
        times: [0, 0.25],
        values: [
          [{ axis: "z", degrees: 0 }],
          [{ axis: "z", degrees: 60 }, { axis: "x", degrees: 5 }],
        ],
      },
      {
        node: 2,
        path: "offset",
        interpolation: "STEP",
        times: [0, 0.25],
        values: [[0, 0, 0], [0, 0.1, 0]],
      },
    ],
    flipbookTracks: [],
    paletteTracks: [],
  }]);
});

Deno.test("a cubic rotation's tangents are angular velocities", () => {
  const [{ rigidTracks: [track] }] = animations(clip("swing", [
    rigidTrack(arm, "rotation", "CUBICSPLINE", {
      times: [0.25],
      values: [[0, 0, 240], [["z", 60]], [0, 0, 240]],
    }),
  ])) as { rigidTracks: { values: unknown[] }[] }[];
  assert.deepStrictEqual(track.values, [
    [0, 0, 240],
    [{ axis: "z", degrees: 60 }],
    [0, 0, 240],
  ]);
});

Deno.test("flipbookTrack writes its flipbook's node and frames", () => {
  const blink = clip("blink", [
    flipbookTrack(eyes, { times: [0, 2, 2.1], frames: [0, 1, 0] }),
  ]);
  assert.deepStrictEqual(animations(blink)[0].flipbookTracks, [
    { node: 1, times: [0, 2, 2.1], frames: [0, 1, 0] },
  ]);
});

Deno.test("paletteTrack writes each value in its property's form", () => {
  const pulse = clip("pulse", [
    paletteTrack(glow, "emissiveColor", "CUBICSPLINE", {
      times: [0.5],
      values: [[0, 1.2, 0.1], "#FF0000", [0, 1.2, 0.1]],
    }),
    paletteTrack(glow, "baseColor", "LINEAR", {
      times: [0, 1],
      values: ["#00FF00", [0, 0, 1, 0.5]],
    }),
    paletteTrack(glow, "tags", "STEP", {
      times: [0, 1],
      values: [["lamp"], { lit: true }],
    }),
  ]);
  assert.deepStrictEqual(animations(pulse)[0].paletteTracks, [
    {
      material: 2,
      property: "emissiveColor",
      interpolation: "CUBICSPLINE",
      times: [0.5],
      values: [[0, 1.2, 0.1], [1, 0, 0], [0, 1.2, 0.1]],
    },
    {
      material: 2,
      property: "baseColor",
      interpolation: "LINEAR",
      times: [0, 1],
      values: [[0, 1, 0, 1], [0, 0, 1, 0.5]],
    },
    {
      material: 2,
      property: "tags",
      interpolation: "STEP",
      times: [0, 1],
      values: [["lamp"], { lit: true }],
    },
  ]);
});

Deno.test("a clip sorts its tracks by kind and keeps each kind's order", () => {
  const show = clip("show", [
    paletteTrack(glow, "roughness", "LINEAR", { times: [0], values: [1] }),
    flipbookTrack(eyes, { times: [0], frames: [1] }),
    rigidTrack(root, "offset", "STEP", { times: [0], values: [[0, 1, 0]] }),
    rigidTrack(arm, "offset", "STEP", { times: [0], values: [[1, 0, 0]] }),
  ]);
  const [{ rigidTracks, flipbookTracks, paletteTracks }] = animations(show) as {
    rigidTracks: { node: number }[];
    flipbookTracks: unknown[];
    paletteTracks: unknown[];
  }[];
  assert.deepStrictEqual(rigidTracks.map(({ node }) => node), [2, 0]);
  assert.equal(flipbookTracks.length, 1);
  assert.equal(paletteTracks.length, 1);
});

Deno.test("a track takes a Part, root, or a Material", () => {
  const keys = { times: [0], values: [[0, 0, 0] as Vec3] };
  assert.throws(() => rigidTrack(glow as never, "offset", "STEP", keys), {
    message: "rigidTrack part must be a Part or root, not a Material",
  });
  assert.throws(
    () => flipbookTrack(root as never, { times: [0], frames: [0] }),
    {
      message: "flipbookTrack flipbook must be a Part, not a Root",
    },
  );
  assert.throws(
    () =>
      paletteTrack(arm as never, "roughness", "STEP", {
        times: [0],
        values: [1],
      }),
    { message: "paletteTrack material must be a Material, not a Part" },
  );
  assert.throws(() => rigidTrack(root, "scale" as never, "STEP", keys), {
    message:
      'rigidTrack root path must be one of "offset", "rotation", not "scale"',
  });
  assert.throws(() => rigidTrack(root, "offset", "SMOOTH" as never, keys), {
    message:
      'rigidTrack root offset interpolation must be one of "STEP", "LINEAR", "CUBICSPLINE", not "SMOOTH"',
  });
});

Deno.test("a track's keys hold finite times and an array of values", () => {
  const offset = (keys: unknown) =>
    rigidTrack(root, "offset", "LINEAR", keys as never);
  assert.throws(() => offset({ times: [0], value: [[0, 0, 0]] }), {
    message: 'rigidTrack root offset keys hold no "value"',
  });
  assert.throws(() => offset({ times: [], values: [] }), {
    message:
      "rigidTrack root offset keys.times must be an array of at least one time, not []",
  });
  assert.throws(() => offset({ times: [0, NaN], values: [] }), {
    message:
      "rigidTrack root offset keys.times[1] must be a finite number, not NaN",
  });
  assert.throws(() => offset({ times: [0] }), {
    message:
      "rigidTrack root offset keys.values must be an array, not undefined",
  });
  assert.throws(() => flipbookTrack(eyes, { times: [0], frames: [0.5] }), {
    message:
      'flipbookTrack "eyes" keys.frames[0] must be a whole number of at least 0, not 0.5',
  });
});

Deno.test("a track's values take their path's or property's form", () => {
  assert.throws(
    () =>
      rigidTrack(arm, "rotation", "CUBICSPLINE", {
        times: [0],
        values: [[0, 0, 1], [0, 0, 1], [0, 0, 1]],
      }),
    {
      message:
        'rigidTrack "arm" rotation keys.values[1][0] must be an AxisRotation of an axis and finite degrees, not 0',
    },
  );
  assert.throws(
    () =>
      paletteTrack(glow, "baseColor", "CUBICSPLINE", {
        times: [0],
        values: [[0, 0, 0], "#FFFFFF", [0, 0, 0, 0]],
      }),
    {
      message:
        'paletteTrack "baseColor" keys.values[0] must be an array of 4 finite numbers, not [0, 0, 0]',
    },
  );
  const trim = material({ baseColor: "#301010", rim: "#FFC080" });
  assert.throws(
    () =>
      paletteTrack(trim, "rim", "CUBICSPLINE", {
        times: [0],
        values: [[0, 0, 0, 0], "#FFC080", [0, 0, 0]],
      }),
    {
      message:
        'paletteTrack "rim" keys.values[0] must be an array of 3 finite numbers, not [0, 0, 0, 0]',
    },
  );
  assert.throws(
    () =>
      paletteTrack(trim, "rim", "LINEAR", {
        times: [0],
        values: ["#FFC08080"],
      }),
    {
      message:
        'paletteTrack "rim" keys.values[0] must be #RRGGBB, not "#FFC08080"',
    },
  );
  assert.throws(
    () =>
      paletteTrack(glow, "emissiveStrength", "LINEAR", {
        times: [0],
        values: ["1"],
      }),
    {
      message:
        'paletteTrack "emissiveStrength" keys.values[0] must be a finite number, not "1"',
    },
  );
  assert.throws(
    () =>
      paletteTrack(glow, "tags", "STEP", { times: [0], values: [undefined] }),
    {
      message:
        'paletteTrack "tags" keys.values[0] must be a JSON value, not undefined',
    },
  );
});

import assert from "node:assert/strict";
import { flipbook, part } from "./part.ts";
import { add, paint } from "./step.ts";
import { ball, document, white } from "./test/tables.ts";

Deno.test("part writes an object for its steps and a node", () => {
  const arm = part("arm", { pivot: [1, 0, 0], offset: [0, 1, 0] }, [
    add("arm", ball, white),
  ]);
  const { objects, nodes, rootNodes } = document([arm]);
  assert.deepStrictEqual(objects, [{ name: "arm", steps: [0] }]);
  assert.deepStrictEqual(nodes, [
    {
      kind: "node",
      name: "arm",
      pivot: [1, 0, 0],
      offset: [0, 1, 0],
      rotation: [],
      joint: false,
      childObjects: [0],
      childNodes: [],
    },
    {
      kind: "node",
      name: "model",
      pivot: [0, 0, 0],
      offset: [0, 0, 0],
      rotation: [],
      joint: false,
      childObjects: [],
      childNodes: [0],
    },
  ]);
  assert.deepStrictEqual(rootNodes, [1]);
});

Deno.test("a part's rotations write in order", () => {
  const lid = part("lid", {
    pivot: [0, 1, 0],
    rotation: [["y", 120], ["x", -35]],
  }, [
    add("lid", ball, white),
  ]);
  const { nodes } = document([lid]);
  assert.deepStrictEqual(nodes[0], {
    kind: "node",
    name: "lid",
    pivot: [0, 1, 0],
    offset: [0, 0, 0],
    rotation: [{ axis: "y", degrees: 120 }, { axis: "x", degrees: -35 }],
    joint: false,
    childObjects: [0],
    childNodes: [],
  });
});

Deno.test("an axis rotation takes an axis and finite degrees", () => {
  assert.throws(() => part("lid", { rotation: [["w", 30]] } as never, []), {
    message: 'part "lid" rotation[0][0] must be one of "x", "y", "z", not "w"',
  });
  assert.throws(() => part("lid", { rotation: [["x", Infinity]] }, []), {
    message: 'part "lid" rotation[0][1] must be a finite number, not Infinity',
  });
  assert.throws(() => part("lid", { rotation: ["x", 30] } as never, []), {
    message:
      'part "lid" rotation[0] must be an AxisRotation of an axis and finite degrees, not "x"',
  });
});

Deno.test("a part writes whether it is a joint", () => {
  const { nodes } = document([
    part("lid", { joint: true }, [add("lid", ball, white)]),
    part("base", {}, [add("base", ball, white)]),
  ]);
  assert.deepStrictEqual(nodes.slice(0, 2).map(({ joint }) => joint), [
    true,
    false,
  ]);
  assert.throws(() => part("lid", { joint: "yes" } as never, []), {
    message: 'part "lid" joint must be true or false, not "yes"',
  });
});

Deno.test("a step in several lists writes one entry", () => {
  const shared = add("shared", ball, white);
  const { steps, objects } = document([
    part("left", {}, [shared]),
    part("right", {}, [shared]),
  ]);
  assert.deepStrictEqual(steps.length, 1);
  assert.deepStrictEqual(objects, [
    { name: "left", steps: [0] },
    { name: "right", steps: [0] },
  ]);
});

Deno.test("a part's list holds only steps and parts", () => {
  assert.throws(() => part("arm", {}, [ball as never]), {
    message: 'part "arm" list[0] must be a Step or a Part, not a Shape3d',
  });
  assert.throws(() => part("arm", { pivot: [0, 0, 0], turn: 1 } as never, []), {
    message: 'part "arm" takes no option "turn"',
  });
});

Deno.test("a flipbook writes an object per frame and rests on the first", () => {
  const lids = add("lids", ball, white);
  const eyes = flipbook("eyes", { pivot: [0, 1, 0] }, [
    [add("eyes", ball, white)],
    [lids, paint("glint", ball, white, { onto: [lids] })],
  ]);
  const { objects, nodes, rootNodes } = document([eyes]);
  assert.deepStrictEqual(objects, [
    { name: "eyes", steps: [0] },
    { name: "eyes", steps: [1, 2] },
  ]);
  assert.deepStrictEqual(nodes[0], {
    kind: "flipbook",
    name: "eyes",
    pivot: [0, 1, 0],
    offset: [0, 0, 0],
    rotation: [],
    restFrame: 0,
    frames: [0, 1],
  });
  assert.deepStrictEqual(nodes[1].childNodes, [0]);
  assert.deepStrictEqual(rootNodes, [1]);
});

Deno.test("a flipbook holds at least one frame of at least one step", () => {
  assert.throws(() => flipbook("eyes", {}, []), {
    message:
      'flipbook "eyes" frames must be an array of at least one frame, not []',
  });
  assert.throws(() => flipbook("eyes", {}, [[]]), {
    message:
      'flipbook "eyes" frames[0] must be an array of at least one Step, not []',
  });
  assert.throws(
    () => flipbook("eyes", {}, [[part("lid", {}, [])]] as never),
    { message: 'flipbook "eyes" frames[0][0] must be a Step, not a Part' },
  );
  assert.throws(() => flipbook("eyes", { joint: true } as never, [[]]), {
    message: 'flipbook "eyes" takes no option "joint"',
  });
});

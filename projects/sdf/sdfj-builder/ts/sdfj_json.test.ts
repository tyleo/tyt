import assert from "node:assert/strict";
import { sdfjDocument } from "./sdfj_document.ts";
import { sdfjDocumentFromJson, sdfjJson } from "./sdfj_json.ts";
import { add } from "./step.ts";
import { ball, white } from "./test/tables.ts";

Deno.test("sdfjJson nests every table and names map under main.runtimeState", () => {
  assert.deepStrictEqual(sdfjJson(sdfjDocument("model", [])), {
    version: 1,
    main: {
      runtimeState: {
        shapes3d: [],
        shapes2d: [],
        fonts: [],
        materials: [],
        shades: [],
        patterns: [],
        steps: [],
        objects: [],
        nodes: [{
          kind: "node",
          name: "model",
          pivot: [0, 0, 0],
          offset: [0, 0, 0],
          rotation: [],
          joint: false,
          childObjects: [],
          childNodes: [],
        }],
        rootNodes: [0],
        animations: [],
        names: {
          shapes3d: {},
          shapes2d: {},
          materials: {},
          patterns: {},
          steps: {},
          parts: {},
          clips: {},
        },
      },
    },
  });
});

Deno.test("sdfjDocumentFromJson reads the document sdfjJson wrote", () => {
  const document = sdfjDocument("model", [add("ball", ball, white)], [
    ["white", white],
  ]);
  assert.deepStrictEqual(sdfjDocumentFromJson(sdfjJson(document)), document);
});

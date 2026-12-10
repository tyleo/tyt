import assert from "node:assert/strict";
import * as check from "./check.ts";

Deno.test("an error shows the value it rejects", () => {
  const cases: [unknown, string][] = [
    [-0, "-0"],
    [10n, "10n"],
    ["x", '"x"'],
    [[1, [2, 3]], "[1, [2, 3]]"],
    [[1, 2, 3, 4, 5, 6, 7, 8, 9], "[1, 2, 3, 4, 5, 6, 7, 8, ...]"],
    [{ a: 1 }, "an object"],
    [new Map(), "a Map"],
    [() => 0, "a function"],
    [undefined, "undefined"],
  ];
  for (const [value, shown] of cases) {
    assert.throws(() => check.vec2("value", value), {
      message: `value must be a Vec2 of 2 finite numbers, not ${shown}`,
    });
  }
});

Deno.test("an options object holds only known keys", () => {
  assert.deepStrictEqual(check.knownOptions("call", undefined, ["a"]), {});
  assert.throws(() => check.knownOptions("call", [], ["a"]), {
    message: "call options must be an object, not []",
  });
});

Deno.test("a count, a seed, and a repeat count take whole numbers in range", () => {
  assert.strictEqual(check.wholeAtLeast("ngon sides", 3, 3), 3);
  assert.throws(() => check.wholeAtLeast("ngon sides", 2.5, 3), {
    message: "ngon sides must be a whole number of at least 3, not 2.5",
  });
  assert.throws(() => check.count("repeatPolar count", 2 ** 32), {
    message: "repeatPolar count must be at most 2^32 - 1, not 4294967296",
  });
  assert.strictEqual(check.seed("noise seed", -(2 ** 31)), -(2 ** 31));
  assert.throws(() => check.seed("noise seed", 2 ** 31), {
    message:
      "noise seed must be a whole number from -2^31 to 2^31 - 1, not 2147483648",
  });
  assert.deepStrictEqual(check.countVec3("repeat count", [1, 2, 3]), [1, 2, 3]);
  assert.throws(() => check.countVec3("repeat count", [1, 0, 3]), {
    message: "repeat count[1] must be a whole number above zero, not 0",
  });
});

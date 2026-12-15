import * as check from "./check.ts";
import { type Entry, entry } from "./entry.ts";

/** Surface properties for the cells a step fills or recolors. */
export class Material {
  readonly #entry: Entry;

  readonly #intern: boolean;

  /**
   * The material whose `materials` entry holds `fields`. With `intern`, it
   * shares an entry with an interned material of the same text.
   */
  constructor(fields: Readonly<Record<string, unknown>>, intern = true) {
    this.#entry = entry(fields);
    this.#intern = intern;
    Object.freeze(this);
  }

  /** The `materials` entry `material` writes. */
  static entry(material: Material): Entry {
    return material.#entry;
  }

  /** Whether `material` shares an entry with interned materials of its text. */
  static interns(material: Material): boolean {
    return material.#intern;
  }
}

/** A custom property holding a whole number or a vector of them. */
export class IntValue {
  readonly #entry: Entry;

  /** The property value holding `value`. */
  constructor(value: number | readonly number[]) {
    this.#entry = {
      kind: Array.isArray(value) ? `vec-${value.length}-int` : "int",
      value,
    };
    Object.freeze(this);
  }

  /** The property value `int` writes. */
  static entry(int: IntValue): Entry {
    return int.#entry;
  }
}

/** A custom property holding any JSON value. */
export class JsonValue {
  readonly #entry: Entry;

  /** The property value holding `value`. */
  constructor(value: unknown) {
    this.#entry = { kind: "json", value };
    Object.freeze(this);
  }

  /** The property value `json` writes. */
  static entry(json: JsonValue): Entry {
    return json.#entry;
  }
}

/** The properties of a material by name. */
export interface Properties {
  /** The surface color as sRGB `#RRGGBB`, or `#RRGGBBAA` with alpha. */
  baseColor: string;

  /** The color the surface emits as sRGB `#RRGGBB`. */
  emissiveColor?: string;

  /** The multiplier on `emissiveColor`. */
  emissiveStrength?: number;

  /** The index of refraction. */
  ior?: number;

  /** How metallic the surface is, from 0 to 1. */
  metallic?: number;

  /** How strongly ambient occlusion darkens the surface. */
  occlusionStrength?: number;

  /** How rough the surface is, from 0 to 1. */
  roughness?: number;

  /** How much light passes through the surface, from 0 to 1. */
  transmission?: number;

  /** A custom property. */
  [name: string]: Value | undefined;
}

/** The value of a custom property. */
export type Value =
  | boolean
  | number
  | string
  | number[]
  | IntValue
  | JsonValue;

const RGB_HEX = /^#[0-9A-Fa-f]{6}$/;

const RGBA_HEX = /^#[0-9A-Fa-f]{8}$/;

/** The channel count of each named color property. */
const COLOR_LENGTHS: ReadonlyMap<string, number> = new Map([
  ["baseColor", 4],
  ["emissiveColor", 3],
]);

/** The named properties holding numbers. */
const NUMBER_PROPERTIES = [
  "emissiveStrength",
  "ior",
  "metallic",
  "occlusionStrength",
  "roughness",
  "transmission",
];

/**
 * The material holding `properties`. `intern: false` keeps its entry apart
 * from every material of the same properties.
 */
export function material(
  properties: Properties,
  options?: { intern?: boolean },
): Material {
  if (!check.isPlainObject(properties)) {
    check.fail("material properties", "an object", properties);
  }
  const option = check.knownOptions("material", options, ["intern"]);
  check.text("material baseColor", properties.baseColor);
  const written = Object.entries(properties)
    .filter(([, value]) => value !== undefined)
    .map(([name, value]) => [name, property(`material ${name}`, name, value)]);
  return new Material(
    { kind: "material", properties: Object.fromEntries(written) },
    check.optional("material intern", option.intern, check.boolean) ?? true,
  );
}

/** The custom property value holding the whole number or numbers `value`. */
export function int(value: number | number[]): IntValue {
  return new IntValue(
    Array.isArray(value)
      ? vector("int value", value, "whole numbers", check.safeInteger)
      : check.safeInteger("int value", value),
  );
}

/** The custom property value holding the JSON value `value`. */
export function json(value: unknown): JsonValue {
  return new JsonValue(jsonCopy("json value", value, new Set()));
}

/**
 * `value` as a palette track's value of `material`'s property `name`, or with
 * `tangent` as a tangent of it. A `vec-3-float` or `vec-4-float` value can be
 * hex.
 */
export function trackValue(
  path: string,
  material: Material,
  name: string,
  value: unknown,
  tangent: boolean,
): unknown {
  const kind = writtenKind(material, name) ?? namedKind(name);
  if (kind === "float") {
    return check.finite(path, value);
  }
  if (kind === "vec-3-float" || kind === "vec-4-float") {
    const length = kind === "vec-4-float" ? 4 : 3;
    return !tangent && typeof value === "string"
      ? color(path, value, length)
      : check.numbers(
        path,
        value,
        length,
        `an array of ${length} finite numbers`,
      );
  }
  return jsonCopy(path, value, new Set());
}

/** The kind `material` writes for its property `name`, if it sets one. */
function writtenKind(material: Material, name: string): string | undefined {
  // A shade's entry holds no properties.
  const properties = Material.entry(material).properties as
    | Readonly<Record<string, { readonly kind: string }>>
    | undefined;
  return properties !== undefined && Object.hasOwn(properties, name)
    ? properties[name].kind
    : undefined;
}

/** The kind the named property `name` holds, if `name` is one. */
function namedKind(name: string): string | undefined {
  const length = COLOR_LENGTHS.get(name);
  if (length !== undefined) {
    return `vec-${length}-float`;
  }
  return NUMBER_PROPERTIES.includes(name) ? "float" : undefined;
}

/** The property value the property `name` writes for `value`. */
function property(path: string, name: string, value: unknown): unknown {
  const length = COLOR_LENGTHS.get(name);
  if (length !== undefined) {
    return { kind: `vec-${length}-float`, value: color(path, value, length) };
  }
  if (NUMBER_PROPERTIES.includes(name)) {
    return { kind: "float", value: check.finite(path, value) };
  }
  if (typeof value === "boolean") {
    return { kind: "bool", value };
  }
  if (typeof value === "string") {
    if (RGB_HEX.test(value) || RGBA_HEX.test(value)) {
      const channels = linear(value);
      return { kind: `vec-${channels.length}-float`, value: channels };
    }
    return { kind: "string", value };
  }
  if (typeof value === "number") {
    return { kind: "float", value: check.finite(path, value) };
  }
  if (Array.isArray(value)) {
    const numbers = vector(path, value, "numbers", check.finite);
    return { kind: `vec-${numbers.length}-float`, value: numbers };
  }
  if (value instanceof IntValue) {
    return IntValue.entry(value);
  }
  if (value instanceof JsonValue) {
    return JsonValue.entry(value);
  }
  return check.fail(
    path,
    "a boolean, a number, a string, an array of 2 to 4 numbers, an IntValue, or a JsonValue",
    value,
  );
}

/**
 * The `length` linear channels of the hex color `value`. A length of 4 also
 * takes `#RRGGBBAA`, and gives `#RRGGBB` an alpha of 1.
 */
function color(path: string, value: unknown, length: number): number[] {
  const text = check.text(path, value);
  if (RGB_HEX.test(text)) {
    return length === 4 ? [...linear(text), 1] : linear(text);
  }
  if (length === 4 && RGBA_HEX.test(text)) {
    return linear(text);
  }
  return check.fail(
    path,
    length === 4 ? "#RRGGBB or #RRGGBBAA" : "#RRGGBB",
    value,
  );
}

/**
 * The linear sRGB channels of the hex `text`, with a straight alpha, each to 4
 * decimals, the fewest at which every byte encodes back to itself.
 */
function linear(text: string): number[] {
  return Array.from({ length: (text.length - 1) / 2 }, (_, index) => {
    const byte = parseInt(text.slice(1 + 2 * index, 3 + 2 * index), 16);
    const channel = byte / 255;
    const value = index === 3
      ? channel
      : channel <= 0.04045
      ? channel / 12.92
      : ((channel + 0.055) / 1.055) ** 2.4;
    return Math.round(value * 10000) / 10000;
  });
}

/**
 * A copy of the array `value` of 2 to 4 items `item` checks. Errors call them
 * `noun`.
 */
function vector<T>(
  path: string,
  value: unknown,
  noun: string,
  item: check.Check<T>,
): T[] {
  const expectation = `an array of 2 to 4 ${noun}`;
  const list = check.list(path, value, expectation, item);
  return list.length >= 2 && list.length <= 4
    ? list
    : check.fail(path, expectation, value);
}

/** A copy of `value` holding only JSON, inside the objects in `ancestors`. */
function jsonCopy(
  path: string,
  value: unknown,
  ancestors: Set<object>,
): unknown {
  if (
    value === null || typeof value === "boolean" || typeof value === "string"
  ) {
    return value;
  }
  if (typeof value === "number") {
    return check.finite(path, value);
  }
  if (!Array.isArray(value) && !check.isPlainObject(value)) {
    return check.fail(path, "a JSON value", value);
  }
  if (ancestors.has(value)) {
    throw new Error(`${path} holds itself`);
  }
  ancestors.add(value);
  const copy = Array.isArray(value)
    ? Array.from(
      value,
      (item: unknown, index) => jsonCopy(`${path}[${index}]`, item, ancestors),
    )
    : Object.fromEntries(
      Object.entries(value).map((
        [key, item],
      ) => [key, jsonCopy(`${path}.${key}`, item, ancestors)]),
    );
  ancestors.delete(value);
  return copy;
}

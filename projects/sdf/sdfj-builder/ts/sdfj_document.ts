import * as check from "./check.ts";
import { Clip, Track } from "./clip.ts";
import type { Entry } from "./entry.ts";
import { Font } from "./font.ts";
import { jsonText } from "./json_text.ts";
import { libraryNames } from "./library.ts";
import { Material } from "./material.ts";
import { type FlipbookPartEntry, Part, type PartEntry } from "./part.ts";
import { Pattern } from "./pattern.ts";
import { Shades } from "./shades.ts";
import { Shape2d } from "./shape2d.ts";
import { Shape3d } from "./shape3d.ts";
import { Step } from "./step.ts";

/** The sdfj format version the builder writes. */
const SDFJ_VERSION = 1;

/** An `.sdfj` document as JSON values. */
export interface SdfjDocument {
  /** The format version. */
  version: number;

  /** The `Shape3d` entries. */
  shapes3d: Entry[];

  /** The `Shape2d` entries. */
  shapes2d: Entry[];

  /** The `Font` entries. */
  fonts: Entry[];

  /** The `Material` entries. */
  materials: Entry[];

  /** The `shades` calls. */
  shades: Entry[];

  /** The `Pattern` entries. */
  patterns: Entry[];

  /** The `Step` entries. */
  steps: Entry[];

  /** An object per part whose list holds steps, and one per flipbook frame. */
  objects: Entry[];

  /** A node per part. */
  nodes: Entry[];

  /** The nodes at the top of the hierarchy. */
  rootNodes: number[];

  /** The clips. */
  animations: Entry[];

  /** The names of the entries, by names table. */
  names: SdfjNames;
}

/** The names a document gives its entries. */
export interface SdfjNames {
  /** Names of `Shape3d` entries. */
  shapes3d: Record<string, number>;

  /** Names of `Shape2d` entries. */
  shapes2d: Record<string, number>;

  /** Names of `Material` entries. */
  materials: Record<string, number>;

  /** Names of `Pattern` entries. */
  patterns: Record<string, number>;

  /** Names of `Step` entries. */
  steps: Record<string, number>;

  /** Names of the nodes parts write. */
  parts: Record<string, number>;

  /** Names of clips. */
  clips: Record<string, number>;
}

/** A value a document can give a name. */
export type NamedValue =
  | Clip
  | Material
  | Part
  | Pattern
  | Shape2d
  | Shape3d
  | Step;

/**
 * The document of the model `name` whose default export is `list` and whose
 * named exports are `exports`. A value met again reuses its entry, and with
 * `intern` so does a value whose entry writes the same text, except a material
 * made with `intern: false`. Each entry takes the names of the exports holding
 * it and the names it holds in its library.
 */
export function sdfjDocument(
  name: string,
  list: readonly (Step | Part | Clip)[],
  exports: readonly (readonly [string, NamedValue])[] = [],
  intern = true,
): SdfjDocument {
  const writer = new SdfjWriter(intern);
  writer.root(
    name,
    list.filter((item): item is Step | Part => !(item instanceof Clip)),
  );
  for (const item of list) {
    if (item instanceof Clip) {
      writer.named(item);
    }
  }
  for (const [, value] of exports) {
    writer.named(value);
  }
  writer.document.names = writer.names(exports);
  return writer.document;
}

/** A value with an entry in one of the document's tables. */
type TableValue =
  | Font
  | Material
  | Pattern
  | Shades
  | Shape2d
  | Shape3d
  | Step;

type NamesTable = keyof SdfjNames;

/** The document so far and the index each written value took. */
class SdfjWriter {
  readonly document: SdfjDocument = {
    version: SDFJ_VERSION,
    shapes3d: [],
    shapes2d: [],
    fonts: [],
    materials: [],
    shades: [],
    patterns: [],
    steps: [],
    objects: [],
    nodes: [],
    rootNodes: [],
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
  };

  readonly #indices = new Map<TableValue | Part | Clip, number>();

  /** The index of the root part's node, which `root` stands for. */
  #rootNode: number | undefined;

  /** Each table's entry indices by entry text, when the writer interns. */
  readonly #textIndices: Map<Entry[], Map<string, number>> | undefined;

  constructor(intern: boolean) {
    this.#textIndices = intern ? new Map() : undefined;
  }

  /** Writes the node of the root part `name`. */
  root(name: string, list: readonly (Step | Part)[]): void {
    this.#rootNode = this.node({ kind: "node", name, list });
    this.document.rootNodes.push(this.#rootNode);
  }

  /** Writes the entry `value` holds. */
  named(value: NamedValue): void {
    if (value instanceof Clip) {
      this.#clip(value);
    } else if (value instanceof Part) {
      this.#part(value);
    } else {
      this.#index(value);
    }
  }

  /** The names of the written entries. */
  names(exports: readonly (readonly [string, NamedValue])[]): SdfjNames {
    const tables = new Map<NamesTable, Map<string, number>>();
    const add = (name: string, value: TableValue | Part | Clip) => {
      const table = namesTable(value);
      if (table === undefined) {
        return;
      }
      const index = this.#indices.get(value) as number;
      let names = tables.get(table);
      if (names === undefined) {
        names = new Map();
        tables.set(table, names);
      }
      const taken = names.get(name);
      if (taken !== undefined && taken !== index) {
        const values = `${value.constructor.name}s`;
        throw new Error(
          `two different ${values} take the name ${JSON.stringify(name)}`,
        );
      }
      names.set(name, index);
    };
    for (const value of this.#indices.keys()) {
      for (const name of libraryNames(value)) {
        add(name, value);
      }
    }
    for (const [name, value] of exports) {
      add(name, value);
    }
    const sorted = (table: NamesTable) =>
      Object.fromEntries(
        [...tables.get(table) ?? []].sort(([a], [b]) => a < b ? -1 : 1),
      );
    return {
      shapes3d: sorted("shapes3d"),
      shapes2d: sorted("shapes2d"),
      materials: sorted("materials"),
      patterns: sorted("patterns"),
      steps: sorted("steps"),
      parts: sorted("parts"),
      clips: sorted("clips"),
    };
  }

  /** Writes the node of `part` and its objects. */
  node(part: PartEntry): number {
    if (part.kind === "flipbook") {
      return this.#flipbook(part);
    }
    const { name, pivot, offset, rotation, joint, list } = part;
    const steps: number[] = [];
    const childNodes: number[] = [];
    const listed = new Set<Step>();
    for (const item of list) {
      if (item instanceof Step) {
        checkOnto(item, listed);
        listed.add(item);
        steps.push(this.#index(item));
      } else {
        childNodes.push(this.#part(item));
      }
    }
    const childObjects = steps.length === 0
      ? []
      : [this.document.objects.push({ name, steps }) - 1];
    return this.document.nodes.push({
      kind: "node",
      name,
      pivot: pivot ?? [0, 0, 0],
      offset: offset ?? [0, 0, 0],
      rotation: (rotation ?? []).map(([axis, degrees]) => ({ axis, degrees })),
      joint: joint ?? false,
      childObjects,
      childNodes,
    }) - 1;
  }

  /** Writes the node of the flipbook `part` and an object per frame. */
  #flipbook(part: FlipbookPartEntry): number {
    const { name, pivot, offset, rotation, restFrame, frames } = part;
    const frameObjects = frames.map((frame) => {
      const listed = new Set<Step>();
      const steps = frame.map((step) => {
        checkOnto(step, listed);
        listed.add(step);
        return this.#index(step);
      });
      return this.document.objects.push({ name, steps }) - 1;
    });
    return this.document.nodes.push({
      kind: "flipbook",
      name,
      pivot: pivot ?? [0, 0, 0],
      offset: offset ?? [0, 0, 0],
      rotation: (rotation ?? []).map(([axis, degrees]) => ({ axis, degrees })),
      restFrame: restFrame ?? 0,
      frames: frameObjects,
    }) - 1;
  }

  /** The index of the node `part` writes. */
  #part(part: Part): number {
    let index = this.#indices.get(part);
    if (index === undefined) {
      index = this.node(Part.entry(part));
      this.#indices.set(part, index);
    }
    return index;
  }

  /** The index of the `animations` entry `clip` writes. */
  #clip(clip: Clip): number {
    let index = this.#indices.get(clip);
    if (index === undefined) {
      const { name, tracks } = Clip.entry(clip);
      const entries = tracks.map((track) => Track.entry(track));
      index = this.#push(this.document.animations, {
        name,
        rigidTracks: entries.flatMap((track) =>
          track.kind === "rigid"
            ? [{
              node: track.part instanceof Part
                ? this.#part(track.part)
                : this.#writtenRootNode(),
              path: track.path,
              interpolation: track.interpolation,
              times: track.times,
              values: track.values,
            }]
            : []
        ),
        flipbookTracks: entries.flatMap((track) =>
          track.kind === "flipbook"
            ? [{
              node: this.#part(track.flipbook),
              times: track.times,
              frames: track.frames,
            }]
            : []
        ),
        paletteTracks: entries.flatMap((track) =>
          track.kind === "palette"
            ? [{
              material: this.#index(track.material),
              property: track.property,
              interpolation: track.interpolation,
              times: track.times,
              values: track.values,
            }]
            : []
        ),
      });
      this.#indices.set(clip, index);
    }
    return index;
  }

  /** The index of the root part's node, which the writer writes first. */
  #writtenRootNode(): number {
    if (this.#rootNode === undefined) {
      throw new Error("the builder writes the root part before any clip");
    }
    return this.#rootNode;
  }

  /** The index of the entry `value` writes, after the entries it references. */
  #index(value: TableValue): number {
    let index = this.#indices.get(value);
    if (index === undefined) {
      const [table, fields] = this.#tableEntry(value);
      const entry = this.#write(fields) as Entry;
      index = value instanceof Material && !Material.interns(value)
        ? table.push(entry) - 1
        : this.#push(table, entry);
      this.#indices.set(value, index);
    }
    return index;
  }

  /** The index `entry` takes in `table`, reusing an entry of the same text. */
  #push(table: Entry[], entry: Entry): number {
    if (this.#textIndices === undefined) {
      return table.push(entry) - 1;
    }
    let indices = this.#textIndices.get(table);
    if (indices === undefined) {
      indices = new Map();
      this.#textIndices.set(table, indices);
    }
    const text = jsonText(entry);
    let index = indices.get(text);
    if (index === undefined) {
      index = table.push(entry) - 1;
      indices.set(text, index);
    }
    return index;
  }

  /** `value` with an index in place of each value it holds. */
  #write(value: unknown): unknown {
    if (
      value instanceof Font || value instanceof Material ||
      value instanceof Pattern || value instanceof Shades ||
      value instanceof Shape2d || value instanceof Shape3d ||
      value instanceof Step
    ) {
      return this.#index(value);
    }
    if (Array.isArray(value)) {
      return value.map((item) => this.#write(item));
    }
    if (check.isPlainObject(value)) {
      return Object.fromEntries(
        Object.entries(value).map(([key, item]) => [key, this.#write(item)]),
      );
    }
    return value;
  }

  /** The table `value` writes into and the entry it writes. */
  #tableEntry(value: TableValue): [Entry[], Entry] {
    if (value instanceof Font) {
      return [this.document.fonts, Font.entry(value)];
    }
    if (value instanceof Material) {
      return [this.document.materials, Material.entry(value)];
    }
    if (value instanceof Pattern) {
      return [this.document.patterns, Pattern.entry(value)];
    }
    if (value instanceof Shades) {
      return [this.document.shades, Shades.entry(value)];
    }
    if (value instanceof Shape2d) {
      return [this.document.shapes2d, Shape2d.entry(value)];
    }
    if (value instanceof Shape3d) {
      return [this.document.shapes3d, Shape3d.entry(value)];
    }
    return [this.document.steps, Step.entry(value)];
  }
}

/** Throws unless each step in the `onto` of `step` is in `listed`. */
function checkOnto(step: Step, listed: ReadonlySet<Step>): void {
  const { kind, name, onto } = Step.entry(step) as {
    kind: string;
    name: string;
    onto?: { steps?: Step[] };
  };
  for (const ontoStep of onto?.steps ?? []) {
    if (!listed.has(ontoStep)) {
      throw new Error(
        `${kind} ${JSON.stringify(name)} onto must list steps earlier in ` +
          `its list, not ${JSON.stringify(Step.entry(ontoStep).name)}`,
      );
    }
  }
}

/** The names table holding the names of `value`'s entry, if any. */
function namesTable(value: TableValue | Part | Clip): NamesTable | undefined {
  if (value instanceof Clip) {
    return "clips";
  }
  if (value instanceof Material) {
    return "materials";
  }
  if (value instanceof Part) {
    return "parts";
  }
  if (value instanceof Pattern) {
    return "patterns";
  }
  if (value instanceof Shape2d) {
    return "shapes2d";
  }
  if (value instanceof Shape3d) {
    return "shapes3d";
  }
  if (value instanceof Step) {
    return "steps";
  }
  return undefined;
}

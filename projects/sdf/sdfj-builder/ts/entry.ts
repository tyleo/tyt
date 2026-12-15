/** A table entry holding values where the written document holds indices. */
export type Entry = Readonly<Record<string, unknown>>;

/** `fields` as a table entry. */
export function entry(fields: Readonly<Record<string, unknown>>): Entry {
  return fields;
}

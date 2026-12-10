import type { SdfjDocument } from "./sdfj_document.ts";

/** An `.sdfj` document as JSON. */
export interface SdfjJson {
  /** The format version. */
  version: number;

  /** The document body. */
  main: { runtimeState: Omit<SdfjDocument, "version"> };
}

/** `document` as the JSON a `.sdfj` file holds. */
export function sdfjJson(document: SdfjDocument): SdfjJson {
  const { version, ...runtimeState } = document;
  return { version, main: { runtimeState } };
}

/** The document the JSON of a `.sdfj` file holds. */
export function sdfjDocumentFromJson(json: SdfjJson): SdfjDocument {
  return { version: json.version, ...json.main.runtimeState };
}

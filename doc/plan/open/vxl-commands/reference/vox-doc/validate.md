# `vxl vox-doc validate`

*Part of the [Vxl Command-Line Reference](../../README.md).*

```
vxl vox-doc validate <input> [options]
```

Checks a voxel-json document against the spec's
[Validation](../../../../../../projects/voxel/formats/voxj/docs/voxel-json-file-format.md#validation)
checklist and exits non-zero on any failure. The checks include:

1. all indices in range.
2. well-formed position data with correct decoded byte lengths and zero pad
   bits.
3. unique voxel positions.
4. tight `bounds`.
5. one sample channel per layer with correct per-channel lengths.
6. well-formed `valuePools` whose values match their declared `kind`.
7. palettes:
   1. property names are unique;
   2. `materials` rows hold in-range value-indices;
   3. every palette has at least one material.
8. an acyclic hierarchy.
9. no zero `scale` component.
10. unit `rotation` quaternions within tolerance.
11. when present, an `editState` whose edit grid contains each runtime grid.

A document whose `version` is not 1 fails to parse, so the command errors before
it reports.

The one item a validator cannot confirm, that sample order matches the position
block's voxel order, is reported as unverifiable.

1. `--layout` `md-tables` | `json-pretty` | `json-compact` (default `md-tables`):
   how to render the report. `md-tables` is a human-readable per-check list; the
   JSON forms emit the report in the shared read-command envelope, one
   `{"label", "annotation"?, "values"?, "children"?}` record per node: `name`
   and `valid` roots, then a `checks` root with one child per check bearing
   its result (`passed`, `failed`, `unverifiable`) as a string value, a
   failed check's messages under a `failures` child.

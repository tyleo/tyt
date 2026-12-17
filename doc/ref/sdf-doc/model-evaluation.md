# Model evaluation

_Part of the [voxel modeling plan](../../plan/open/voxel-modeling/README.md)._

This page sets how vxl builds an SDF script into an `.sdfj` document and how it voxelizes that document into voxj. The [sdfj format](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md) sets what each entry computes at a point. The [TypeScript API](../../../projects/sdf/sdfj-builder/docs/typescript-api.md) lists the calls.

## Building

`vxl sdf-doc build` runs in order:

1. The flags and profile merge into the [settings](#settings)
2. vxl writes the builder's files, the [libraries](#libraries), and [fonts](#fonts) the settings list to a temporary directory
3. The runtime runs the builder on the model. It shares vxl's standard output and error
4. If the runtime exits with code 0, vxl runs the [checks](#checks) on the document that the builder wrote
5. If the checks pass, vxl copies the document to the output path

If the runtime exits with any other code, or a check fails, the build stops and writes nothing to the output path.

The [sdfj-builder README](../../../projects/sdf/sdfj-builder/README.md) sets how the builder writes the document.

## Voxelizing

`vxl sdf-doc voxelize` runs in order:

1. The flags and profile merge into the [settings](#settings)
2. vxl reads the document, opens the [font](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md#fonts) of each `file` and `installed` entry, then runs the [checks](#checks)
3. The [sampling](#sampling) settles the voxel size
4. Each part's steps fill its [grid](#grids)
5. The fill mode empties the cells that do not show
6. vxl writes the [voxj document](#the-voxj-document). `--report` also prints the [report](#the-report) and writes it beside the document as `<stem>-report.txt`

## Settings

Both commands merge their flags and profile the way [`vxl mesh-doc voxelize`](../../plan/open/vxl-commands/reference/mesh-doc/voxelize.md) does. `--profile` reads `sdfDoc.build.profiles` or `sdfDoc.voxelize.profiles`, which load as the [profiles page](../profiles/README.md#loading) lays out. vxl ships no profiles for either command.

A profile holds flags by their camel-case names, with the values the command line takes:

| Profile  | Keys                                                           |
| -------- | -------------------------------------------------------------- |
| build    | `runtime`, `intern`, `libraries`, `fonts`, `vars`, `varsFrom`  |
| voxelize | `resolution`, `frame`, `fillMode`, `flatten`, `report`, `tile` |

`libraries` lists library names, `fonts` maps names to [fonts](#fonts), `vars` maps names to JSON values, and `varsFrom` lists profile names. `resolution` holds a `kind` of `voxel-size` with a `size`, or of `reference-count` with a `reference` and a `count`. Either profile can add a one-line `description` and build on others through [`basedOn`](../profiles/README.md#bases-and-imports). An unknown key or value errors when the profiles load.

Either size flag replaces the profiles' `resolution`. The output paths and voxelize's encoding flags exist only on the command line and take the defaults `mesh-doc voxelize` gives them.

The build variables of `--profile`, each `--vars-from`, and their bases and `varsFrom` imports merge by name. Each `--var` then replaces the variable of its name.

## Libraries

`sdfDoc.build.libraries` defines libraries in the `.vxlconfig` cascade, on top of vxl's built-in layer:

```jsonc
{
  "sdfDoc": {
    "build": {
      "libraries": {
        // a path resolves against this file's directory
        "files": { "woods": { "path": "woods.sdfj" } },

        // a document inline
        "embedded": {
          "trim": {
            "description": "Brass trim",
            "document": {
              /* ... */
            },
          },
        },
      },
    },
  },
}
```

The last layer to define a name wins. One layer that defines a name in both groups errors. The built-in layer embeds `materials`, which holds a material for each name the modeling API lists.

vxl validates each library the settings list against the [sdfj format](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md#validation). The builder reads the libraries in list order, and a later library wins a name.

`lib` and `mat` copy an entry into the model the first time the model uses its name. The copy brings every entry it references, and later uses reuse the copy. A library part comes from a node. The node's object holds the part's steps, and its child nodes are the child parts. A copied entry keeps its library names and takes the name of each named export that holds it.

## Fonts

Each `text` in a model refers to its font by name. Flags or build profiles specify those names. The flag `--font <kind> <name=font>` sets a font like `--font installed sign=Futura`. The kind says where the font comes from:

1. A `file` kind specifies a font file by path
2. An `installed` kind specifies a font by family or full name

A profile can hold the same settings:

```jsonc
{
  "fonts": {
    "label": { "kind": "file", "path": "fonts/plex.otf" },
    "sign": { "kind": "installed", "font": "Futura" },
  },
}
```

The model then passes a font to `text` as `fonts.<name>`:

```ts
const letters = text(fonts.sign, "OPEN", 0.1, { align: "center" });
```

A `--font` overrides the profile's font with the same name. A relative font file path resolves against:

1. The working directory for a `--font`
2. The directory of the `.vxlconfig` holding the profile that sets the font, or holding an embedded library
3. The library file's directory for a file library

The build writes each font file's path into the document's [`fonts`](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md#fonts) entry. A relative path is rewritten to start from the document's directory, and an absolute path is left unchanged. For example, a build in `/work` that writes `models/sign.sdfj` turns `fonts/plex.otf` into `../fonts/plex.otf`.

The build never opens a font, so a model can be built on a machine that doesn't have those fonts. Voxelizing opens them later, so they have to be on the machine that voxelizes the document.

`vxl sdf-doc embed-fonts` stores the fonts in the document so it can be voxelized without them:

```sh
# Rewrites sign.sdfj.
vxl sdf-doc embed-fonts sign.sdfj

# Writes sign-embedded.sdfj and keeps sign.sdfj.
vxl sdf-doc embed-fonts sign.sdfj sign-embedded.sdfj
```

## Checks

Each command stops at its first failed check. Most errors are a plain message, but when the check fails on a step or its dependencies, the error is formatted:

```text
<part-path>/<step-name>: <message>
```

For example, `crane/cab/roof lamp: sphere radius must be above zero, not -1`.

### Build

`vxl sdf-doc build` runs its checks in this order:

1. vxl checks the [settings](#settings) and [libraries](#libraries)
2. vxl starts the runtime. If the runtime can't start, the build stops with the system's message
3. While the model runs, the builder makes the checks that are listed in [its README](../../../projects/sdf/sdfj-builder/README.md#errors). If the model throws an error, the build stops with the error message
4. After the model has run, vxl checks the document against the [sdfj format's validation](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md#validation)

Some rules need a font. The build doesn't open fonts, so when a `text` uses a `file` or an `installed` font, the build skips these rules, and `embed-fonts` or `voxelize` checks them later. These are the rules:

1. The rules for fonts
2. The length of the shape in a `bend`
3. The `center` of an `elongate`
4. The box of an `add` shape

### Embed fonts

`vxl sdf-doc embed-fonts` runs its checks in this order:

1. vxl embeds each `file` and `installed` font. If a font can't be loaded, the command stops
2. vxl checks the document with its fonts embedded against the [sdfj format's validation](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md#validation)

vxl writes the document only if every check passes.

### Voxelize

`vxl sdf-doc voxelize` runs its checks in this order:

1. The flags take the values `vxl mesh-doc voxelize` lists. `--voxel-size` is above zero, and `--resolution` takes a whole count above zero
2. `--voxel-size` and `--resolution` exclude each other, `--flatten nodes` and `--flatten objects` need `--frame world`, and `--tile` needs `--frame world`, `--flatten none`, and `--report false`
3. The document passes the [sdfj format's validation](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md#validation). A failing `shades` reports the largest spread that fits, rounded down to three decimals
4. A `--resolution` reference side is above zero
5. Each part's untiled grid, and each root part's object under `--flatten objects`, holds at most 2^27 cells. `--tile` takes 1 to 512 cells
6. Each `coat`'s `depth` reaches at least the voxel size
7. No distance reads NaN
8. The model holds at least one live cell

## Sampling

`--voxel-size` sets the voxel size `g`, which defaults to 1. `--resolution` instead divides a reference side by its count:

1. A world reference measures the box around every part's `add` shapes and `set` cubes at every place
2. An object reference measures the box around each part's own `add` shapes and `set` cubes and takes the extreme across parts, even under `--flatten`

Neither box rounds to the lattice. A part with no `add` or `set` has no box.

The lattice holds cubes `g` wide with corners on whole multiples of `g`. The cell `[i, j, k]` has its center at `c = [i + 0.5, j + 0.5, k + 0.5] * g`. vxl places each part on the lattice by a rigid map `P` and fills a cell when the shape's distance at `P^-1(c)` reads zero or less. A place's offset `o` adds the part's `offset` to the offsets of every part above it.

| Frame                                    | `P`                                                                       | Samples        |
| ---------------------------------------- | ------------------------------------------------------------------------- | -------------- |
| `--frame world`                          | moves the part by `o`                                                     | once per place |
| `--flatten nodes` or `--flatten objects` | also turns the part by each rotation up to the nearest joint or root part | once per place |
| `--frame local`                          | leaves the part where it is                                               | once per part  |

Under flattening, each rotation turns about its own part's pivot, and a `set` cube turns with its part. A joint samples unturned.

## Arithmetic

All arithmetic runs in f64. Addition, subtraction, multiplication, division, and the square root round the same on every platform. Sine, cosine, and arc tangent can differ in the last bit.

vxl therefore computes these sines and cosines once, as it reads the document:

- rotations and `repeatPolar` copies
- the directions of `ngon` and `star`
- the ends of `arc`, `sector`, and a cut `torus`
- the middle of a `bend`

An angle first reduces into `[0, 360)` degrees. Multiples of 90 degrees give exact zeros and ones. Other multiples of 30 and 45 degrees give exactly `1 / 2`, `sqrt(2) / 2`, and `sqrt(3) / 2`. A quarter turn then keeps a box's corners on the cell corners.

`twist` still takes a sine and a cosine per point, and `bend` an arc tangent. A cell within rounding of a twisted or bent surface can land either way on different platforms.

A few more rules keep results the same everywhere:

1. A length sums its squares in x, y, z order and takes the square root. It never calls a library `hypot`
2. Each sign comes from a comparison that says which side zero falls on. No formula calls a sign function
3. Rounding to the nearest whole number computes `floor(x + 0.5)`
4. A NaN stops the run as a bug, since the [checks](#checks) already reject every degenerate input

## Grids

Each part voxelizes into its own grid.

Once `g` settles, each 3D shape's [box](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md#boxes) moves by `P` and rounds out to whole cells. A shape's distance then reads at least its distance to that rounded box. This clamp changes no sign, and it leaves an exact distance exact. vxl skips a `mirror`, `repeat`, or `repeatPolar` copy whose box lies farther than the nearest copy so far.

A part's grid spans the rounded boxes of its `add` shapes and the cells of its `set` points. Cells outside the grid stay empty. `carve`, `paint`, and `coat` only visit the grid's cells, so they can take an unbounded shape.

Each cell takes what the part's [steps](../../../projects/sdf/formats/sdfj/docs/sdf-json-file-format.md#steps) set at `P^-1(c)`. A `speckle` reads `c` as its sample position.

After the part's last step, `--fill-mode surface` empties each live cell that does not show. A cell shows when a face neighbor is empty, or when the cell is opaque and a face neighbor lets light through. A material lets light through when any channel passes above zero at normal incidence. Cells outside the grid count as empty.

`--tile <n>` samples each part's grid in cubes of `n` cells on a side, starting at the grid's least corner. The surface test reads neighbors across cube faces, so the cubes keep exactly the cells an untiled run keeps.

## The voxj document

Each root part writes a root node at its pivot, in meters, scaled by `g` on every axis. Below a root node, positions count voxels.

### Nodes

Each part writes one node named after it, listed by the node of every part that holds it. A node takes its part's `rotation` and a scale of 1. Its position is `(pivot - parentPivot) / g`, where each pivot is the part's `pivot` plus `o`.

A part in several places still writes one node. Each place has to sit the same distance from its parent's pivot. Under `--frame world`, the places also have to sit a whole number of voxels apart. voxelize errors otherwise.

`--flatten nodes` and `--flatten objects` write nodes only for the root parts and joints, one per place. A joint's node nests under the node above it and takes every rotation between the two.

### Objects

Each part writes one object holding the live cells of its first place, and every place shares it. Under `--flatten nodes`, each place writes its own object. Under `--flatten objects`, each root part and joint writes one object for every part at or below it that no lower joint claims. Where two parts fill one cell, the later place wins.

Under `--tile`, a part's node holds one object per cube that keeps a cell, in cube order with x outermost.

An object takes its part's name, and its `bounds` fit its cells. A part with no live cell writes no object.

The node places its object by its `origin`. With `f = -(pivot + o) / g`, the `origin` is the object's min cell index plus `f`. When `f` is not whole on every axis, a child node named `voxels` sits at `f - floor(f)` and takes the object, whose `origin` then adds `floor(f)` instead. Each voxel lands at its model position, and turning the node turns the object about the pivot.

### Palette

Every object's one layer references one palette. The palette binds `baseColor`, `metallic`, `roughness`, `emissiveColor`, `emissiveStrength`, `occlusionStrength`, `ior`, and `transmission` in that order, then each custom property by name. Each property gets its own value pool of distinct values.

Materials with identical properties merge. The palette lists its materials in the order a raster scan first meets them, object by object, with x outermost.

### Order

Nodes and objects follow the order the places run in. A shared node and its object come at the part's first place. vxl writes the document with the run's `--format` and encoding flags and leaves out `editState` and `ext`.

## The report

The [modeling API](../../../projects/vxl/docs/modeling-api.md#report) shows the report and what each field means.

### Counting

The report counts cells by these rules:

1. The report counts cells as if `--frame world` were set. It counts them before the fill mode removes hidden cells. The voxel counts come after the fill mode. With `--fill-mode surface`, a solid box of 1000 cells only keeps its shell:

   ```
   plain.voxj  488 voxels of 0.1 m ...
     add  block  1000 cells  1000 kept ...
   ```

2. The report counts the cell changes from each step:

   ```
     add    block   1000 cells ...
     carve  notch      8 cells ...
     paint  stripe   100 cells ...
   ```

3. A part prints as `detached` when it doesn't touch its parent. An empty part never prints as `detached`, and neither does a part inside an empty part. An arm with a gap between it and the body prints:

   ```
       part  arm  8 voxels ...  detached
   ```

4. A step that doesn't change any cells prints as `0 cells`. A part with no cells left prints as `0 voxels`. A carve that misses the model, and a part whose cells were all carved away, print as:

   ```
     carve  miss       0 cells    0 kept
       part  ghost  0 voxels  pivot [0, 0, 0]
   ```

5. `shared with` reads the parts at rest. Only a flipbook's rest frame shares cells with other parts, while each frame's steps count the cells they share with them. Parts that flatten into one node merge their cells and share none, and so do parts under different turns. A lid sunk into the top of a box prints:

   ```
     add  body  32 cells  32 kept  28 exposed ...  4 shared with lid
       add  lid  4 cells  4 kept  0 exposed ...  4 shared with body
   ```

### Printing

The report prints its lines by these rules:

1. When a part is used in several places, its steps print once, under the first place. Each later place gets a `repeats` line that points back to the first place. A tree placed three times prints its steps under `tree.1`, and the other two places print as:

   ```
       part  tree  584 voxels ...  repeats tree.1/tree
   ```

2. When the model has only one root part, that part gets no line. Its steps and child parts print right under the model's line:

   ```
   block.voxj  485 voxels of 0.1 m ...
     add    block   1000 cells ...
   ```

3. `lost to`, `over`, and `shared with` only appear when they have steps to show. `lost to` and `over` show the steps in the order of the step list, and `shared with` shows them in the order the places run in:

   ```
     add    block  ...  lost to notch, stripe
     paint  stripe ...  over block
   ```

4. Pieces are numbered from the largest down. When two pieces are the same size, the one reached first by a raster scan, with x as the outermost loop, gets the lower number:

   ```
     piece 1  484 voxels ...  from block, stripe
     piece 2    1 voxel  ...  from speck
   ```

5. A step name can appear in more than one list. When it does, the piece lines and the check block show the step by its full path, so you can tell the steps apart. Two parts that each hold a `leg` print as:

   ```
     piece 1  4 voxels ...  from left/leg
     piece 2  4 voxels ...  from right/leg
   ```

   The path leaves out a single root part.

6. The report rounds meters to six decimals and drops trailing zeros. It prints `-0` as `0`. A bound prints as `[2, 0, 0] .. [2.1, 0.1, 0.1]`
7. A line with no cells leaves out its size and bounds. The `miss` line above stops after `0 kept`
8. A count of one uses the singular, as in `1 cell` and `1 voxel`
9. Lines of the same kind and depth that sit next to each other line up in columns, with the counts right-aligned. A column with nothing in it takes no space:

   ```
     add    block   1000 cells  892 kept  448 exposed  10x10x10  [0, 0, 0] .. [1, 1, 1]
     carve  notch      8 cells    8 kept               2x2x2     [0.8, 0.8, 0.8] .. [1, 1, 1]
     paint  stripe   100 cells  100 kept   36 exposed  10x1x10   [0, 0.4, 0] .. [1, 0.5, 1]
   ```

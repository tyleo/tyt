# SDF Json File Format

A JSON format for solid models built from signed distance functions: shapes, materials, patterns, the steps that fill each part with them, the parts' hierarchy, and the clips that animate parts and materials. Examples below are JSONC for readability; real files are plain JSON.

## Design Objectives

1. **Human-understandable:** the format is plain JSON, and each entry holds one shape, material, pattern, or step with its arguments by name.
2. **Exactly defined:** the format sets the value every entry takes at any point, so a model stands apart from any one sampling of it.
3. **Shared:** an entry appears once and other entries reference it by index, so a shape feeding several steps or a part standing in several spots costs one entry. Names let one document read another's entries.

Most formulas come from Inigo Quilez's MIT-licensed [articles](https://iquilezles.org/articles/). Each section links the articles it follows.

## File Extensions

An SDF Json file is a single JSON document. It is stored in one of two interchangeable forms with identical content, differing only in whether the document is packaged in a zip archive.

| Form         | Extension | Contents                                                  | MIME type                   |
| ------------ | --------- | --------------------------------------------------------- | --------------------------- |
| Uncompressed | `.sdfj`   | The JSON document as UTF-8 text, read and edited directly | `application/vnd.sdfj+json` |
| Compressed   | `.sdfjz`  | A zip archive containing the document                     | `application/vnd.sdfj+zip`  |

1. `.sdfj` is the canonical working form. It is plain UTF-8 JSON whose top-level value is the object in [Structure](#structure), openable in any JSON-aware editor. Tools that key off the `.json` suffix may also accept `.sdfj.json`.
2. `.sdfjz` is the canonical shipping form. It is a standard zip archive holding exactly one `.sdfj` member, conventionally named `main.sdfj`, compressed with the deflate method. The archive may carry additional resource members; consumers ignore members they do not recognize. Reading a `.sdfjz` means opening the archive and parsing its `.sdfj` member, which is byte-identical to a standalone `.sdfj`. Tools that key off the `.zip` suffix may also accept `.sdfjz.zip`.
3. Packaging is a transport concern and never changes the document. Recognize the form by leading bytes, not extension. An uncompressed file's first non-whitespace byte is `{`. A zip archive begins with `PK`, the bytes `0x50 0x4B`. Consumers accept either form wherever an SDF Json file is expected.

## Structure

```jsonc
{
  "version": 1,

  "main": {
    "runtimeState": {
      "shapes3d": [
        /* ... */
      ],

      "shapes2d": [
        /* ... */
      ],

      "fonts": [
        /* ... */
      ],

      "materials": [
        /* ... */
      ],

      "shades": [
        /* ... */
      ],

      "patterns": [
        /* ... */
      ],

      "steps": [
        /* ... */
      ],

      "objects": [
        /* ... */
      ],

      "nodes": [
        /* ... */
      ],

      "rootNodes": [
        /* ... */
      ],

      "animations": [
        /* ... */
      ],

      "names": {
        /* ... */
      },
    },
  },
}
```

An entry references another by its index in that entry's table.

1. `shapes3d` and `shapes2d` hold the [shapes](#shapes), and `fonts` holds the [fonts](#fonts) for `text` shapes
2. `materials` and `shades` hold the [materials](#materials)
3. `patterns` holds the [patterns](#patterns), and `steps` holds the [steps](#steps)
4. `objects` and `nodes` hold the [parts](#parts), and `rootNodes` lists the nodes at the top of the hierarchy
5. `animations` holds the [clips](#animations)
6. `names` gives entries the [names](#names) other documents read them by

A document can leave out a key with a default, and a reader takes the default in its place. The [TypeScript schema](#typescript-schema) gives each default. `{ "version": 1 }` reads as the empty document. A writer writes every key, defaults included.

## Coordinate System

The axes are glTF's: Y is up, the frame is right-handed, and +Z points toward the viewer. Lengths count meters and angles count degrees. A positive rotation turns counterclockwise seen from the positive end of its axis.

Each part has a frame. The part's shapes, its `set` points, and its `pivot` take coordinates in that frame. A root part sits in the model frame, and a child part sits in its parent's frame. With `R` the part's rotation, a point `x` in the part's frame lands at `offset + pivot + R(x - pivot)` in the frame above. The part therefore turns about its pivot and then moves by its offset. `R` applies the axis rotations in list order, each about an axis of the frame above.

A 2D shape lies in a plane with axes u and v, and its angles run from +u toward +v. Each [3D shape built from a profile](#from-2d-to-3d) sets where its plane sits.

## Parts

An object holds a part's steps, and a node places a part. Every node carries a `kind` that says what it places. A `"node"` places the part's object and its child parts:

```jsonc
{
  "objects": [
    {
      "name": "tree",

      // indices into `steps`, in the order the steps run
      "steps": [0, 1],
    },
  ],

  "nodes": [
    {
      "kind": "node",
      "name": "tree.1",

      // the point the part turns about, in the part's frame
      "pivot": [0, 0, 0],

      // moves the part, pivot included, within the frame above
      "offset": [-0.75, 0, 0],

      // turns the part about its pivot, one axis rotation at a time in list
      // order
      "rotation": [{ "axis": "y", "degrees": 30 }],

      // marks a part that moves on its own, such as a lid or a door
      "joint": true,

      // indices into `objects`: the part's steps
      "childObjects": [0],

      // indices into `nodes`: the child parts
      "childNodes": [],
    },
  ],
}
```

A `"flipbook"` shows one of its `frames` at a time and has no child parts. Each frame indexes an object. `restFrame` indexes `frames` and picks the frame shown while no animation plays:

```jsonc
{
  "kind": "flipbook",
  "name": "eyes",
  "pivot": [0, 0, 0],
  "offset": [0, 0, 0],
  "rotation": [],
  "restFrame": 0,

  // indices into `objects`: the open eyes and the lids
  "frames": [1, 2],
}
```

1. Each object fills the part's frame with materials by its [steps](#steps). One object's steps read and write only that object, and objects overlap freely. How overlapping objects combine is up to the reader
2. A node reached through several parents places its part once per path
3. A flipbook places only the frame it shows
4. `rootNodes` lists the parts that sit in the model frame
5. A reader that merges parts into fewer objects keeps each joint and each flipbook apart from its parent, so the joint can still turn and the flipbook can still switch frames

## Steps

An object's steps fill its frame in list order. A point starts empty and holds nothing or one material. A point that holds a material reads live, and each live point remembers its owner: the last `add` that filled it.

```jsonc
[
  // add: fills the points inside `shape`
  {
    "kind": "add",

    // identifies the step within its object
    "name": "seat",

    // an index into `shapes3d`
    "shape": 3,

    // "material" holds an index into `materials`, and "pattern" an index
    // into `patterns`
    "material": { "kind": "material", "material": 0 },
  },

  // carve: empties the points inside `shape`
  { "kind": "carve", "name": "hole", "shape": 4 },

  // paint: recolors the live points inside `shape`
  {
    "kind": "paint",
    "name": "trim",
    "shape": 5,
    "material": { "kind": "pattern", "pattern": 1 },

    // "steps" keeps to the points the `add` steps at these indices into
    // `steps` own, and "all" takes every point
    "onto": { "kind": "steps", "steps": [0] },
  },

  // coat: recolors the live points near the surface
  {
    "kind": "coat",
    "name": "moss",
    "material": { "kind": "material", "material": 2 },

    // the sides to look toward
    "sides": ["+y"],

    // how far to look
    "depth": 0.025,

    // the steepest surface to coat, in degrees off facing a side
    "slope": 40,

    // "shape" bounds the coat by an index into `shapes3d`, and "anywhere"
    // leaves every point open
    "within": { "kind": "shape", "shape": 6 },

    "onto": { "kind": "all" },
  },

  // set: fills a cube around each point
  {
    "kind": "set",
    "name": "eyes",
    "points": [
      [-0.05, 0.4, 0.1],
      [0.05, 0.4, 0.1],
    ],

    // the cubes' width
    "size": 0.025,

    "material": { "kind": "material", "material": 3 },
  },
]
```

A point lies inside a shape where the shape's distance reads zero or less.

1. `add` gives every point inside its shape the material, and the `add` becomes the point's owner
2. `carve` empties every point inside its shape and clears the point's owner
3. `paint` gives every live point inside its shape the material
4. `coat` gives the material to a live point `x` that is exposed on one of its listed sides. A side with direction `n` exposes `x` when all of these points lie outside the object:
   - the point `x + depth * n`
   - the 8 points `x + depth * n + depth / tan(slope) * h`, where `h` runs through the 4 axis directions across `n` and the 4 unit diagonals between them

   To test a point, the `coat` looks back for the last `add` or `carve` whose shape contains the point. The point is inside after an `add` and outside after a `carve`, and it is outside when no earlier `add` or `carve` contains it. A `within` shape then narrows the result to the points inside it
5. `set` gives the material to every point `x` with `p - size / 2 <= x < p + size / 2` on every axis, for each listed point `p`. Each point keeps its owner

An `onto` of `steps` narrows a `paint` or a `coat` to the points the listed `add` steps own. A [pattern](#patterns) picks its material per point.

## Shapes

Each shape is a signed distance function `d(p)` in meters that reads negative inside, positive outside, and zero on the surface. Every primitive gives an exact signed distance unless its line says otherwise. Only the sign decides which points a step reaches. `offset`, `shell`, and the smooth booleans read the distance's size. The formulas hold in exact arithmetic, and a reader's rounding can tip a point within rounding of a surface either way.

The [3D](https://iquilezles.org/articles/distfunctions/) and [2D](https://iquilezles.org/articles/distfunctions2d/) catalogs supply the formulas the lines below cite.

### 3D primitives

```jsonc
[
  // box: the box between two corners
  {
    "kind": "box",

    // opposite corners, in either order on each axis
    "min": [-0.25, 0, -0.25],
    "max": [0.25, 0.5, 0.25],

    // rounds the edges and corners by this radius inside the same corners
    "round": 0.02,
  },

  // boxFrame: the twelve edges of the box between two corners, as square bars
  // that stay inside the corners
  {
    "kind": "boxFrame",
    "min": [-0.25, 0, -0.25],
    "max": [0.25, 0.5, 0.25],

    // the bars' width
    "thickness": 0.025,
  },

  { "kind": "sphere", "center": [0, 0.5, 0], "radius": 0.5 },

  // ellipsoid: `radii` along x, y, and z
  { "kind": "ellipsoid", "center": [0, 0.5, 0], "radii": [0.5, 0.25, 0.5] },

  // cylinder: from `a` to `b` at any angle
  {
    "kind": "cylinder",
    "a": [0, 0, 0],
    "b": [0, 1, 0],
    "radius": 0.1,

    // rounds the rims by this radius
    "round": 0.01,
  },

  // cone: `radiusA` at `a` and `radiusB` at `b`; a radius of 0 makes a point
  {
    "kind": "cone",
    "a": [0, 0, 0],
    "b": [0, 1, 0],
    "radiusA": 0.25,
    "radiusB": 0,
  },

  // roundCone: a sphere of each end's radius at each end, joined by their
  // outer tangents
  {
    "kind": "roundCone",
    "a": [0, 0, 0],
    "b": [0, 1, 0],
    "radiusA": 0.1,
    "radiusB": 0.05,
  },

  // capsule: the points within `radius` of the segment from `a` to `b`
  { "kind": "capsule", "a": [0, 0, 0], "b": [0, 1, 0], "radius": 0.05 },

  // torus: a tube around a ring
  {
    "kind": "torus",
    "center": [0, 0, 0],

    // from the center to the middle of the tube
    "ringRadius": 0.5,

    "tubeRadius": 0.1,

    // the axis the ring circles
    "axis": "y",

    // "arc" cuts the ring to the arc from `from` to `to` degrees, with round
    // ends, and "full" keeps the whole ring. The angles run in the plane
    // `extrude` maps across `axis`
    "ring": { "kind": "arc", "from": 0, "to": 180 },
  },

  // octahedron: reaches `radius` along each axis from `center`
  { "kind": "octahedron", "center": [0, 0.5, 0], "radius": 0.5 },

  // pyramid: a square base `width` across centered on `baseCenter`, with its
  // apex `height` above along +y
  { "kind": "pyramid", "baseCenter": [0, 0, 0], "width": 1, "height": 0.75 },

  // halfSpace: every point past `at` toward `side`; this one holds every
  // point above y = 0.25
  { "kind": "halfSpace", "side": "+y", "at": 0.25 },
]
```

1. `sphere` gives `length(p - center) - radius`
2. With `h` its half extents, `box` folds the point about its center into `q = abs(p - center) - h` and gives `length(max(q, 0)) + min(max(q), 0)`. `round` shrinks `h` by the radius and subtracts the radius
3. `boxFrame` takes the least box distance among its three bar directions after folding the point into one octant. The frame reads short inside where its bars meet
4. `cylinder`, `cone`, `capsule`, and `roundCone` measure in the half-plane through their axis. The point's radial distance `k` takes the length of its offset from the axis line and never comes from a difference of squares. `v` gives the point's position along the axis
   - A `cylinder` gives the box distance of `[k, v]` with half extents `[radius, length / 2]` and `v` measured from the midpoint. `round` shrinks and subtracts the same way
   - A `cone` measures to the trapezoid between its end radii by the capped cone formula
   - A `capsule` measures to its segment and subtracts the radius
   - A `roundCone` measures to its two end circles and their outer tangents by the round cone formula
5. `torus` gives `length([k - ringRadius, v]) - tubeRadius` about its axis. A cut torus turns the plane so the arc's middle lies on +v and folds u to `abs(u)`. A point past the arc's end then measures to the ring's end point
6. `octahedron` uses the exact octahedron formula and not the bound
7. `pyramid` evaluates the unit-base pyramid at `(p - baseCenter) / width` with height `height / width` and multiplies the result by `width`. The pyramid formula measures to the slanted faces. At or below the base plane the distance runs to the base square instead, and inside it takes the nearer of the faces and the base
8. `ellipsoid` gives a bound from the [ellipsoid article](https://iquilezles.org/articles/ellipsoids/). With `q = p - center`, `k0 = length(q / radii)`, and `k1 = length(q / (radii * radii))`, it reads `k0 * (k0 - 1) / k1` where `k0 >= 1` and `(k0 - 1) * min(radii)` elsewhere. The first stays tight outside, and the second never reads deeper than the true depth or divides by zero at the center
9. `halfSpace` gives the signed distance to its plane

### 2D primitives

```jsonc
[
  { "kind": "circle", "center": [0, 0], "radius": 0.5 },

  // rect: the rectangle between two corners, in either order on each axis
  {
    "kind": "rect",
    "min": [-0.5, -0.25],
    "max": [0.5, 0.25],

    // "chamfer" cuts each corner at 45 degrees with legs `leg` long, and
    // "round" rounds each corner by `radius`
    "corners": { "kind": "chamfer", "leg": 0.05 },
  },

  // ellipse: `radii` along u and v
  { "kind": "ellipse", "center": [0, 0], "radii": [0.5, 0.25] },

  // ngon: a regular polygon whose sides each lie `radius` from `center`, with
  // one side facing -v
  { "kind": "ngon", "center": [0, 0], "sides": 6, "radius": 0.5 },

  // star: `points` tips at `outerRadius` with the first at +v, and inner
  // vertices at `innerRadius` halfway between
  {
    "kind": "star",
    "center": [0, 0],
    "points": 5,
    "outerRadius": 0.5,
    "innerRadius": 0.2,
  },

  // polygon: the outline through `points`, closed back to the first
  {
    "kind": "polygon",
    "points": [
      [0, 0],
      [1, 0],
      [0, 1],
    ],
  },

  // polyline: a stroke `width` across through `points`
  {
    "kind": "polyline",
    "points": [
      [0, 0],
      [1, 0],
    ],
    "width": 0.05,
  },

  // spline: a smooth curve through every point
  {
    "kind": "spline",
    "points": [
      [0, 0],
      [0.5, 0.25],
      [1, 0],
    ],

    // "open" strokes the curve `width` across, and "closed" closes it into
    // an outline
    "curve": { "kind": "open", "width": 0.05 },
  },

  // arc: a stroke `width` across along the circle of `radius` from
  // `fromDegrees` to `toDegrees`
  {
    "kind": "arc",
    "center": [0, 0],
    "radius": 0.5,
    "fromDegrees": 0,
    "toDegrees": 180,
    "width": 0.05,

    // "flat" or "round" ends
    "caps": "flat",
  },

  // sector: the pie slice of the disk of `radius` from `fromDegrees` to
  // `toDegrees`
  {
    "kind": "sector",
    "center": [0, 0],
    "radius": 0.5,
    "fromDegrees": 0,
    "toDegrees": 90,
  },

  // vesica: a pointed lens `width` across from `a` to `b`
  { "kind": "vesica", "a": [0, 0], "b": [0, 1], "width": 0.4 },

  // arch: the rectangle between two corners topped by a half circle as wide
  // as the rectangle, inside the same corners
  { "kind": "arch", "min": [-0.5, 0], "max": [0.5, 1.5] },

  // text: a line of text set in a font with its kerning, along +u with its
  // baseline on v = 0
  {
    "kind": "text",

    // an index into `fonts`
    "font": 0,

    "string": "OPEN",

    // the height of a capital letter
    "size": 0.1,

    // "start", "center", or "end" picks the point of the line that sits on
    // u = 0
    "align": "center",
  },
]
```

1. `circle` gives `length(p - center) - radius`
2. `rect` gives the box distance in the plane. Round corners shrink and subtract the same way, and chamfered corners use the chamfer box formula
3. `ellipse` runs the trig-free Newton iteration from the [ellipse article](https://iquilezles.org/articles/ellipsedist/) exactly 10 times from its starting guess. The iteration refines the nearest point's cosine and sine, and the distance runs to the point it lands on. With radii `a` and `b`, the sign comes from the division-free test `b * b * x * x + a * a * y * y <= a * a * b * b`. Equal radii take the circle's formula
4. `ngon` and `star` fold the point into one sector. Each builds its directions once: the side midpoints of an `ngon` and the tips of a `star`. A point turns by the rotation that takes its direction of largest dot product onto +v, and the earliest direction wins a tie. The point then folds u to `abs(u)`
   - An `ngon` measures to its one side at `v = radius` and reads inside where `v <= radius`
   - A `star` measures to the edge from its tip at `[0, outerRadius]` to the inner vertex at `innerRadius` halfway to the next tip. It reads inside on the center's side of that edge
5. `polygon` measures to its nearest edge through the least squared edge distance and one square root. Its sign follows the even-odd rule along +u. With `e = v[j] - v[i]` for the edge from `v[i]` back to the previous vertex `v[j]` and `w = p - v[i]`, the edge flips the sign when the tests `p.v >= v[i].v`, `p.v < v[j].v`, and `e.u * w.v > e.v * w.u` all hold or all fail
6. `polyline` measures to its nearest segment the same way and subtracts half the width
7. `spline` replaces its points with points along the centripetal Catmull-Rom curve through them. A closed curve then measures as a `polygon` and an open one as a `polyline`
   - Each span between neighboring points splits into 16 segments at even steps of its knot parameter. The knots lie apart by the square root of the distance between neighboring points
   - A closed spline's spans wrap around to the first point. An open one adds `2 * p[0] - p[1]` before its first point and the same reflection after its last
8. `arc` turns the plane so the arc's middle lies on +v and folds u to `abs(u)`. With `s` and `c` the sine and cosine of half its span, a point where `c * u > s * v` measures to the arc's end point, and any other point to the circle as `abs(length(p) - radius)`. Both then subtract half the width. Flat caps instead cut the band square at the ends by the ring formula
9. `sector` folds the same way and takes the larger of the circle's distance and the signed distance to the end's radius segment by the pie formula
10. `vesica` uses the oriented vesica formula with half its width
11. `arch` measures to its outline of base, sides, and half circle by the tunnel formula
12. `text` sets each character's outline from its [font](#fonts), scaled by `size` over the font's `capHeight`
    - Each character starts where the previous character's advance ends, moved by the pair's kerning. `align` shifts the line back by none, half, or all of the line's length
    - Each cubic curve of the font splits into quadratic curves that stray from it by at most a thousandth of an em
    - The text measures to its nearest segment. A line measures as a `polygon` edge does. A curve `b(t)` with `t` in `[0, 1]` measures to the nearest of its ends and the roots of the cubic `dot(b(t) - p, b'(t)) = 0`
    - The sign follows the nonzero rule on the ray from `p` toward +u. A curve splits into pieces where its v turns
    - Each line or piece that crosses the ray counts +1 when it runs up in v and -1 when it runs down. It crosses when `p.v` lies in the half-open range from its start's v to its end's v and it meets that v right of `p`
    - Inside an overlap of contours, the distance runs to the nearest segment even when that segment lies inside the fill

### From 2D to 3D

```jsonc
[
  // extrude: pushes the profile from `from` to `to` along `axis`
  {
    "kind": "extrude",

    // an index into `shapes2d`
    "profile": 0,

    // the profile's u and v map to the other two axes in x, y, z order:
    // (x, y) for "z", (x, z) for "y", and (y, z) for "x"
    "axis": "z",

    "from": 0,
    "to": 0.1,
  },

  // revolve: spins the profile around the line along `axis` through `center`.
  // The profile's u measures the distance from the line and v the position
  // along it from `center`, and only the half at u >= 0 counts
  {
    "kind": "revolve",
    "profile": 0,
    "axis": "y",
    "center": [0, 0, 0],
  },

  // lathe: revolves the outline its `[radius, height]` points trace, closed
  // back along the axis; takes `axis` and `center` as `revolve` does
  {
    "kind": "lathe",
    "points": [
      [0.05, 0],
      [0.03, 0.4],
    ],
    "axis": "y",
    "center": [0, 0, 0],
  },

  // sweep: runs the profile along a smooth curve through `points`. The
  // profile's origin rides the curve. Facing along the curve, v points as
  // near `up` as the curve allows and u points right. The ends cut flat
  {
    "kind": "sweep",
    "profile": 0,
    "points": [
      [0, 0, 0],
      [0, 0.5, 0.25],
      [0, 1, 0],
    ],

    // the profile's scale at each point
    "scales": [1, 0.75, 0.5],

    "up": [0, 0, 1],
  },
]
```

An exact profile gives an exact extrusion. A revolution stays exact when its profile keeps clear of the axis or is symmetric about it, and reads short near the axis otherwise.

1. `extrude` combines the profile's distance `d2` with the distance `h` to the slab between `from` and `to` as `min(max(d2, h), 0) + length([max(d2, 0), max(h, 0)])`
2. `revolve` evaluates the profile at `[k, v]`, with `k` the point's distance from the axis and `v` its position along the axis from `center`
3. `lathe` revolves the `polygon` of its points followed by their mirror images across the axis in reverse order. The outline closes across the axis at its first and last heights, and no edge runs along the axis
4. `sweep` samples the curve of an open `spline` through its points with each point's scale as a fourth coordinate. The knots follow the 3D distances alone. A sample's tangent `t` points from the sample before it to the sample after it, or along the end segment at either end
   - The nearest point `c` on the sampled segments sets the frame. Along that segment, `t` and the scale `s` blend linearly. The frame takes `u = normalize(cross(t, up))` and `v = cross(u, t)`
   - The profile reads `s * d2(q / s)` at `q = [dot(p - c, u), dot(p - c, v)]`, or `length(q)` where `s` reads 0
   - Where `c` lands on an end of the curve, the profile combines with `abs(dot(p - c, t))` by the `extrude` formula. Elsewhere the profile's distance stands alone and overstates the depth inside near the ends

### Booleans

The booleans take the same keys in `shapes3d` and `shapes2d`, and their indices point into the entry's own table.

```jsonc
[
  // union, intersect: the points inside any or all of `shapes`
  { "kind": "union", "shapes": [0, 1, 2] },
  { "kind": "intersect", "shapes": [0, 1] },

  // subtract: `base` less the points inside any of `cutters`
  { "kind": "subtract", "base": 0, "cutters": [1, 2] },

  // the smooth variants blend where their operands meet over `radius`
  { "kind": "smoothUnion", "radius": 0.05, "shapes": [0, 1] },
  { "kind": "smoothIntersect", "radius": 0.05, "shapes": [0, 1] },
  { "kind": "smoothSubtract", "radius": 0.05, "base": 0, "cutters": [1] },
]
```

The smooth formulas follow the quadratic [smooth minimum](https://iquilezles.org/articles/smin/) with the article's `k` equal to `r / 4`. With operand distances `a` and `b` and the radius `r`:

| Boolean           | Distance                                                          |
| ----------------- | ----------------------------------------------------------------- |
| `union`           | `min(a, b)`                                                       |
| `intersect`       | `max(a, b)`                                                       |
| `subtract`        | `max(a, -b)`                                                      |
| `smoothUnion`     | `min(a, b) - h * h * r / 4` with `h = max(r - abs(a - b), 0) / r` |
| `smoothIntersect` | `max(a, b) + h * h * r / 4` with the same `h`                     |
| `smoothSubtract`  | `smoothIntersect` of `a` and `-b`                                 |

More than two operands fold left, and a `subtract` folds its cutters onto its base in list order. The smooth folds depend on the order.

A `union` is exact outside and reads short inside. Inside, a `union` measures to the nearest operand's face even when another operand buries that face. [Interior distances](https://iquilezles.org/articles/interiordistance/) covers the effect. An `intersect` and a `subtract` are exact inside and read short outside. On exact operands the smooth variants never read long and read exact where `abs(a - b) >= r`.

### Transforms

```jsonc
[
  // translate: moves `shape`, an index into the entry's table, by `offset`
  { "kind": "translate", "shape": 0, "offset": [0.2, 0, 0.2] },

  // rotate: turns `shape` by `degrees` about the line along `axis` through
  // `pivot`
  {
    "kind": "rotate",
    "shape": 0,
    "axis": "y",
    "degrees": 90,
    "pivot": [0, 0, 0],
  },

  // orient: turns `shape` about `pivot` until the direction `from` points
  // along `to`
  {
    "kind": "orient",
    "shape": 0,
    "from": [0, 1, 0],
    "to": [1, 1, 0],
    "pivot": [0, 0, 0],
  },

  // scale: multiplies `shape`'s offset from `pivot` by `factor` on each
  // axis; a negative factor reflects its axis
  { "kind": "scale", "shape": 0, "factor": [-1, 1, 1], "pivot": [0, 0, 0] },

  // mirror: `shape` and its reflections across `center` along each axis in
  // `axes`, one of "x", "y", "z", "xy", "xz", "yz", and "xyz"; "xz" gives
  // four copies
  { "kind": "mirror", "shape": 0, "axes": "xz", "center": [0, 0, 0] },

  // repeat: `count` copies along each axis; the copy at [i, j, k] moves by
  // [i * step[0], j * step[1], k * step[2]]
  { "kind": "repeat", "shape": 0, "step": [0, 0, 0.3], "count": [1, 1, 5] },

  // repeatPolar: `count` copies turned evenly about the line along `axis`
  // through `center`; copy i turns by i * 360 / count degrees
  {
    "kind": "repeatPolar",
    "shape": 0,
    "axis": "y",
    "count": 6,
    "center": [0, 0, 0],
  },
]
```

In `shapes2d` the transforms take 2D points and no `axis`: `rotate` turns about `pivot` in the plane, `mirror` takes `axes` of "u", "v", or "uv", and `orient` does not exist.

A transform evaluates its child at the point mapped back through its inverse. Translation, rotation, and `orient` keep the distance exact. A scale `s` returns `min(|s|) * d(p / s)`. The result reads exact when every factor shares one magnitude and short otherwise.

`orient` normalizes its two directions once and builds its rotation from them with the trig-free alignment from [avoiding trigonometry](https://iquilezles.org/articles/noacos/).

`mirror`, `repeat`, and `repeatPolar` return the union of their copies: the minimum of `d` over the point mapped back into the original by each reflection, translation, or rotation. `repeatPolar` turns the point by each copy's rotation rather than folding the point by its angle.

### Modifiers

```jsonc
[
  // offset: grows `shape` by `distance`, or shrinks it by a negative one
  { "kind": "offset", "shape": 0, "distance": 0.01 },

  // shell: keeps the outer `thickness` of `shape`
  { "kind": "shell", "shape": 0, "thickness": 0.025 },

  // elongate: cuts `shape` through `center` across each axis, moves the
  // halves apart by `lengths`, and fills the gap with the cut's cross-section
  {
    "kind": "elongate",
    "shape": 0,
    "lengths": [0.5, 0, 0],
    "center": [0, 0, 0],
  },

  // twist: turns each slice across `axis` by `degreesPerMeter` times the
  // slice's offset from `center` along the axis
  {
    "kind": "twist",
    "shape": 0,
    "axis": "y",
    "degreesPerMeter": 90,
    "center": [0, 0, 0],
  },

  // bend: curls `shape`'s `along` axis into an arc of `radius` curving toward
  // `toward`. The slice through `pivot` stays put, and the arc keeps every
  // length along the axis
  {
    "kind": "bend",
    "shape": 0,
    "along": "x",
    "toward": "+y",
    "radius": 1,
    "pivot": [0, 0, 0],
  },

  // displace: roughens the surface by fractal noise up to `amplitude` deep
  // with features about `scale` across
  {
    "kind": "displace",
    "shape": 0,
    "amplitude": 0.01,
    "scale": 0.1,

    // the layers the noise sums
    "octaves": 4,

    "seed": 7,
  },
]
```

`shapes2d` takes `offset` and `shell` with the same keys.

| Modifier    | Distance                         |
| ----------- | -------------------------------- |
| `offset(r)` | `d - r`                          |
| `shell(t)`  | `max(d, -d - t)`                 |
| `displace`  | `d + amplitude * fbm(p / scale)` |

`shell(t)` keeps the points with `-t <= d <= 0`. The `fbm` of a `displace` sums its `octaves` and runs on its seed.

`elongate` evaluates its child at `p - clamp(p - center, -h, h)` with `h` half its lengths. An `elongate` along one axis stays exact, and one along more axes reads short inside.

`twist` turns the point about the axis line through `center` by `-degreesPerMeter` times its offset along the axis from `center` and then evaluates the child.

`bend` maps each point back to the unbent shape:

1. The arc's center `C` sits `radius` from `pivot` toward `toward`
2. The middle of the child's [box](#boxes) along `along` bends to the direction `m` from `C`. The angle from the direction of `pivot` to `m` is `phiM = (middle - pivot) / radius` and runs positive toward +`along`
3. With `u` the point's offset from `C` in the bend plane, the point's angle is `phiM` plus the signed angle from `m` to `u`. The signed angle takes the `atan2` of the cross and dot products of `m` and `u`
4. The point's angle times `radius` gives its unbent offset from `pivot` along `along`, and `radius - length(u)` gives its unbent offset from `pivot` toward `toward`. The third coordinate stays

Measuring from `m` keeps the arc tangent's branch cut opposite the bent shape.

`twist`, `bend`, and `displace` can read long where they squeeze space. A `shell` after any of the three may open holes. `offset` and `shell` measure true thickness only on an exact input.

### Noise

`fbm(q)` sums `octaves` layers of [gradient noise](https://iquilezles.org/articles/gradientnoise/) and maps the sum into `(-1, 1)`. Each layer runs at twice the frequency and half the amplitude of the last.

1. The gradient noise blends its eight lattice corners with the quintic `t * t * t * (t * (t * 6 - 15) + 10)` and sums the corner terms in the article's expanded order. Each corner takes the direction at its hash modulo 12 among `[1, 1, 0]`, `[-1, 1, 0]`, `[1, -1, 0]`, `[-1, -1, 0]`, `[1, 0, 1]`, `[-1, 0, 1]`, `[1, 0, -1]`, `[-1, 0, -1]`, `[0, 1, 1]`, `[0, -1, 1]`, `[0, 1, -1]`, and `[0, -1, -1]`, each divided by `sqrt(2)`
2. The hash runs on 32-bit unsigned integers with wrapping multiplication. The hash reads the seed and the lattice coordinates as 32-bit two's-complement integers. Octave `i` hashes with `seed + i`. The hash starts at `lowbias32(seed)` and folds in each coordinate in x, y, z order as `lowbias32(hash ^ coordinate)`. The [lowbias32](https://github.com/skeeto/hash-prospector) mixer XORs the value with itself shifted right by 16, multiplies by `0x7feb352d`, XORs with a shift by 15, multiplies by `0x846ca68b`, and XORs with a shift by 16
3. Each octave after the first turns the point by the rotation with rows `[0, 0.8, 0.6]`, `[-0.8, 0.36, -0.48]`, and `[-0.6, -0.48, 0.64]` before doubling it. Gradient noise reads zero at every lattice point, and the turn keeps the octaves' lattices from lining up. [More noise](https://iquilezles.org/articles/morenoise/) explains the effect
4. The raw sum `s` has the standard deviation `sigma = sigma1 * sqrt(sum of the squared amplitudes)`. `sigma1` reads 0.1816, the deviation of one layer measured over 20 million points spread evenly through the lattice. `fbm` returns the algebraic [sigmoid](https://iquilezles.org/articles/sigmoids/) `x / sqrt(1 + x * x)` of `x = 0.8 * s / sigma`. The sigmoid spreads the values about evenly across `(-1, 1)`

### Boxes

A shape's axis-aligned box holds every point where `d <= 0`. Where an axis runs at an angle, the box comes from the [3D boxes](https://iquilezles.org/articles/bboxes3d/) formulas.

1. A `sphere`, an `ellipsoid`, and an `octahedron` span their center plus and minus their radius or radii
2. A `box` and a `boxFrame` span their corners, and a `pyramid` spans its base square up to its apex
3. A `cylinder` and a `cone` take the box around their two end disks. An end of radius `r` spans its center plus and minus `r * sqrt(1 - n * n)` per axis, with `n` the unit axis
4. A `capsule` spans its ends plus and minus its radius, and a `roundCone` takes the box around its two end spheres
5. A cut or whole `torus` spans its center plus and minus `ringRadius * sqrt(1 - n * n) + tubeRadius` per axis
6. In the plane, a `circle` and an `ellipse` span their center plus and minus their radius or radii, and a `rect` and an `arch` span their corners. An `ngon`, a `star`, and a `polygon` take the box around their vertices, and a `polyline` takes the box around its points grown by half its width. A `spline` takes the box of the `polygon` or `polyline` its curve forms, and a `text` takes the box around its segments' end and control points
7. An `arc` takes the box around its end points and the points at `radius` in each axis direction its span crosses. Half its width then grows that box. A `sector`'s box also holds its center, and a `vesica` spans `a` and `b` grown by half its width
8. `union`, `mirror`, `repeat`, and `repeatPolar` take the box around their operands or copies. Each step of a `smoothUnion` fold grows the box around its two operands by `radius / 4`
9. `intersect` and `smoothIntersect` take the overlap of their bounded operands. `subtract` and `smoothSubtract` take the base's box
10. A transform takes the box around its child's eight transformed corners
11. `offset` grows the box by a positive distance and keeps it for a negative one. `shell` keeps it, `displace` grows it by `amplitude`, and `elongate` grows it by half its lengths on each side
12. `twist` takes the box around the cylinder about its axis line that holds the child's box. `bend` takes the box around the annulus sector the child's box bends into
13. `extrude` takes the profile's box between `from` and `to`. `revolve` takes the box around the circle the profile's largest u sweeps, across the profile's v span. `sweep` takes the box around a cube at each sample whose half side equals the sample's scale times the distance from the origin to the profile box's farthest corner
14. A `halfSpace` has no box, and neither does a shape built on one until an `intersect` with a bounded operand gives the result a box again

## Materials

```jsonc
{
  "materials": [
    // material: properties by name
    {
      "kind": "material",
      "properties": {
        // #8A5A2B in linear light
        "baseColor": {
          "kind": "vec-4-float",
          "value": [0.2542, 0.1022, 0.0242, 1],
        },
        "roughness": { "kind": "float", "value": 0.8 },

        // custom properties
        "locked": { "kind": "bool", "value": true },
        "lootTier": { "kind": "int", "value": 3 },
        "loot": { "kind": "json", "value": { "coins": [1, 5] } },
        "slots": { "kind": "vec-2-int", "value": [4, 2] },
      },
    },

    // shade: shade `index` of the `shades` entry `shades`; the darkest takes
    // index 0
    { "kind": "shade", "shades": 0, "index": 0 },
    { "kind": "shade", "shades": 0, "index": 1 },
    { "kind": "shade", "shades": 0, "index": 2 },
  ],

  "shades": [
    {
      // an index into `materials`
      "base": 0,

      // the base's color property the shades step
      "color": "baseColor",

      "count": 3,

      // the lightness step between neighboring shades
      "spread": 0.05,
    },
  ],
}
```

Each property value gives its kind:

| Kind          | Value                |
| ------------- | -------------------- |
| `bool`        | `true` or `false`    |
| `float`       | a number             |
| `int`         | a whole number       |
| `json`        | any JSON value       |
| `string`      | a string             |
| `vec-2-float` | 2 numbers            |
| `vec-2-int`   | 2 whole numbers      |
| `vec-3-float` | 3 numbers            |
| `vec-3-int`   | 3 whole numbers      |
| `vec-4-float` | 4 numbers            |
| `vec-4-int`   | 4 whole numbers      |

The kinds are voxj's [value pool kinds](https://github.com/tyleo/tyt/blob/main/projects/voxel/formats/voxj/docs/voxel-json-file-format.md#value-pool-kinds).

The recommended property vocabulary is glTF's metallic-roughness model, except that `metallic` defaults to 0. Each property holds the kind listed, and a material leaving one out renders at its default:

| Property            | Kind          | Range             | Default        |
| ------------------- | ------------- | ----------------- | -------------- |
| `baseColor`         | `vec-4-float` | `[0, 1]`          | `[1, 1, 1, 1]` |
| `emissiveColor`     | `vec-3-float` | `[0, 1]`          | `[0, 0, 0]`    |
| `emissiveStrength`  | `float`       | `[0, inf)`        | 1              |
| `ior`               | `float`       | `0` or `[1, inf)` | 1.5            |
| `metallic`          | `float`       | `[0, 1]`          | 0              |
| `occlusionStrength` | `float`       | `[0, 1]`          | 1              |
| `roughness`         | `float`       | `[0, 1]`          | 1              |
| `transmission`      | `float`       | `[0, 1]`          | 0              |

1. A color holds linear sRGB, and a `baseColor`'s fourth number is a straight alpha
2. Any other name holds a custom property of any kind. A material leaving out a custom property another material sets reads the kind's empty value there: 0, a zero vector, `false`, `""`, or `null`
3. `shades` steps the [Oklab](https://bottosson.github.io/posts/oklab/) lightness of the base's property that `color` names, a `vec-3-float` or a `vec-4-float` read as linear sRGB. Shade `i` of `count` steps the lightness by `(i - (count - 1) / 2 - d) * spread`. `d` starts at 0 and grows by 1 until the last shade's step is 0 or less, or linear sRGB holds the color's Oklab hue and chroma at its stepped lightness. A step of 0 keeps the color. A step down scales the color in linear light toward black by the amount that reaches the stepped lightness. A step up keeps the color's Oklab hue and chroma at the stepped lightness. Every other property and a `vec-4-float`'s fourth number carry over

## Patterns

A pattern picks one of its materials per point and never blends them.

```jsonc
[
  // bands: slabs `period` thick across `axis`, cycling through `materials`,
  // indices into `materials`
  {
    "kind": "bands",
    "materials": [0, 1],
    "axis": "y",
    "period": 0.1,

    // bends the slabs by up to this much noise
    "warp": 0.02,

    "seed": 7,
  },

  // grain: rings `period` thick around the line along `axis` through the
  // frame's origin, each a random pick, bent by `warp` as `bands` are
  {
    "kind": "grain",
    "materials": [1, 2, 3],
    "axis": "y",
    "period": 0.05,
    "warp": 0.0375,
    "seed": 1,
  },

  // gradient: equal spans from `from` to `to` along `axis`, taking the
  // materials in order, bent by `warp` as `bands` are
  {
    "kind": "gradient",
    "materials": [0, 1, 2],
    "axis": "y",
    "from": 0,
    "to": 1,
    "warp": 0,
    "seed": 0,
  },

  // noise: value ranges of fractal noise with features about `scale` across,
  // taking the materials in order; `octaves` counts the layers the noise sums
  {
    "kind": "noise",
    "materials": [0, 1],
    "scale": 0.2,
    "octaves": 4,
    "seed": 3,
  },

  // cells: irregular cells about `size` across, each a random pick
  {
    "kind": "cells",
    "materials": [0, 1, 2],
    "size": 0.15,
    "seed": 5,

    // "seam" fills a seam `width` wide between the cells with `material`,
    // and "none" leaves no seam
    "border": { "kind": "seam", "material": 3, "width": 0.02 },
  },

  // bricks: courses `height` tall along `axis` of bricks `length` long, each
  // a random pick; takes `border` as `cells` does
  {
    "kind": "bricks",
    "materials": [0, 1],
    "length": 0.215,
    "height": 0.065,
    "axis": "y",
    "seed": 4,
    "border": { "kind": "none" },
  },

  // speckle: cubes `size` across that each take a random accent from
  // `accents` at `density` odds and `base` otherwise
  {
    "kind": "speckle",
    "base": 0,
    "accents": [1, 2],
    "size": 0.025,
    "density": 0.1,
    "seed": 9,
  },

  // checker: alternates its materials over cubes `size` across
  { "kind": "checker", "materials": [0, 1], "size": 0.1 },
]
```

### Pattern frames

Evaluating a shape at a point returns its distance and a frame position. The frame position carries the point back through every transform and modifier to the frame of the primitive that decides the distance.

1. A primitive returns the point it was evaluated at
2. A transform or modifier passes on its child's frame position. `twist` and `bend` evaluate the child at the unwarped point, and a pattern therefore follows the warp
3. `union` and `smoothUnion` pass on the frame position of the operand with the smallest distance among all their operands, and the earliest operand wins a tie. `intersect`, `subtract`, and their smooth variants pass on their first operand's frame position
4. `extrude`, `revolve`, and `sweep` pass on their 3D point from before the plane mapping

A `coat` or a `set` pattern reads the point itself.

### Pattern formulas

In the formulas below, `q` is the frame position, `n` counts the materials, and `mod` takes the floored remainder. Every `fbm` and hash runs on the pattern's seed. The `fbm` of a `noise` sums its `octaves`, and every other `fbm` sums 4. `hash(x, ...)` folds its whole-number arguments into the [noise](#noise) hash in order. `unit(h)` computes `h / 2^32`.

1. `bands` computes `s = q[axis] + warp * fbm(q / (4 * period))`, and the point takes material `mod(floor(s / period), n)`
2. `grain` computes `s = r + warp * fbm(q / (4 * period))`, where `r` is the length of `q` with its `axis` component set to 0. The point takes material `mod(hash(floor(s / period)), n)`
3. `gradient` computes `t = (q[axis] + warp * fbm(q / ((to - from) / 4)) - from) / (to - from)`, and the point takes material `floor(t * n)` held within `[0, n - 1]`
4. `noise` computes `t = (fbm(q / scale) + 1) / 2`, and the point takes material `floor(t * n)` held within `[0, n - 1]`
5. `cells` works in lattice units of `size`. The lattice cube `c` holds one feature point at `c + [unit(hash(c, 0)), unit(hash(c, 1)), unit(hash(c, 2))]`
   - The search for the nearest feature point scans the 27 cubes around the point's cube in raster order with x outermost, and the first strict minimum wins. The nearest feature point's cube `c` gives the point material `mod(hash(c, 3), n)`
   - With `a` the offset from the point to the nearest feature point, a seam's material takes the point when another feature point at offset `b` among the 125 cubes around the nearest one's cube gives `size * dot((a + b) / 2, (b - a) / length(b - a))` of half the seam's `width` or less. The [Voronoi edges](https://iquilezles.org/articles/voronoilines/) article derives this distance
   - Each offset adds its cube's offset and its jitter before subtracting the point's position within the point's cube
6. `bricks` stacks courses along `axis`. The point's course reads `k = floor(q[axis] / height)`, and each other axis `i` reads `s[i] = q[i] / length - (1 + 2 * mod(k, 2)) / 4`
   - The brick `b` holds `k` on `axis` and `floor(s[i])` on each other axis. The point takes material `mod(hash(b[0], b[1], b[2]), n)`
   - On `axis`, `t = q[axis] / height` and `size = height`. On each other axis, `t = s[i]` and `size = length`
   - With `f = t - floor(t)`, a seam's material takes the point when `size * f < width` on any axis, so each brick opens with its joint
7. `speckle` reads the point's sample position `x`: where the point sits in the frame a reader samples in. The cube `c = floor(x / size)` gives the point an accent when `unit(hash(c, 0))` reads below `density`. With `m` accents, the point takes accent `mod(hash(c, 1), m)`
8. `checker` gives the point material `mod(floor(q[0] / size) + floor(q[1] / size) + floor(q[2] / size), n)`

## Fonts

`fonts` holds the fonts a `text` reads. Each font takes a `name` that errors report it by. Its `kind` picks where its glyphs come from:

```jsonc
[
  // file: a font file at a path, absolute or relative to the document's
  // directory. A font collection gives its first face
  { "kind": "file", "name": "label", "path": "../fonts/plex.otf" },

  // installed: the installed face whose family or full name matches `font`,
  // ignoring case. A family picks its regular face
  { "kind": "installed", "name": "sign", "font": "Futura" },

  // embedded: the glyphs in `data`
  {
    "kind": "embedded",
    "name": "stamp",
    "data": {
      // the font units in an em
      "unitsPerEm": 1000,

      // the height of a capital letter
      "capHeight": 700,

      // each character's glyph, keyed by the character
      "glyphs": {
        "D": {
          // how far along the line the next character starts
          "advance": 600,

          // closed outlines. Each runs from `start` through its segments,
          // each from where the one before it ends, and back to `start`
          "contours": [
            {
              "start": [80, 0],
              "segments": [
                { "kind": "line", "to": [80, 700] },
                {
                  "kind": "quadratic",
                  "control": [520, 700],
                  "to": [520, 350],
                },
                {
                  "kind": "cubic",
                  "control1": [520, 150],
                  "control2": [330, 0],
                  "to": [80, 0],
                },
              ],
            },
          ],
        },
      },

      // shifts the rest of the line from the second character of a pair on,
      // keyed by the pair's two characters
      "kerning": { "DA": -40 },
    },
  },
]
```

A reader draws each `text` in an `embedded` font from its `data` alone. Points, advances, and kerning are in font units, with u running along the line and v running up from the baseline. A pair of characters without a `kerning` entry isn't kerned.

For a `file` or an `installed` font, the reader opens the font on its own machine and reads the same data from it. When the font has no cap height, the reader uses the top of its `H` instead.

## Animations

A clip is a named animation, such as a walk or a wave. `animations` holds the clips. A clip's tracks play together on one timeline. Each track drives a different target, and the clip sorts its tracks into three lists by what they drive:

```jsonc
{
  "name": "greet",

  // tracks that move or turn parts
  "rigidTracks": [
    /* ... */
  ],

  // tracks that switch flipbook frames
  "flipbookTracks": [
    /* ... */
  ],

  // tracks that change material properties
  "paletteTracks": [
    /* ... */
  ],
}
```

A rigid track moves or turns a part by driving one field of its node. `path` is `"offset"` or `"rotation"`, and each value takes that field's form: an offset counts meters, and a rotation lists axis rotations like a part's `rotation`. The node has to belong to a root part, a flipbook, or a joint, because only those parts keep their nodes when a reader merges parts. This one turns node 0 sixty degrees about z and back:

```jsonc
{
  "node": 0,
  "path": "rotation",
  "interpolation": "LINEAR",
  "times": [0, 0.25, 0.5],
  "values": [
    [{ "axis": "z", "degrees": 0 }],
    [{ "axis": "z", "degrees": 60 }],
    [{ "axis": "z", "degrees": 0 }],
  ],
}
```

Every track moves through keys. `times` holds each key's time in seconds, starting at `0` or later and rising from key to key. The track holds one value per key. The first key's value applies to all times before the first key, and the last key's value applies to all times after the last key. `interpolation` says how the track moves between keys, as glTF defines it:

1. `"STEP"` jumps to each key's value and holds it until the next key
2. `"LINEAR"` blends straight from one key to the next
3. `"CUBICSPLINE"` blends along a cubic Hermite spline. Each key then holds three values: an in-tangent, the value, and an out-tangent

A tangent is a rate of change per second. An offset's tangents count meters per second. A rotation's tangents are angular velocities, `[x, y, z]` in degrees per second about the axes of the frame above. This key passes 60 degrees about z while turning 240 degrees per second:

```jsonc
{
  "node": 0,
  "path": "rotation",
  "interpolation": "CUBICSPLINE",
  "times": [0.25],
  "values": [
    // in-tangent
    [0, 0, 240],

    [{ "axis": "z", "degrees": 60 }],

    // out-tangent
    [0, 0, 240],
  ],
}
```

A rotation blends as the unit quaternion of its axis rotations. Each key's quaternion takes the sign nearer the key before it. `"LINEAR"` then blends by spherical linear interpolation, and `"CUBICSPLINE"` blends the quaternions' components and normalizes the result. An angular velocity `w` at a key with quaternion `q` becomes the quaternion tangent `(pi / 360) w q`, with `w` taken as a quaternion of zero real part.

A flipbook track switches the frame a flipbook shows. Its `node` indexes a `"flipbook"`, and each entry of its `frames` indexes that flipbook's `frames`, one per key. The track always steps and has no `interpolation`. This one shows frame 1 at two seconds, then frame 0 again a tenth of a second later:

```jsonc
{ "node": 1, "times": [0, 2, 2.1], "frames": [0, 1, 0] }
```

A palette track changes one property of one material. `material` indexes a `"material"` entry, and `property` holds the property's name. The material's shades follow it, so the track drives them too. Over the color a `shades` entry steps, each shade takes its own shade of the key's color. When no clip plays, the material shows its properties. This one makes material 1 glow brighter and back:

```jsonc
{
  "material": 1,
  "property": "emissiveStrength",
  "interpolation": "LINEAR",
  "times": [0, 0.5, 1],
  "values": [1, 4, 1],
}
```

A palette track's values take the form of the property's `value`, and an `int` kind writes each number without a fraction. A cubic key's tangents take their value's form and count change per second. At this key the glow is red and turning yellow:

```jsonc
{
  "material": 1,
  "property": "emissiveColor",
  "interpolation": "CUBICSPLINE",
  "times": [0.5],
  "values": [
    [0, 1.2, 0.1],
    [1, 0.05, 0.03],
    [0, 1.2, 0.1],
  ],
}
```

Any property can step. `float`, `int`, and the vector kinds can also blend. A blended `int` rounds to the nearest integer, halves away from zero.

## Names

`names` holds a map per kind of entry a document can name. Each map takes a name to an index. `shapes3d`, `shapes2d`, `materials`, `patterns`, and `steps` index their tables, `parts` indexes `nodes`, and `clips` indexes `animations`. One entry can take several names.

```jsonc
{
  "names": {
    "shapes3d": { "leg": 2 },

    // two names for one material
    "materials": { "walnut": 0, "wood": 0 },

    "parts": { "stool": 3 },
  },
}
```

## Validation

Validation is a hard contract. A reader rejects any document that breaks a rule below and never repairs or coerces bad input. The only value a reader supplies is the default of a key left out.

1. `version` reads 1
2. Types are exact, and nothing is coerced. Every number is finite, and every index holds a whole number below `2^32`
3. `null` rejects everywhere except inside a `json` value
4. A missing key rejects unless the format gives it a default. An unknown key rejects in every structure, and so does an unknown `kind`. The only open points are a material's property names, the characters keying a font's `glyphs` and `kerning`, and `json` values. Keys are unique in every object, `json` values and `names` included
5. References:
   1. Every index points into its table
   2. An entry in `shapes3d`, `shapes2d`, or `nodes` references only earlier entries of its own table
   3. A shade's `index` stays below its `shades` entry's `count`, and the `shades` entry's `base` comes before the shade in `materials`
   4. `rootNodes` lists each node at most once, and a root node sits in no `childNodes`
   5. A flipbook lists each frame at most once. Its `restFrame` indexes its `frames`, so a flipbook has at least one frame
   6. A rigid track's `node` belongs to a root part, a flipbook, or a joint. A flipbook track's `node` is a `"flipbook"`, and each entry of its `frames` indexes that flipbook's `frames`. A palette track's `material` is a `"material"` entry
   7. Every name in `names` points into its table
6. Arguments:
   1. Radii, widths, thicknesses, sizes, scales, periods, `spread`, and a `coat`'s `depth` are above zero, except that a `cone` end may take 0. A `round`, a `rect` corner's `radius` or `leg`, and a `sweep`'s `scales` are zero or more
   2. Counts and `octaves` are whole numbers above zero. An `ngon`'s `sides` is at least 3 and a `star`'s `points` at least 2. A seed is a whole number from `-2^31` to `2^31 - 1`
   3. A pattern's `materials` and a `speckle`'s `accents` hold at least one material. A `union`, an `intersect`, and their smooth variants hold at least one shape. An `onto` of `steps` holds at least one step, and a `coat`'s `sides` at least one side. A `polygon` and a closed `spline` list at least 3 points, and a `polyline`, a `lathe`, an open `spline`, and a `sweep` list at least 2. A `sweep` lists one scale per point. A `text` string holds at least one character and no line break
   4. `amplitude`, `warp`, and the lengths of an `elongate` are zero or more, `density` falls in `[0, 1]`, a `coat`'s `slope` falls in `(0, 90]`, and a range's end passes its start. A `gradient`'s ends need only differ
   5. A named property holds its kind and falls in its range. A custom property takes a non-empty name and a value with a kind, and every material that sets it gives it one kind. An `int` kind holds whole numbers within `2^53 - 1`
   6. A `shades` entry's base sets the property `color` names as a `vec-3-float` or a `vec-4-float`, each number in `[0, 1]`. A base that is a shade reads the material its shades start from. Every shade's stepped lightness stays at 0 or more
   7. The corners of a `box`, a `boxFrame`, and a `rect` differ on each axis. A `rect` corner's `radius` or `leg` stays within half the shorter side. A `box`'s `round` stays within half its shortest extent, and a `cylinder`'s within its radius and half its length
   8. The ends of a `cylinder`, a `cone`, a `capsule`, a `roundCone`, and a `vesica` differ, as do the neighboring points of a `polyline`, a `spline`, and a `sweep`. A closed `spline` takes its last point as the first point's neighbor. A `roundCone`'s radii differ by less than the distance between its ends
   9. A `star`'s inner radius stays below its outer radius, and an `arch` stands at least half its width tall. An `arc`, a `sector`, and a cut `torus` span at most 360 degrees
   10. `orient` takes two directions of nonzero length that do not point opposite ways. An `elongate`'s `center` lies inside its shape's box along each axis it stretches. A `bend`'s `along` and `toward` lie on different axes, and its shape has a box that spans at most `pi * radius` along `along`
   11. A `polygon` outline and the curve of a closed `spline` never cross themselves
   12. A `sweep`'s `up` has nonzero length. The curve never runs along `up`: `cross(t, up)` turns less than a quarter turn between neighboring samples. Along the curve, the scale stays at 0 or more
   13. A `set` lists each point once
7. Steps and parts:
   1. Every `add` shape has a box
   2. Every step has a non-empty name no other step in its object shares, and every part has a non-empty name no other child of its parent shares. The root parts count as one list
   3. Every step in an `onto` is an `add` earlier in each object holding the `paint` or the `coat`
8. Fonts:
   1. Each key of `glyphs` holds exactly one character, and each key of `kerning` holds exactly two
   2. A `file` or an `installed` font that a `text` uses gives a cap height or holds an `H`
   3. A font a `text` reads holds a `unitsPerEm` and a `capHeight` above zero and a glyph for every character of the string
   4. The text draws at least one contour
9. Animations:
   1. No two tracks of one clip drive the same target: a node and `path`, a flipbook, or a material and `property`
   2. `times` holds at least one number. The first is `>= 0`, and each later one is greater than the one before it
   3. `values` holds `times.length` entries, or `3 * times.length` under `"CUBICSPLINE"`. A flipbook track's `frames` holds `times.length` entries
   4. A rotation key's value lists axis rotations, and a cubic rotation key's tangents are angular velocities
   5. A palette track's `property` is a named property or a custom property a material sets. Each value takes the property's form, and each key's value falls in a named property's range. A track over a `bool`, a `json`, or a `string` property uses `"STEP"`
   6. Between each pair of keys, a blended curve stays in a named property's range. A `"LINEAR"` curve reaches its extremes at its keys. A `"CUBICSPLINE"` curve reaches them at its keys or where its slope is zero
   7. A track over the color a `shades` entry steps uses `"STEP"` or `"LINEAR"` and keeps each number from 0 to 1. Each shade of each key's color keeps a stepped lightness of 0 or more

## Examples

### Chair

Four turned legs and a seat, each in grained oak:

```jsonc
{
  "version": 1,
  "main": {
    "runtimeState": {
      "shapes3d": [
        // 0: one leg's profile, turned about the y axis
        {
          "kind": "lathe",
          "points": [
            [0.0375, 0],
            [0.03, 0.15],
            [0.045, 0.225],
            [0.03, 0.425],
          ],
          "axis": "y",
          "center": [0, 0, 0],
        },

        // 1: the leg moved to one corner
        { "kind": "translate", "shape": 0, "offset": [0.2, 0, 0.2] },

        // 2: the four legs
        { "kind": "mirror", "shape": 1, "axes": "xz", "center": [0, 0, 0] },

        // 3: the seat
        {
          "kind": "box",
          "min": [-0.25, 0.425, -0.25],
          "max": [0.25, 0.475, 0.25],
          "round": 0,
        },
      ],
      "shapes2d": [],
      "fonts": [],
      "materials": [
        // 0: oak, and 1 to 3: its shades
        {
          "kind": "material",
          "properties": {
            "baseColor": {
              "kind": "vec-4-float",
              "value": [0.2542, 0.1022, 0.0242, 1],
            },
            "roughness": { "kind": "float", "value": 0.8 },
          },
        },
        { "kind": "shade", "shades": 0, "index": 0 },
        { "kind": "shade", "shades": 0, "index": 1 },
        { "kind": "shade", "shades": 0, "index": 2 },
      ],
      "shades": [
        { "base": 0, "color": "baseColor", "count": 3, "spread": 0.05 },
      ],
      "patterns": [
        // grain running up the legs and across the seat
        {
          "kind": "grain",
          "materials": [1, 2, 3],
          "axis": "y",
          "period": 0.05,
          "warp": 0.0375,
          "seed": 1,
        },
        {
          "kind": "grain",
          "materials": [1, 2, 3],
          "axis": "x",
          "period": 0.05,
          "warp": 0.0375,
          "seed": 2,
        },
      ],
      "steps": [
        {
          "kind": "add",
          "name": "legs",
          "shape": 2,
          "material": { "kind": "pattern", "pattern": 0 },
        },
        {
          "kind": "add",
          "name": "seat",
          "shape": 3,
          "material": { "kind": "pattern", "pattern": 1 },
        },
      ],
      "objects": [{ "name": "chair", "steps": [0, 1] }],
      "nodes": [
        {
          "kind": "node",
          "name": "chair",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [0],
          "childNodes": [],
        },
      ],
      "rootNodes": [0],
      "animations": [],
      "names": {
        "shapes3d": {},
        "shapes2d": {},
        "materials": { "oak": 0 },
        "patterns": {},
        "steps": {},
        "parts": {},
        "clips": {},
      },
    },
  },
}
```

### Forest

One tree stands in three places, and one rabbit sits under two of the trees:

```jsonc
{
  "version": 1,
  "main": {
    "runtimeState": {
      "shapes3d": [
        // 0: the trunk, 1: the crown, and 2: the rabbit's body
        {
          "kind": "cylinder",
          "a": [0, 0, 0],
          "b": [0, 0.5, 0],
          "radius": 0.05,
          "round": 0,
        },
        { "kind": "sphere", "center": [0, 0.65, 0], "radius": 0.25 },
        {
          "kind": "ellipsoid",
          "center": [0, 0.05, 0],
          "radii": [0.05, 0.05, 0.075],
        },
      ],
      "shapes2d": [],
      "fonts": [],
      "materials": [
        // 0: bark, 1: leaf, and 2: fur
        {
          "kind": "material",
          "properties": {
            "baseColor": {
              "kind": "vec-4-float",
              "value": [0.0685, 0.0296, 0.0144, 1],
            },
          },
        },
        {
          "kind": "material",
          "properties": {
            "baseColor": {
              "kind": "vec-4-float",
              "value": [0.0423, 0.1946, 0.0232, 1],
            },
          },
        },
        {
          "kind": "material",
          "properties": {
            "baseColor": {
              "kind": "vec-4-float",
              "value": [0.5776, 0.4793, 0.3515, 1],
            },
          },
        },
      ],
      "shades": [],
      "patterns": [],
      "steps": [
        {
          "kind": "add",
          "name": "trunk",
          "shape": 0,
          "material": { "kind": "material", "material": 0 },
        },
        {
          "kind": "add",
          "name": "crown",
          "shape": 1,
          "material": { "kind": "material", "material": 1 },
        },
        {
          "kind": "add",
          "name": "body",
          "shape": 2,
          "material": { "kind": "material", "material": 2 },
        },
      ],
      "objects": [
        { "name": "tree", "steps": [0, 1] },
        { "name": "rabbit", "steps": [2] },
      ],
      "nodes": [
        // 0 and 1: the parts every place shares
        {
          "kind": "node",
          "name": "tree",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [0],
          "childNodes": [],
        },
        {
          "kind": "node",
          "name": "rabbit",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [1],
          "childNodes": [],
        },

        // 2 and 3: offsets add up, so the rabbit under `tree.1` lands at
        // [-0.6, 0, 0.15]
        {
          "kind": "node",
          "name": "rabbit.1",
          "pivot": [0, 0, 0],
          "offset": [0.15, 0, 0.15],
          "rotation": [],
          "joint": false,
          "childObjects": [],
          "childNodes": [1],
        },
        {
          "kind": "node",
          "name": "tree.1",
          "pivot": [0, 0, 0],
          "offset": [-0.75, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [],
          "childNodes": [0, 2],
        },

        {
          "kind": "node",
          "name": "tree.2",
          "pivot": [0, 0, 0],
          "offset": [0, 0, -0.5],
          "rotation": [],
          "joint": false,
          "childObjects": [],
          "childNodes": [0],
        },

        {
          "kind": "node",
          "name": "rabbit.2",
          "pivot": [0, 0, 0],
          "offset": [-0.15, 0, 0.15],
          "rotation": [],
          "joint": false,
          "childObjects": [],
          "childNodes": [1],
        },
        {
          "kind": "node",
          "name": "tree.3",
          "pivot": [0, 0, 0],
          "offset": [0.75, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [],
          "childNodes": [0, 5],
        },

        // 7: the root, holding the three trees
        {
          "kind": "node",
          "name": "forest",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [],
          "childNodes": [3, 4, 6],
        },
      ],
      "rootNodes": [7],
      "animations": [],
      "names": {
        "shapes3d": {},
        "shapes2d": {},
        "materials": { "bark": 0, "leaf": 1 },
        "patterns": {},
        "steps": {},
        "parts": {},
        "clips": {},
      },
    },
  },
}
```

### TypeScript Schema

```ts
interface SdfJsonFile {
  version: 1;

  // defaults to empty
  main?: Main;
}

interface Main {
  // defaults to empty
  runtimeState?: RuntimeState;
}

// The model's tables. An entry references another by its index in that
// entry's table. Each key defaults to empty.
interface RuntimeState {
  shapes3d?: Shape3d[];

  shapes2d?: Shape2d[];

  fonts?: Font[];

  materials?: Material[];

  shades?: Shades[];

  patterns?: Pattern[];

  steps?: Step[];

  objects?: SdfObject[];

  nodes?: HierarchyNode[];

  // indices into `nodes`: the nodes at the top of the hierarchy
  rootNodes?: Index[];

  animations?: Clip[];

  names?: Names;
}

// A part's steps.
interface SdfObject {
  name: string;

  // indices into `steps`, in list order
  steps: Index[];
}

// A part's place in the hierarchy.
type HierarchyNode =
  | {
      kind: "node";

      name: string;

      // defaults to `[0, 0, 0]`
      pivot?: Vec3;

      // defaults to `[0, 0, 0]`
      offset?: Vec3;

      // defaults to `[]`
      rotation?: { axis: Axis; degrees: number }[];

      // defaults to `false`
      joint?: boolean;

      // indices into `objects`; defaults to `[]`
      childObjects?: Index[];

      // indices into `nodes`, each before this node; defaults to `[]`
      childNodes?: Index[];
    }
  | {
      kind: "flipbook";

      name: string;

      // defaults to `[0, 0, 0]`
      pivot?: Vec3;

      // defaults to `[0, 0, 0]`
      offset?: Vec3;

      // defaults to `[]`
      rotation?: { axis: Axis; degrees: number }[];

      // index into `frames`; defaults to `0`
      restFrame?: Index;

      // indices into `objects`
      frames: Index[];
    };

// `shape` indexes `shapes3d`, `material` indexes `materials`, `pattern`
// indexes `patterns`, and `steps` indexes `steps`.
type Step =
  | { kind: "add"; name: string; shape: Index; material: StepMaterial }
  | { kind: "carve"; name: string; shape: Index }
  | {
    kind: "paint";
    name: string;
    shape: Index;
    material: StepMaterial;
    // defaults to `{ kind: "all" }`
    onto?: Onto;
  }
  | {
    kind: "coat";
    name: string;
    material: StepMaterial;
    // defaults to all six sides
    sides?: Side[];
    depth: number;
    // defaults to `90`
    slope?: number;
    // defaults to `{ kind: "anywhere" }`
    within?: { kind: "anywhere" } | { kind: "shape"; shape: Index };
    // defaults to `{ kind: "all" }`
    onto?: Onto;
  }
  | {
    kind: "set";
    name: string;
    points: Vec3[];
    size: number;
    material: StepMaterial;
  };

type StepMaterial =
  | { kind: "material"; material: Index }
  | { kind: "pattern"; pattern: Index };

type Onto = { kind: "all" } | { kind: "steps"; steps: Index[] };

// `shape`, `shapes`, `base`, and `cutters` index `shapes3d`, and `profile`
// indexes `shapes2d`.
type Shape3d =
  // primitives
  | { kind: "sphere"; center: Vec3; radius: number }
  // `round` defaults to `0`
  | { kind: "box"; min: Vec3; max: Vec3; round?: number }
  | { kind: "boxFrame"; min: Vec3; max: Vec3; thickness: number }
  | { kind: "capsule"; a: Vec3; b: Vec3; radius: number }
  // `round` defaults to `0`
  | { kind: "cylinder"; a: Vec3; b: Vec3; radius: number; round?: number }
  | { kind: "cone"; a: Vec3; b: Vec3; radiusA: number; radiusB: number }
  | { kind: "roundCone"; a: Vec3; b: Vec3; radiusA: number; radiusB: number }
  | { kind: "ellipsoid"; center: Vec3; radii: Vec3 }
  | {
    kind: "torus";
    center: Vec3;
    ringRadius: number;
    tubeRadius: number;
    // defaults to `"y"`
    axis?: Axis;
    // defaults to `{ kind: "full" }`
    ring?: { kind: "full" } | { kind: "arc"; from: number; to: number };
  }
  | { kind: "octahedron"; center: Vec3; radius: number }
  | { kind: "pyramid"; baseCenter: Vec3; width: number; height: number }
  | { kind: "halfSpace"; side: Side; at: number }
  // from 2D to 3D; `axis` defaults to `"z"` for an `extrude` and `"y"` for
  // the others, and `center` defaults to `[0, 0, 0]`
  | { kind: "extrude"; profile: Index; axis?: Axis; from: number; to: number }
  | { kind: "revolve"; profile: Index; axis?: Axis; center?: Vec3 }
  | { kind: "lathe"; points: Vec2[]; axis?: Axis; center?: Vec3 }
  | {
    kind: "sweep";
    profile: Index;
    points: Vec3[];
    scales: number[];
    // defaults to `[0, 1, 0]`
    up?: Vec3;
  }
  // booleans
  | { kind: "union"; shapes: Index[] }
  | { kind: "intersect"; shapes: Index[] }
  | { kind: "subtract"; base: Index; cutters: Index[] }
  | { kind: "smoothUnion"; radius: number; shapes: Index[] }
  | { kind: "smoothIntersect"; radius: number; shapes: Index[] }
  | { kind: "smoothSubtract"; radius: number; base: Index; cutters: Index[] }
  // transforms; `pivot` and `center` default to `[0, 0, 0]`
  | { kind: "translate"; shape: Index; offset: Vec3 }
  | { kind: "rotate"; shape: Index; axis: Axis; degrees: number; pivot?: Vec3 }
  | { kind: "orient"; shape: Index; from: Vec3; to: Vec3; pivot?: Vec3 }
  | { kind: "scale"; shape: Index; factor: Vec3; pivot?: Vec3 }
  | { kind: "mirror"; shape: Index; axes: Axes3d; center?: Vec3 }
  | { kind: "repeat"; shape: Index; step: Vec3; count: [Count, Count, Count] }
  | {
    kind: "repeatPolar";
    shape: Index;
    axis: Axis;
    count: Count;
    center?: Vec3;
  }
  // modifiers; `center` and `pivot` default to `[0, 0, 0]`
  | { kind: "offset"; shape: Index; distance: number }
  | { kind: "shell"; shape: Index; thickness: number }
  | { kind: "elongate"; shape: Index; lengths: Vec3; center?: Vec3 }
  | {
    kind: "twist";
    shape: Index;
    axis: Axis;
    degreesPerMeter: number;
    center?: Vec3;
  }
  | {
    kind: "bend";
    shape: Index;
    along: Axis;
    toward: Side;
    radius: number;
    pivot?: Vec3;
  }
  | {
    kind: "displace";
    shape: Index;
    amplitude: number;
    scale: number;
    // defaults to `4`
    octaves?: Count;
    seed: Seed;
  };

// `shape`, `shapes`, `base`, and `cutters` index `shapes2d`, and `font`
// indexes `fonts`.
type Shape2d =
  // primitives
  | { kind: "circle"; center: Vec2; radius: number }
  | {
    kind: "rect";
    min: Vec2;
    max: Vec2;
    // defaults to `{ kind: "round"; radius: 0 }`
    corners?:
      | { kind: "round"; radius: number }
      | { kind: "chamfer"; leg: number };
  }
  | { kind: "ellipse"; center: Vec2; radii: Vec2 }
  | { kind: "ngon"; center: Vec2; sides: Count; radius: number }
  | {
    kind: "star";
    center: Vec2;
    points: Count;
    outerRadius: number;
    innerRadius: number;
  }
  | { kind: "polygon"; points: Vec2[] }
  | { kind: "polyline"; points: Vec2[]; width: number }
  | {
    kind: "spline";
    points: Vec2[];
    // defaults to `{ kind: "closed" }`
    curve?: { kind: "closed" } | { kind: "open"; width: number };
  }
  | {
    kind: "arc";
    center: Vec2;
    radius: number;
    fromDegrees: number;
    toDegrees: number;
    width: number;
    // defaults to `"round"`
    caps?: "flat" | "round";
  }
  | {
    kind: "sector";
    center: Vec2;
    radius: number;
    fromDegrees: number;
    toDegrees: number;
  }
  | { kind: "vesica"; a: Vec2; b: Vec2; width: number }
  | { kind: "arch"; min: Vec2; max: Vec2 }
  | {
    kind: "text";
    font: Index;
    string: string;
    size: number;
    // defaults to `"start"`
    align?: "start" | "center" | "end";
  }
  // booleans
  | { kind: "union"; shapes: Index[] }
  | { kind: "intersect"; shapes: Index[] }
  | { kind: "subtract"; base: Index; cutters: Index[] }
  | { kind: "smoothUnion"; radius: number; shapes: Index[] }
  | { kind: "smoothIntersect"; radius: number; shapes: Index[] }
  | { kind: "smoothSubtract"; radius: number; base: Index; cutters: Index[] }
  // transforms; `pivot` and `center` default to `[0, 0]`
  | { kind: "translate"; shape: Index; offset: Vec2 }
  | { kind: "rotate"; shape: Index; degrees: number; pivot?: Vec2 }
  | { kind: "scale"; shape: Index; factor: Vec2; pivot?: Vec2 }
  | { kind: "mirror"; shape: Index; axes: "u" | "v" | "uv"; center?: Vec2 }
  | { kind: "repeat"; shape: Index; step: Vec2; count: [Count, Count] }
  | { kind: "repeatPolar"; shape: Index; count: Count; center?: Vec2 }
  // modifiers
  | { kind: "offset"; shape: Index; distance: number }
  | { kind: "shell"; shape: Index; thickness: number };

type Material =
  // `properties` defaults to `{}`
  | { kind: "material"; properties?: { [name: string]: PropertyValue } }
  // the shade at `index` of the `shades` entry at index `shades`, counting
  // from the darkest
  | { kind: "shade"; shades: Index; index: Index };

// The `int` kinds hold whole numbers within 2^53 - 1.
type PropertyValue =
  | { kind: "bool"; value: boolean }
  | { kind: "float"; value: number }
  | { kind: "int"; value: number }
  | { kind: "json"; value: JsonValue }
  | { kind: "string"; value: string }
  | { kind: "vec-2-float"; value: Vec2 }
  | { kind: "vec-2-int"; value: Vec2 }
  | { kind: "vec-3-float"; value: Vec3 }
  | { kind: "vec-3-int"; value: Vec3 }
  | { kind: "vec-4-float"; value: Vec4 }
  | { kind: "vec-4-int"; value: Vec4 };

// One `shades` call.
interface Shades {
  // an index into `materials`
  base: Index;

  // the base's color property the shades step; defaults to `"baseColor"`
  color?: string;

  count: Count;

  // defaults to `0.05`
  spread?: number;
}

// `materials`, `accents`, `base`, and a seam's `material` index `materials`.
type Pattern =
  | {
    kind: "bands";
    materials: Index[];
    axis: Axis;
    period: number;
    // defaults to `0`
    warp?: number;
    // defaults to `0`
    seed?: Seed;
  }
  | {
    kind: "grain";
    materials: Index[];
    axis: Axis;
    period: number;
    warp: number;
    seed: Seed;
  }
  | {
    kind: "gradient";
    materials: Index[];
    axis: Axis;
    from: number;
    to: number;
    // defaults to `0`
    warp?: number;
    // defaults to `0`
    seed?: Seed;
  }
  | {
    kind: "noise";
    materials: Index[];
    scale: number;
    // defaults to `4`
    octaves?: Count;
    seed: Seed;
  }
  | {
    kind: "cells";
    materials: Index[];
    size: number;
    seed: Seed;
    // defaults to `{ kind: "none" }`
    border?: Border;
  }
  | {
    kind: "bricks";
    materials: Index[];
    length: number;
    height: number;
    // defaults to `"y"`
    axis?: Axis;
    seed: Seed;
    // defaults to `{ kind: "none" }`
    border?: Border;
  }
  | { kind: "checker"; materials: Index[]; size: number }
  | {
    kind: "speckle";
    base: Index;
    accents: Index[];
    size: number;
    density: number;
    seed: Seed;
  };

type Border =
  | { kind: "none" }
  | { kind: "seam"; material: Index; width: number };

type Font =
  | { kind: "file"; name: string; path: string }
  | { kind: "installed"; name: string; font: string }
  | { kind: "embedded"; name: string; data: FontData };

// Lengths in font units.
interface FontData {
  unitsPerEm: number;

  capHeight: number;

  // keyed by one character; defaults to `{}`
  glyphs?: { [character: string]: Glyph };

  // keyed by a pair of two characters; defaults to `{}`
  kerning?: { [pair: string]: number };
}

interface Glyph {
  advance: number;

  // defaults to `[]`
  contours?: { start: Vec2; segments: GlyphSegment[] }[];
}

type GlyphSegment =
  | { kind: "line"; to: Vec2 }
  | { kind: "quadratic"; control: Vec2; to: Vec2 }
  | { kind: "cubic"; control1: Vec2; control2: Vec2; to: Vec2 };

// A named animation.
interface Clip {
  name: string;

  // defaults to `[]`
  rigidTracks?: RigidTrack[];

  // defaults to `[]`
  flipbookTracks?: FlipbookTrack[];

  // defaults to `[]`
  paletteTracks?: PaletteTrack[];
}

// `node` indexes `nodes`. Under "CUBICSPLINE", each key holds an in-tangent,
// its value, and an out-tangent.
type RigidTrack =
  | {
      node: Index;

      path: "offset";

      // defaults to `"LINEAR"`
      interpolation?: Interpolation;

      times: number[];

      // meters, or meters per second for a tangent
      values: Vec3[];
    }
  | {
      node: Index;

      path: "rotation";

      // defaults to `"LINEAR"`
      interpolation?: Interpolation;

      times: number[];

      // a key's axis rotations, or a tangent's angular velocity in degrees per
      // second
      values: ({ axis: Axis; degrees: number }[] | Vec3)[];
    };

interface FlipbookTrack {
  // an index into `nodes`
  node: Index;

  times: number[];

  // indices into the flipbook's `frames`
  frames: Index[];
}

interface PaletteTrack {
  // an index into `materials`
  material: Index;

  property: string;

  // defaults to `"LINEAR"`
  interpolation?: Interpolation;

  times: number[];

  // each in the property's form, a tangent counting change per second
  values: JsonValue[];
}

type Interpolation = "STEP" | "LINEAR" | "CUBICSPLINE";

// Each map takes a name to an index into the table it names. `parts` indexes
// `nodes`, and `clips` indexes `animations`. Each map defaults to `{}`.
interface Names {
  shapes3d?: { [name: string]: Index };

  shapes2d?: { [name: string]: Index };

  materials?: { [name: string]: Index };

  patterns?: { [name: string]: Index };

  steps?: { [name: string]: Index };

  parts?: { [name: string]: Index };

  clips?: { [name: string]: Index };
}

// a whole number from 0 to 2^32 - 1
type Index = number;

// a whole number from 1 to 2^32 - 1
type Count = number;

// a whole number from -2^31 to 2^31 - 1
type Seed = number;

type Axis = "x" | "y" | "z";

type Axes3d = "x" | "y" | "z" | "xy" | "xz" | "yz" | "xyz";

type Side = "+x" | "-x" | "+y" | "-y" | "+z" | "-z";

type Vec2 = [number, number];

type Vec3 = [number, number, number];

type Vec4 = [number, number, number, number];

type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };
```

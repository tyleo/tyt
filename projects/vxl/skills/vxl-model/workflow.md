# Voxel modeling

A voxel model starts as a TypeScript SDF script. Each pass builds the SDF
script, voxelizes it with a report, and renders a review sheet. The TypeScript
API below lists every call an SDF script can make.

## A pass

```sh
vxl sdf-doc build table.ts --library materials && vxl sdf-doc voxelize table.sdfj --voxel-size 0.025 --report && vxl object render table.voxj --profile review --to png
```

The pass writes `table.sdfj`, `table.voxj`, `table-report.txt`, and the review
sheet `table.png` beside the SDF script. The sheet holds the `hero`, `front`,
and `right` views in its top row and the `back` and `top` views below them. A
voxelize without the build reads a stale `.sdfj` document. Every change goes in
the SDF script because the next pass overwrites the `.voxj`.

## Building a model

The smallest feature sets the voxel size. Every feature the prompt names spans
at least 2 voxels. A birdcage's 6 mm bars take voxels of about 3 mm, and the 60
cm cage then stands about 200 voxels tall. Models several hundred voxels across
voxelize in minutes. A large scene under a voxel budget keeps its real size with
`--fill-mode surface` or a coarser voxel.

The `hero` view looks from the front-right-top. The detail the prompt is about
faces +z or +x with nothing between it and that corner. A room or a hull opens
the walls facing that corner or adds a view from [other views](#other-views).

A first pass of boxes settles the proportions cheaply. Shapes, openings, small
details, and patterns then replace the boxes.

## Choosing operations

The API already does much of what a model would build by hand:

1. Gems on a pile, snow on a roof, and gilt on top faces take `coat` with
   `sides`. The coat finds the surface without a guessed height
2. Arms, spokes, candles, and the stones of a round wall take `repeatPolar`.
   Limbs and horns take `bend`, and scrolls take a `spline` stroke
3. Stairs, rails, and springs follow `helix` points. A ring or a tube takes
   `revolve` of a `rect` because `lathe` closes on its axis
4. A flame's core inside its outer flame takes one shape with a `gradient`
   because nested shapes bury each other. The gradient runs in the shape's
   frame from before any `translate`
5. A `coat` or a `paint` recolors every live cell in its reach, a neighbor's
   included. `onto` keeps it on the cells of the listed `add` steps

## Checks

The report reads more reliably than the PNGs:

1. The bounds on the model's line match the prompt's real size in meters
2. A step at `0 cells` missed every cell center, and a step at `0 kept` lost
   every cell to the steps after `lost to`
3. A detail at `0 exposed` sits buried inside another form, or inside another
   part that `shared with` lists. Eyes in a flipbook over a visor need the
   visor's part to `carve` sockets for them before the flipbook. A see-through
   detail inside glass or water reads `0 exposed` and still shows
4. A step reading more pieces than the forms it draws broke on the grid or under
   a later cut. A `paint` or a `coat` spilled when it reads `over` a step it
   should miss
5. A second piece means a shape floats, and a part or a flipbook `frame` reading
   `detached` has a gap at its joint. Forms meant to stay apart, such as chain
   links, need a cell of clearance or they fuse into one piece

`front`, `right`, `back`, and `top` draw without perspective and show heights,
widths, symmetry, and alignment true to scale. `hero` shows whether the model
reads as the prompt. Color goes wrong in a few known ways:

1. A large face of one flat color reads unfinished. `shades`, `noise`, or a
   pattern breaks the face up, and `bands` or `gradient` give a terrain's cut
   sides strata. A `noise` scale of one or two voxels reads as grain, and a
   scale of four or more draws camouflage patches
2. Neighboring materials need colors far apart in lightness or hue. Two dark
   tones or two metals side by side merge
3. A thin pane of glass or sheet of water reads faintly. A darker rim outlines
   clear glass, and tinted glass tints what sits behind it
4. A tank-deep body of water reads dark and hides what sits in it, and clear
   glass over a dark backdrop hazes it pale. A low `baseColor` alpha such as
   `#B8E6F030` keeps either faint
5. A glow that reads pale where the prompt wants color takes a darker
   `baseColor`. A lower `emissiveStrength` also drops the glow's halo

The model is done when every view shows the prompt with no flaw a review can
name, every clip's [filmstrip](#animating) shows the motion the prompt asks for,
and every line under the report's `check` line is intended. The final message
lists each line left under `check` and why it is intended.

## Other views

A close-up, another angle, or a view inside a room comes from flags on the
render command:

```sh
# table.png with its hero view from behind and to the left
vxl object render table.voxj
  --profile review
  --view-orbit hero 225 20 fit
  --to png

# robot-close.png with the head part alone
vxl object render robot.voxj
  --select 'robot/head'
  --view-orbit close 30 20 fit
  --to png
  --file-stem robot-close

# room-inside.png from eye height toward the fireplace
vxl object render room.voxj
  --view-frame inside world
  --view-position inside 1.2 1.6 1.4
  --view-look-at inside -0.3 0.9 -1.4
  --view-fov inside 60
  --to png
  --file-stem room-inside
```

1. `--view-orbit` places a view by an azimuth and an elevation in degrees and a
   distance in meters or `fit`. `--view-look-at` beside it sets a point to
   circle at a distance in meters
2. A new view such as `close` adds `table-close.png` beside the sheet
   `table.png`. A close-up alone leaves `--profile review` off. The close-up
   takes `--file-stem` because without one it overwrites the sheet
3. A view placed by position takes `--view-frame`, `--view-position`, and a
   rotation flag such as `--view-look-at`
4. `--select` renders the matched parts alone. `--view-select <view> <select>`
   keeps the whole model and frames the view on the matched parts and their
   children. A model without parts takes `--view-look-at` for a close-up
5. `--rotate <part> <axis> <degrees>` rotates a part about its pivot for one
   render. A raised arm then shows its clearance. A pose the model keeps goes in
   the part's `rotation`

## Animating

A prompt that asks for motion, such as a wave, a blink, or a pulsing glow, gets
[clips](#clips) in the SDF script. A clip moves what the model already holds: a
rigid track turns a joint part, a flipbook track swaps a flipbook's frames, and
a palette track changes a material. The review sheet draws the model at rest.
The rest pose still has to read as the prompt.

A pass for an animated model adds a filmstrip of each clip:

```sh
vxl sdf-doc build robot.ts --library materials && vxl sdf-doc voxelize robot.sdfj --voxel-size 0.025 --report && vxl object render robot.voxj --profile review --to png && vxl object render robot.voxj --profile glow --filmstrip greet 6 --to png
```

`robot-greet.png` draws the `hero` view at 6 times spread from the clip's start
to its end, left to right. The camera stays put and fits the whole motion.
`--profile glow` blooms the glowing materials as the review sheet does. Without
it, a strong glow washes out pale. `vxl animation list robot.voxj` shows each
clip's duration. A filmstrip can step over a key shorter than its spacing, such
as a 0.1-second blink. `--profile glow --still blink 2.05 --to png` writes that
moment alone to `robot-blink-2.05.png`. `--profile review` in place of
`--profile glow` draws each view of the sheet as a row.

Motion goes wrong in a few known ways:

1. A part turns about the wrong point or the wrong way. The `pivot` belongs at
   the joint. A positive turn follows the [right-hand rule](#coordinates)
2. A joint opens a gap, or a part passes through its neighbor, as the part
   turns. A child part that ends in a ball centered on its pivot reads the same
   at any angle and hides the seam
3. Where flipbook frames move a shape part of a voxel at a time, a thin feature
   blinks and a slow move boils along its edges. Whole-voxel moves per frame
   keep the edges still
4. Grain or noise changes from one flipbook frame to the next

Flipbook frames built in a loop match each other only when every frame samples
the same way:

1. Every frame keeps the same seeds. A loop that makes each frame's `random`
   generator from the same seed gives every frame the same draws
2. A frame moves its shapes with `rotate` and `translate`, so their patterns
   ride along as [pattern frames](#pattern-frames) describe. A primitive rebuilt
   with new arguments, a `coat`, a `set`, and `speckle` read world positions. A
   moving shape slides through their patterns
3. `rotate` goes after `displace`, `twist`, and `bend`, so their bumps turn with
   the shape

## Making a video

A prompt that asks for a video gets an MP4 of each clip after the last pass:

```sh
# robot-greet.mp4, the greet clip in the hero view at 30 frames per second
vxl object render robot.voxj
  --profile glow
  --to mp4
  --play greet 30

# robot-greet.mp4 with the whole review sheet playing
vxl object render robot.voxj
  --profile review
  --to mp4
  --play greet 30
  --width 512
  --height 512
```

A video plays its clip once. Each view renders at `--width` by `--height`, 1024
pixels square by default. A frame of the five-view sheet then takes about 3
seconds, and 512 renders it eight times faster.

## Exporting a mesh

A prompt that asks for a mesh, a glTF, or a `.glb` file gets one from the
`.voxj` document after the last pass:

```sh
# table.glb with the materials baked into textures
vxl object mesh table.voxj
  --profile pbr

# table.glb with the gems, ice, and water kept transparent
vxl object mesh table.voxj
  --profile glass
```

1. `glass` replaces `pbr` for a model with a transparent material. The gems,
   `ice`, `water`, and any material with `transmission` or a `baseColor` alpha
   below 1 are transparent
2. `--to gltf` writes a text `table.gltf` with the textures embedded

The mesh keeps the model's size in meters and its parts as nodes.

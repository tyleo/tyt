# voxrender-bench-desktop

voxrender-wgpu's box view as a desktop app on the high-performance adapter.
`view`, `view-check`, `lit-check`, and `move-check` each draw or check one
view of a scene with no window. `gallery` shows the models under a directory
in a window. `bake` writes a model's baked file, which a later load reads in
place of its build.

## Run

```sh
cargo run --release -p voxrender-bench-desktop -- view S1 s1.png
cargo run --release -p voxrender-bench-desktop -- view-check S1
cargo run --release -p voxrender-bench-desktop -- lit-check S1
```

`view` draws a bench scene's first view as the shaded box raster and writes
it as a PNG. The view takes the image's shape. `view-check` draws that view
and the reference's image of it over a square image and prints how many of
the pixels that hit something opaque differ, or every pixel under a sky. `lit-check`
fills a scene's corner shadows on the GPU as the view does and again on the
CPU through the reference's walk. It prints how many corners differ. All three
take the start of a bench scene's name, such as `S1`.

Each of the three also takes the path of a Voxel Json model in place of a
scene's name. A model draws from vxl's hero view under vxl's studio rig and
the bloom vxl's review renders take:

```sh
cargo run --release -p voxrender-bench-desktop -- view chair.voxjz chair.png
```

`view` and `view-check` look from another point with `--eye` and
`--look-at`. Each flag takes three coordinates in the scene's meters. The
lights stay where the first view put them:

```sh
cargo run --release -p voxrender-bench-desktop -- view-check tank.voxjz --eye 0.1 0.08 0.7 --look-at 0 0.05 0
```

`view-check --headset` looks through a Quest 3's two eyes in place of the
view. The eyes sit 64 mm apart about the view's position and draw in one
frame. Each eye's edges sit off its axis as the headset gives them. The
command prints a line an eye:

```sh
cargo run --release -p voxrender-bench-desktop -- view-check S1 --headset
```

A view holds a scene's tiles in pages, each as large as one of the device's
storage bindings. `view` and `view-check` take `--page-bytes` to set a
smaller page, which draws a small scene in several:

```sh
cargo run --release -p voxrender-bench-desktop -- view S1 room.png --page-bytes 1400000
```

`view` and `view-check` take `--detail` with the fewest pixels a voxel
spans. Each object then keeps coarser copies of itself, and the view draws a
place at the coarsest copy whose voxels span that many pixels or fewer:

```sh
cargo run --release -p voxrender-bench-desktop -- view-check S5 --detail 1.4
```

`view` takes `--history` to draw through a view that keeps a history. The
view draws 32 frames, each through eyes that a different part of a pixel
shifts. The image holds their mean, which smooths every edge:

```sh
cargo run --release -p voxrender-bench-desktop -- view S1 s1.png --history
```

`--history-scale` takes the part of the image's width and height each of
those frames draws at, as the gallery takes it. `view-check` takes both
too.

`view`, `view-check`, and `gallery` draw under the sky `--sky` sets. `--sky`
takes the JSON a [render profile's `sky`](../../../../doc/ref/render/profile-language.md#skies)
does: a sky of a `*.sky.json` by its key, or one written in place.
`--sky-file` with `--sky-key` picks a sky of a file. `--sky-background`
draws a sky of one opaque color. Without a sky, the view draws its plain
backdrop. The sky's sun sits where the scene's sun shines from: a bench
scene's first light, or a model's studio key light. A profile sets `sky`, and
the sky's paths are relative to the `.voxbenchconfig` holding the profile:

```sh
cargo run --release -p voxrender-bench-desktop -- view chair.voxjz chair.png --sky-file noon.sky.json --sky-key noon
```

The `sky metals` and `sky glass` scenes stand under the reference's
fixture sky.

`--reflections` sets what shiny surfaces reflect. `hemisphere` reads the
scene's hemisphere lights, even under a sky. `sky` reads the sky and errors
without one. Without the flag, the reflections read the sky where there is one
and the hemisphere lights otherwise.

The plain backdrop shows the scene's hemisphere light from above after the
tonemap, which is `#DFDFDF` for a model under the studio rig. A sky of that
color with hemisphere reflections draws a model's plain look in place of a
profile's sky:

```sh
cargo run --release -p voxrender-bench-desktop -- view chair.voxjz chair.png
  --sky-background '#DFDFDF'
  --reflections hemisphere
```

`view` takes `--seconds` to draw S6 that far into its cubes' motion:

```sh
cargo run --release -p voxrender-bench-desktop -- view S6 s6.png --seconds 4
```

`move-check` moves S6's cubes through seven fixed times in one view. At each
time it compares the image with two views built where the cubes stand: one
that can move them and one that moves none. It prints a line a time with the
pixels each pair differs on and the most a channel differs by. It runs once
from the scene's view and once from inside a cube. `--images` takes a
directory for the moved and the still image of each time they differ:

```sh
cargo run --release -p voxrender-bench-desktop -- move-check S6 --images moves
```

## Profiles

`view` and `gallery` take their profiles over the default profiles `scene`
and `desktop-gallery`. The
[Quest app's README](../voxrender-bench-quest/README.md#profiles) gives the
profiles' shape and files. `profile gallery list` and `profile view list` list
the profiles each subcommand can apply and take `--layout` and
`--show-descriptions`. `stand list` lists the stands:

```sh
cargo run -p voxrender-bench-desktop -- profile gallery list
cargo run -p voxrender-bench-desktop -- stand list
```

## Images

`images` draws the check set into a directory as `view` draws each image.
A change that leaves every image the same byte for byte leaves the view's
pixels as they were:

```sh
cargo run --release -p voxrender-bench-desktop -- images before --glass-chart glass-chart.voxjz --valley valley.voxjz
cargo run --release -p voxrender-bench-desktop -- images after --glass-chart glass-chart.voxjz --valley valley.voxjz
diff -rq before after
```

The set holds each bench scene and the glass chart with and without a
history, and six views of the valley at a detail of 1.4. vxl builds the
glass chart from `voxrender-bench/test-models/glass-chart.ts`, as the
[Quest app's test models](../voxrender-bench-quest/README.md#test-models)
are built. Both runs take the same build. Without a model's path, the
command leaves out that model's images and says so.

## Bake

`bake` builds a Voxel Json model as a load does and writes what the load
built to the model's baked file. The file lies beside the model under the
model's name with `.bake` after it:

```sh
cargo run --release -p voxrender-bench-desktop -- bake valley.voxjz
```

`view`, `gallery`, and the Quest app's gallery load a model from its baked
file while the file is current. The file holds the model's tiles, the
sun's shadows, and the faces the mirror rays trace. The valley's file
holds 960 megabytes and loads on Quest 3 in about 4.5 s where the build
takes 49.

A file goes stale when one of these changes:

1. The model's document
2. The format's version, which a build that changes what a file holds
   raises
3. Whether the view draws coarser copies. `bake` keeps them for a view
   with a detail. `--coarser false` leaves them out for a view that draws
   every voxel
4. Whether the device draws glass
5. Where the sun of vxl's studio rig lies

A model with a stale file builds as a model with none does, and the load
says why the file is stale. `view-check` and `lit-check` read no baked
file.

## Gallery

`gallery` opens a window on the Voxel Json models under a directory and
shows them one at a time, as the Quest app's gallery does:

```sh
cargo run --release -p voxrender-bench-desktop -- gallery <models-dir>
```

A model lands on a table before the head and spans a meter. A keyboard and
a mouse steer:

| Control | Effect |
| --- | --- |
| N | Shows the next model |
| P | Shows the model before |
| W and S | Move ahead and back the way the head looks, up or down with it |
| A and D | Walk to each side |
| The arrows | Move as W, A, S, and D do |
| E and Q | Rise and sink |
| A drag | Turns the head |
| The wheel | Speeds the head up or slows it |
| Tab | Switches between the table and life size |
| R | Sets the model, the head, and the speed back as the model landed |
| Escape | Closes the window |

The head starts at 1.5 m a second across a table model a meter wide. Four
lines of the wheel double that speed or halve it, up to 16 times it and
down to a 4096th of it.

The head turns back to where it started when a model lands. The window's
title holds the model in view, the frames it draws a second, and the
slowest of them. The app prints each model as it loads, and the frames it drew once
the window closes. The image keeps the pixels the window opens with and
stretches when the window's size changes.

The gallery starts from the `desktop-gallery` profile: a detail of 1.4 and
a history at a scale of 0.7 in a window 1280 by 800 points. These flags
steer a run:

1. `--model` starts the gallery at the first model whose path holds the
   flag's text
2. `--detail` takes the fewest pixels a voxel spans, as `view` takes it
3. `--history` mixes each frame's pixels with what the frames before showed
   of the same points
4. `--history-scale` takes the part of the window's width and height each
   frame draws at under a history, over 0 and at most 1
5. `--turn-slack` takes the degrees the view can turn before its boxes need
   a new sort
6. `--width` and `--height` set the size the window opens at, in the
   display's points
7. `--place` moves the view to a
   [stand](../voxrender-bench-quest/README.md#stands) once the first model
   lands, as the Quest app's gallery does. `--place-seconds` and `--pin`
   step and hold the stands as there
8. `--seconds` closes the window after that many seconds
9. `--sky` and the flags beside it lay a sky over the models, as
   [`view`](#run) takes them
10. `--play-clips` plays the first clip of each model that holds one. A
    view with coarser copies cannot move placements, so the flag needs
    `--detail 0`

`--detail 0 --history false` draws every voxel at every pixel.

With the history, voxels about a pixel wide stop shimmering as the head
moves. Every edge draws smooth once the head holds still. A history softens
a moving view a little.

At a scale under 1 a frame draws fewer pixels, and the history fills each
pixel from the frames before. A scale of 0.7 draws half the pixels. The
frame takes less time and a moving view softens further.

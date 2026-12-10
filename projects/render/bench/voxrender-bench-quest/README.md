# voxrender-bench-quest

voxrender-bench's headset view and model gallery as a Meta Quest 3 OpenXR
app. The app opens an OpenXR session on Vulkan and builds wgpu from the
session's instance and device. Each frame, the box raster draws a bench
scene or a gallery's model for both eyes.

The app runs B0's device probe and logs each result on a line that starts
with `b0`. The voxrender-wgpu
[research](../../../../doc/plan/open/voxrender-wgpu/reference/research.md#7-next-phase-benchmarks-and-prototypes-in-order)
sets what B0 asks.

The crate builds only for Android. The repo README's Quest builds section
installs the tools.

## Build

The Gradle project lives in `android/`. Its `cargoNdk` task builds the crate's
release library, and AGP packages it with the Khronos OpenXR loader:

```sh
cd android
./gradlew assembleDebug
```

The first build downloads the JDK that `gradle/gradle-daemon-jvm.properties`
pins for Gradle's daemon.

## Run

With the headset connected over USB:

```sh
./gradlew installDebug
adb shell setprop debug.oculus.gpuLevel 4
adb shell am start -n com.tyleo.voxrenderbench/android.app.NativeActivity
adb logcat -s voxrender-bench
```

The property pins the GPU at level 4, the level the plan's thresholds
assume, until the headset reboots. `adb logcat -s VrApi` shows the level as
the second number after `GPU=` and the clock after the slash that follows.

The headset's library also lists the app under Unknown Sources. The session
starts only while the headset senses a face. The app logs B0's visibility
mask once the session has focus. The app logs the first window of frame
times about ten seconds after the session starts, then another every seven
seconds.

### Scale

`debug.voxrenderbench.scale` holds a part over 0 and at most 1. The app
draws that part of the eyes' recommended size along each side. Unset, the app
draws the recommended size of 1680 by 1760 an eye on Quest 3. At `0.8` it
draws 1344 by 1408, and the runtime stretches the image to the display.

### Off the face

Two commands let the session run with the headset on a desk. The first
pauses Guardian, which otherwise blocks the launch. The second fakes the
proximity sensor:

```sh
adb shell setprop debug.oculus.guardian_pause 1
adb shell am broadcast -a com.oculus.vrpowermanager.prox_close
```

Undo both before wearing the headset again:

```sh
adb shell setprop debug.oculus.guardian_pause 0
adb shell am broadcast -a com.oculus.vrpowermanager.automation_disable
```

A reboot also clears the property.

## View

`debug.voxrenderbench.models false` has the app show the bench scene S1
around the wearer in place of its gallery. The box raster draws the scene
for both eyes each frame. `debug.voxrenderbench.view` holds the start of
another bench scene's name:

```sh
adb shell setprop debug.voxrenderbench.models false
adb shell setprop debug.voxrenderbench.view S2
adb shell am start -n com.tyleo.voxrenderbench/android.app.NativeActivity
```

The wearer starts at the scene's first view. Every 600 frames the app logs
the view's mean and p99 time on the CPU on a `view` line beside B0's GPU
frame times. `'setprop debug.voxrenderbench.view ""'` returns the app to S1.

`debug.voxrenderbench.walk` holds a speed in meters a second. The app then
walks the wearer 60 m ahead from the view and back at that speed. The head
bobs with each step and looks 60 degrees to each side. Two runs draw the
same views because the walk steps by frames drawn:

```sh
adb shell setprop debug.voxrenderbench.walk 1.4
```

`'setprop debug.voxrenderbench.walk ""'` stops the walk.

The view shades as the contract's opaque surface under the scene's first sun
and its hemispheres. The GPU fills the sun's shadows at start. A face's
mirror ray traces the scene's opaque faces through a ray query. The face it
meets shades flat with no shadow. The rougher the face, the nearer what it
mirrors has to lie to show. A model's emission blooms as vxl's review
renders bloom it. Glass and water tint what lies behind them and the
sunlight that crosses them.

## Models

With no property set, the app shows a gallery of Voxel Json models one at
a time. The gallery draws each model as the view draws a scene. The gallery
holds every `.voxj` and `.voxjz` document under `models` in the app's
files. The app stops at start while that folder holds none. The models show
in the order of their paths. The gallery opens with
`valley-5km/valley-5km.voxjz` when the folder holds it. The voxrender-wgpu
[benchmarks](../../../../doc/plan/open/voxrender-wgpu/reference/benchmarks.md#the-5-km-valley-2026-11-13)
say where the valley's document comes from. `adb push` cannot create
folders there, so the models go through a temporary folder:

```sh
adb push <models-dir> /data/local/tmp/models
adb shell cp -r /data/local/tmp/models /sdcard/Android/data/com.tyleo.voxrenderbench/files/
adb shell rm -r /data/local/tmp/models
adb shell am start -n com.tyleo.voxrenderbench/android.app.NativeActivity
```

A model lands on a table before the wearer and spans a meter. The model
sits under vxl's studio rig as vxl's hero view places the rig. The Touch
controllers steer:

| Control | Effect |
| --- | --- |
| A or X | Shows the next model |
| B or Y | Shows the model before |
| Right stick to a side | Turns the wearer to that side |
| Right stick ahead or back | Raises or lowers the wearer |
| Left stick ahead or back | Moves along the head's line of sight, up or down with it |
| Left stick to a side | Walks level to that side of the way the head looks |
| Right trigger | Speeds the wearer up while held |
| Left trigger | Slows the wearer while held |
| Right grip | Grows the model around the point a meter ahead |
| Left grip | Shrinks the model |
| A press of either stick | Switches between the table and life size |
| Left menu button | Sets the model and the speed back as the model landed |

A full stick starts at 1.5 m a second. A full trigger changes that speed
four times over each second, down to a 64th of it and up to 16 times it.
The speed holds once the trigger lets go.

At life size the wearer stands on the model's floor 1.5 m before its
front. While a model loads on a thread of its own, the model before it
stays in view under a dimmed sky. The eyes show gray until the first model
lands. The valley takes about 50 s on Quest 3, and about 4.5 s from a
[baked file](#baked-files). The app logs each model on a `models` line
with the time its load took and how much of that went to its tiles.

Ten more properties steer a run:

1. `debug.voxrenderbench.model` starts the gallery at the first model whose
   path holds the property's text
2. `debug.voxrenderbench.tour` steps the gallery to the next model once each
   has shown for the property's count of seconds
3. `debug.voxrenderbench.detail` holds the count of pixels a model's voxels
   span before coarser ones draw in their place. Unset, the count is 1.4
4. `debug.voxrenderbench.history false` turns off the gallery's history,
   which mixes each frame's pixels with what the frames before showed of
   the same points
5. `debug.voxrenderbench.history_scale` holds the part of the eyes' width
   and height each frame draws at under the history, over 0 and at most 1.
   The history fills each pixel from the frames before. Unset, the part is
   0.7
6. `debug.voxrenderbench.gpu_aim` holds the milliseconds of GPU time the
   gallery's budget aims a frame at. Unset, the aim is 9.4
7. `debug.voxrenderbench.history_most` holds the most part the budget
   raises a frame to, at least the history's scale and at most 1. Unset,
   the part is 1
8. `debug.voxrenderbench.history_least` holds the least part the budget
   cuts a frame to, over 0 and at most the history's scale. Unset, the
   part is 0.5, or the scale where that is smaller
9. `debug.voxrenderbench.detail_least` holds the least the budget lowers
   the detail to, at most the detail. Unset, the count is 1, or the detail
   where that is smaller
10. `debug.voxrenderbench.detail_most` holds the most the budget raises the
    detail to, at least the detail. Unset, the count is 3, or the detail
    where that is larger

Each object keeps copies of itself at half, a quarter, and so on of its
voxels along each side. A copy's voxel is filled where one of the eight it
covers is, with the material most of them share. The view draws each place
at the coarsest copy whose voxels span the count of pixels or fewer. A
model's own voxels draw wherever they span more. A landscape on the table
then draws a few thousand boxes of voxels a pixel wide, where its own would
draw a hundred thousand of voxels a third as wide. A count of 1.4 changes
few pixels of a still frame. At 0, every voxel draws and no object keeps a
copy. A bench scene's view takes the property too. It draws every voxel
while the property is unset.

Under the history, a view's boxes draw to a texture of the view's, and
one more pass settles them into the eyes. Voxels about a pixel wide then
stop shimmering as the head moves. A history softens a moving view a
little.

At a scale under 1 the boxes draw to a smaller texture, and each of the
eyes' pixels takes the nearest of its samples. A scale of 0.7 draws half
the pixels. The frame takes less time and a moving view softens further.

A gallery's budget holds its frames near the aim. It reads the runtime's
count of the GPU time a frame of the app takes, which the runtime renews
about once a second. A model's frames start at the history's scale and the
detail. The budget moves the part a frame draws at and the detail
together, each by the same share of its range:

1. While a count runs over the aim, the budget cuts the part toward its
   least and raises the detail toward its most
2. While a count leaves time free under the aim, the budget raises the
   part toward its most and lowers the detail toward its least. It rises
   by the steps that fit in the free time at what its last rise cost a
   frame
3. A model that lands starts at the history's scale and the detail again.
   A switch between the table and life size does the same, and a reset
   does too

A model that leaves enough time free draws every pixel of the eyes and
every voxel a pixel wide. Under a budget, the history's texture holds the
pixels of the most part. A limit set to its start keeps the budget off
it:

```sh
adb shell setprop debug.voxrenderbench.history_most 0.7
adb shell setprop debug.voxrenderbench.history_least 0.7
adb shell setprop debug.voxrenderbench.detail_least 1.4
adb shell setprop debug.voxrenderbench.detail_most 1.4
```

The app logs the cut on a `budget` line each 600 frames, with the mean,
the least, and the most of the part and of the detail. A runtime that
counts no GPU time leaves the gallery with no budget.

A bench scene's view takes the history's two properties and the detail as
well, with no budget. It keeps a history only at `true`, and its frames
then draw every pixel while no scale is set.

### Pins

`debug.voxrenderbench.pin` holds the gallery's view still for timing it
[off the face](#off-the-face). The app reads the property each frame. The
property holds one of:

1. `x y z turn pitch scale`: a stand at `x y z` in the scene, turned `turn`
   degrees about +Y, at `scale` scene meters a meter. The head looks down by
   `pitch` degrees. A seventh number walks the stand along +X at that many
   scene meters a second, out for 10 s and back
2. `table`: the model's table stand, with the head looking down at the
   model. `table 4` shows the model 4 times as large

The app logs each new pin on a `pin` line. The budget then starts over. A
blank property hands the view back to the head and the controls:

```sh
adb shell "setprop debug.voxrenderbench.pin '1340 355 1310 0 30 1'"
adb shell 'setprop debug.voxrenderbench.pin ""'
```

While no pin holds the view, the app logs the pin that holds the wearer's
view on a `stand` line each 600 frames. A slow view found in the headset
can then be timed off the face.
[`tyt dev quest time`](../voxrender-bench-adb/README.md#time) sets the pins
and reads the times.

### Baked files

A model loads from its baked file while the file is current. The desktop
app's [`bake`](../voxrender-bench-desktop/README.md#bake) writes the file,
which goes beside the model on the headset:

```sh
cargo run --release -p voxrender-bench-desktop -- bake valley-5km.voxjz
adb push valley-5km.voxjz.bake /data/local/tmp/
adb shell mv /data/local/tmp/valley-5km.voxjz.bake /sdcard/Android/data/com.tyleo.voxrenderbench/files/models/valley-5km/
```

The `models` line of a model that loaded from its file ends with `from
its baked file`. A model whose file is stale builds, and its line says why
the file is stale. A file that keeps coarser copies is stale while
`debug.voxrenderbench.detail` is 0.

### Test models

Models that test the renderer stay out of the gallery's `models`. They go
under `tests` in the app's files. `debug.voxrenderbench.tests true` shows
that folder's models in the gallery's place. The bench's `test-models` folder
holds their SDF scripts:

| SDF script | Tests |
| --- | --- |
| `glass-chart.ts` | Panes that tint their shadows, a tank of water, a block of glass, a lamp in a glass case, and a wall's shadow across a glass slab |
| `pbr-chart.ts` | Five steps of roughness across metal slabs and gold, steel, and plastic spheres |

vxl builds a source into the document to push:

```sh
vxl sdf-doc build pbr-chart.ts
vxl sdf-doc voxelize pbr-chart.sdfj --voxel-size 0.006 --format zip
adb shell mkdir -p /sdcard/Android/data/com.tyleo.voxrenderbench/files/tests
adb push pbr-chart.voxjz /data/local/tmp/
adb shell mv /data/local/tmp/pbr-chart.voxjz /sdcard/Android/data/com.tyleo.voxrenderbench/files/tests/
adb shell setprop debug.voxrenderbench.tests true
```

## GPU counters

`ovrgpuprofiler` samples the GPU's counters each second while a view or a
gallery runs:

```sh
adb shell ovrgpuprofiler -m
adb shell ovrgpuprofiler -r="4,17,18,19,20,23,55"
```

`-m` lists the counters by id. `-r` prints the chosen ones each second. The
counts include the compositor's work.

## Pipeline statistics

`debug.voxrenderbench.statistics true` has the app log what the driver
reports for each of the view's pipelines on `pipeline statistics` lines
before its session opens:

```sh
adb shell setprop debug.voxrenderbench.statistics true
adb shell am start -n com.tyleo.voxrenderbench/android.app.NativeActivity
adb logcat -s voxrender-bench | grep "pipeline statistics"
```

Each line gives one stage of one pipeline. On Quest the driver counts the
stage's instructions and its reads, its registers, and the share of its
fibers that run at once. The line of a fragment stage reads `Mesh Shader`.
`setprop debug.voxrenderbench.statistics false` turns the lines off.

## Lint

A desktop build sees an empty crate, so lint for Android:

```sh
cargo clippy -p voxrender-bench-quest --target aarch64-linux-android -- -D warnings
```

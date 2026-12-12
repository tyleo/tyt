# voxrender-bench-quest

voxrender-bench's headset view and model gallery as a Meta Quest 3 OpenXR
app. The app opens an OpenXR session on Vulkan and builds wgpu from the
session's instance and device. It runs B0's device probe from the
voxrender-wgpu
[research](../../../../doc/plan/open/voxrender-wgpu/reference/research.md#7-next-phase-benchmarks-and-prototypes-in-order)
and logs each result on a `b0` line.

The crate builds only for Android. The repo README's Quest builds section
installs the tools.

## Build

The Gradle project in `android/` builds the crate's release library with
`cargoNdk` and packages it with the Khronos OpenXR loader:

```sh
cd android
./gradlew assembleDebug
```

## Run

With the headset connected over USB:

```sh
./gradlew installDebug
adb shell setprop debug.oculus.gpuLevel 4
adb shell am start -n com.tyleo.voxrenderbench/android.app.NativeActivity
adb logcat -s voxrender-bench
```

The `gpuLevel` property pins the GPU at level 4 until the headset reboots.
The session starts only while the headset senses a face.

## Properties

System properties under `debug.voxrenderbench.` steer a run. The app reads
them at start, except `pin` and `place`:

```sh
adb shell setprop debug.voxrenderbench.insets false
adb shell 'setprop debug.voxrenderbench.insets ""'
```

| Property | Effect | Unset |
| --- | --- | --- |
| `models` | `false` shows a bench scene in place of the gallery | `true` |
| `view` | The start of the bench scene's name | `S1` |
| `walk` | Meters a second the wearer walks 60 m out from a bench scene's view and back | No walk |
| `tests` | `true` shows the models under `tests` in place of `models` | `false` |
| `model` | Starts the gallery at the first model whose path holds the text | The valley |
| `tour` | Seconds each model shows before the next | No tour |
| `pin` | Holds the gallery's view still, as [Pins](#pins) lists | The head |
| `place` | Moves the gallery's view once to a pin's stand. The head and the controls steer on from there | No move |
| `scale` | Part of the eyes' recommended size the app draws, over 0 and at most 1 | 1 |
| `insets` | `true` draws the runtime's foveated inset: each eye at half resolution, and an inset view over its middle at full resolution | On, or off in a bench scene |
| `eyes_detail` | The eyes' detail under `insets`, in multiples of the inset's. Over 1 the eyes pick coarser copies than the inset | 1 |
| `detail` | Pixels a voxel spans before a coarser copy draws. 0 draws every voxel | 1.4, or 0 in a bench scene |
| `history` | `false` turns off the history, which mixes each frame with the frames before | On, or off in a bench scene |
| `history_scale` | Part of the eyes' width and height a frame draws at under the history | 0.7, or 1 in a bench scene |
| `history_most` | Most part the budget raises a frame to | 1 |
| `history_least` | Least part the budget cuts a frame to | 0.5 |
| `detail_least` | Least detail the budget lowers to | 1 |
| `detail_most` | Most detail the budget raises to | 3 |
| `gpu_aim` | Milliseconds of GPU time the gallery's budget aims a frame at | 7 |
| `late_frames` | Late frames among the last `late_window` that cut the budget at once, ahead of the runtime's count of the GPU's time. A frame shows late where it shows two or more display periods after the one before | 3 |
| `late_window` | The last frames the budget watches for `late_frames` | 45 |
| `turn_slack` | Degrees an eye's field turns before the view's boxes need a new sort. A sort leaves out the boxes no eye sees within that turn | 20 |
| `statistics` | `true` logs each pipeline's driver statistics on `pipeline statistics` lines | `false` |

The budget moves each frame's part and detail between their limits to hold
the aim. Limits set to the history's scale and the detail hold it still.

### Pins

`pin` holds one of:

1. `x y z turn pitch scale`: a stand at `x y z` in the scene, turned `turn`
   degrees about +Y, at `scale` scene meters a meter, with the head looking
   down by `pitch` degrees. A seventh number walks the stand along +X at
   that many scene meters a second, out for 10 s and back. An eighth turns
   the stand that many degrees a second about +Y through the head
2. `table`: the model's table stand. `table 4` shows the model 4 times as
   large

```sh
adb shell "setprop debug.voxrenderbench.pin '1340 355 1310 0 30 1'"
```

With no pin, the app logs the wearer's view as a pin on a `stand` line.
`place` takes a pin that does not walk or turn and leaves the head free. A new
text moves the view again:

```sh
adb shell "setprop debug.voxrenderbench.place '1340 355 1310 0 30 1'"
```
[`tyt vxl dev quest time`](../voxrender-bench-adb/README.md#time) sets pins
and reads the times.

### Off the face

These let the session run with the headset on a desk:

```sh
adb shell setprop debug.oculus.guardian_pause 1
adb shell am broadcast -a com.oculus.vrpowermanager.prox_close
```

Undo both before wearing the headset again:

```sh
adb shell setprop debug.oculus.guardian_pause 0
adb shell am broadcast -a com.oculus.vrpowermanager.automation_disable
```

## Models

The gallery shows each `.voxj` and `.voxjz` document under `models` in the
app's files, in path order, starting at `valley-5km/valley-5km.voxjz`. The
voxrender-wgpu
[benchmarks](../../../../doc/plan/open/voxrender-wgpu/reference/benchmarks.md#the-5-km-valley-2026-11-13)
say where the valley comes from. `adb push` cannot create folders there:

```sh
adb push <models-dir> /data/local/tmp/models
adb shell cp -r /data/local/tmp/models /sdcard/Android/data/com.tyleo.voxrenderbench/files/
adb shell rm -r /data/local/tmp/models
```

| Control | Effect |
| --- | --- |
| A or X | Shows the next model |
| B or Y | Shows the model before |
| Right stick to a side | Turns the wearer to that side |
| Right stick ahead or back | Raises or lowers the wearer |
| Left stick ahead or back | Moves along the head's line of sight |
| Left stick to a side | Walks level to that side |
| Right trigger | Speeds the wearer up while held |
| Left trigger | Slows the wearer while held |
| Right grip | Grows the model around the point a meter ahead |
| Left grip | Shrinks the model |
| A press of either stick | Switches between the table and life size |
| Left menu button | Sets the model and the speed back as the model landed |

### Baked files

A model loads from a current baked file beside it. The desktop app's
[`bake`](../voxrender-bench-desktop/README.md#bake) writes the file:

```sh
cargo run --release -p voxrender-bench-desktop -- bake valley-5km.voxjz
adb push valley-5km.voxjz.bake /data/local/tmp/
adb shell mv /data/local/tmp/valley-5km.voxjz.bake /sdcard/Android/data/com.tyleo.voxrenderbench/files/models/valley-5km/
```

### Test models

Models that test the renderer go under `tests` in the app's files, which
the `tests` property shows. The bench's `test-models` folder holds their SDF
scripts:

| SDF script | Tests |
| --- | --- |
| `glass-chart.ts` | Panes that tint their shadows, a tank of water, a block of glass, a lamp in a glass case, and a wall's shadow across a glass slab |
| `pbr-chart.ts` | Five steps of roughness across metal slabs and gold, steel, and plastic spheres |

```sh
vxl sdf-doc build pbr-chart.ts
vxl sdf-doc voxelize pbr-chart.sdfj --voxel-size 0.006 --format zip
adb shell mkdir -p /sdcard/Android/data/com.tyleo.voxrenderbench/files/tests
adb push pbr-chart.voxjz /data/local/tmp/
adb shell mv /data/local/tmp/pbr-chart.voxjz /sdcard/Android/data/com.tyleo.voxrenderbench/files/tests/
```

## GPU counters

`ovrgpuprofiler` samples the GPU's counters each second. `-m` lists them by
id, and `-r` prints the chosen ones:

```sh
adb shell ovrgpuprofiler -m
adb shell ovrgpuprofiler -r="4,17,18,19,20,23,55"
```

## Lint

A desktop build sees an empty crate, so lint for Android:

```sh
cargo clippy -p voxrender-bench-quest --target aarch64-linux-android -- -D warnings
```

# voxrender-bench-quest

voxrender-wgpu's box view and voxrender-bench's model gallery as a Meta
Quest 3 OpenXR app. The app opens an OpenXR session on Vulkan and builds wgpu from the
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
adb shell am start -n com.tyleo.voxrenderbench/android.app.NativeActivity --es args gallery
adb logcat -s voxrender-bench
```

The `gpuLevel` property pins the GPU at level 4 until the headset reboots.
The session starts only while the headset senses a face.

## Command line

The launch's `args` extra holds the app's command line, which the app
splits into words as a shell does. A launch without it runs `gallery`.
`gallery` shows the models in the app's files, and `scene` shows a bench
scene. adb's shell splits the line once more, so a line of several words
goes between single quotes:

```sh
adb shell "am start -n com.tyleo.voxrenderbench/android.app.NativeActivity --es args 'scene S5 --walk 2'"
```

`--help` after a subcommand logs its options, and the app ends. The app logs the
line it runs on a `line:` line.

`scene S6` moves its cubes each frame. `--motion false` holds them where
they start. `--seconds` stands them that far into their motion and still
redraws each frame as moved. `--mover-shadows false` leaves their shadows
out of each frame's work:

```sh
adb shell "am start -n com.tyleo.voxrenderbench/android.app.NativeActivity --es args 'scene S6 --mover-shadows false'"
```

### Profiles

A profile holds settings for a subcommand under a name, and `--profile`
applies it. A `.voxbenchconfig` holds profiles and stands in this shape:

```ts
/** A `.voxbenchconfig`. */
interface BenchConfig {
  /** The profiles, by name. */
  profiles?: Record<string, Profile>;

  /** The stands, by name, each as `--place` takes it. */
  stands?: Record<string, string>;
}

/** Each key besides `description` and `basedOn` mirrors the flag of its
 *  name, as `turnSlack` mirrors `--turn-slack`. */
interface Profile {
  /** One line the profile listing prints beside the name. */
  description?: string;

  /** The profiles this one builds on. */
  basedOn?: string[];

  /** Mirrors `--detail` or `--detail-budget`. */
  detail?: { kind: "held"; pixels: number } | { kind: "budget"; rungs: Rungs };

  /** Mirrors `--history-scale` or `--history-budget`. */
  historyScale?: { kind: "held"; part: number } | { kind: "budget"; rungs: Rungs };

  /** Mirrors `--sky` and the flags beside it. */
  sky?: SkyEntry;

  reflections?: "hemisphere" | "sky";
  lampShading?: "baked" | "per-pixel";

  /** Mirrors `--light-shading`, by each light's index. */
  lightShading?: Record<string, "baked" | "per-pixel">;

  model?: string;
  place?: string[];
  eye?: [x: number, y: number, z: number];
  lookAt?: [x: number, y: number, z: number];
  lateFrames?: [frames: number, window: number];

  history?: boolean; insets?: boolean; lateCut?: boolean; motion?: boolean;
  moverShadows?: boolean; pin?: boolean; playClips?: boolean;
  statistics?: boolean; tests?: boolean;

  eyesDetail?: number; gpuAim?: number; height?: number; pageBytes?: number;
  placeSeconds?: number; scale?: number; seconds?: number; tileLights?: number;
  tour?: number; turnSlack?: number; walk?: number; width?: number;
}

/** A value at the budget's best rung, at its start, and at its least rung. */
type Rungs = [best: number, start: number, least: number];
```

For example:

```jsonc
{
  "profiles": {
    "quest-narrow": {
      "description": "Holds quality still with the eyes at 0.8 of their size",
      "basedOn": ["quest-ab-timing"],
      "scale": 0.8
    }
  },
  "stands": { "dock": "1200 60 1400 90 15 1" }
}
```

`sky` takes the JSON a
[render profile's `sky`](../../../../doc/ref/render/profile-language.md#skies)
does.

A line's profiles merge by the
[profile rules](../../../../doc/ref/profiles/README.md#merging) over the
app's default profile for its subcommand, `quest-gallery` or `quest-scene`.
A subcommand ignores the keys it does not take, so one profile serves both
apps. A `budget` kind errors outside the Quest gallery.

voxrender-bench-config's `built_in_config.jsonc` holds the built-in
profiles and stands. A `.voxbenchconfig` in the home directory, then one in
each directory from the working directory's git root down to it, adds more
or replaces them by name. An unknown key or a value that does not fit its
key fails the load. On the headset the app reads the `.voxbenchconfig` in
its files, which
[`tyt vxl dev quest time`](../voxrender-bench-adb/README.md#time) pushes for
a run and removes after. The desktop app lists the profiles, as its
[README](../voxrender-bench-desktop/README.md#profiles) shows.

### Budget

The gallery's budget moves each frame's history scale and detail to hold
the GPU's time a frame near `--gpu-aim`. `--history-budget` and
`--detail-budget` each take the value at the budget's best rung, at its
start, and at its least rung. `--history-scale` and `--detail` hold the
value still in their place:

```sh
adb shell "am start -n com.tyleo.voxrenderbench/android.app.NativeActivity --es args 'gallery --detail-budget 1 1.4 2 --history-scale 0.8'"
```

A line that sets both of a pair fails. `quest-ab-timing` holds both values
still for timed runs.

### Stands

`--place` moves the gallery's view to a stand once the first model lands.
A stand is one of:

1. A stand's name, such as `high` or `low` over the valley's river. The
   desktop app's `stand list` lists the stands
2. `x y z turn pitch scale`: a stand at `x y z` in the scene, turned `turn`
   degrees about +Y, at `scale` scene meters a meter, with the head looking
   down by `pitch` degrees. A seventh number walks the stand along +X at
   that many scene meters a second, out for 10 s and back. An eighth turns
   the stand that many degrees a second about +Y through the head
3. `table`: the model's table stand. `table 4` shows the model 4 times as
   large

A `.voxbenchconfig` holding a stand that does not read fails to load.

Further stands follow in turn, each after `--place-seconds`. `--pin` holds
the view at each stand in place of the head and the controls, and a stand
that walks or turns needs it. `--pin` alone holds the table stand. The app
logs each stand on a `place` line:

```sh
adb shell "am start -n com.tyleo.voxrenderbench/android.app.NativeActivity --es args 'gallery --place high --place low --place-seconds 20 --pin'"
```

With no pin, the app logs the wearer's view as a stand's numbers on a
`stand` line.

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

### Sky

`gallery` lays a sky over the models with `--sky` and the flags beside it,
as the desktop app's [`view`](../voxrender-bench-desktop/README.md#run)
takes them. A relative path lands under the app's files. The
`quest-gallery` profile points to the valley's noon sky, and
`--sky-background '#DFDFDF' --reflections hemisphere` draws the models' plain
look in its place. The `sky` stand looks up the valley's river with the sky
over most of each eye. The sky's files go on the headset from the valley's
directory:

```sh
adb push sky /data/local/tmp/sky
adb shell cp -r /data/local/tmp/sky /sdcard/Android/data/com.tyleo.voxrenderbench/files/
adb shell rm -r /data/local/tmp/sky
adb shell "am start -n com.tyleo.voxrenderbench/android.app.NativeActivity --es args 'gallery --place sky'"
```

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
`gallery --tests` shows. The bench's `test-models` folder holds their SDF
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

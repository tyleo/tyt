# voxrender-bench-adb

Times the [Quest app](../voxrender-bench-quest/README.md) over adb with the
headset off the face. tyt's development build runs it as
`tyt vxl dev quest`.

Each command refuses while the headset is out of standby, as when someone
wears it, or while another run holds it. A run holds the headset awake off
the face. It pushes the
[profiles and stands](../voxrender-bench-quest/README.md#profiles) of the
working directory's `.voxbenchconfig` layers for the app to read. As the
run ends, or at Ctrl-C, it stops the app, removes the pushed config, and
lets the headset sleep. A watchdog on the headset does the same within
15 s of a run killed outright. Both commands take `--apk` to install a
build first and `--args` for the app's
[command line](../voxrender-bench-quest/README.md#command-line), `gallery`
by default.

## time

`time` starts the app, waits for its first model, and holds the gallery's
view at each [stand](../voxrender-bench-quest/README.md#stands) in turn. It
adds a pinned `--place` to the app's line for each stand:

```sh
tyt vxl dev quest time --args "gallery --profile quest-ab-timing" high "1340 80 1310 0 21 1" table
```

The run reads each stand's frames once they settle, 7 s after the app
logs its place. It prints the app's GPU time a frame for each window of
600 frames, the budget's lines, the runtime's frame rates, and the app's
memory as the stand ends:

```text
place "table" for 20 s
  app gpu: p50 4.360 p99 4.483, p50 4.368 p99 4.508
  budget: part 1.0000 from 1.0000 to 1.0000, detail 1.00 from 1.00 to 1.00
  vrapi: 90 to 91 fps, app 4.30 to 4.51 ms
  memory: gpu 1653 MB, most 1653 MB, resident 228 MB
```

## starts

`starts` starts the app over and over and reports how each start ends: the
first model lands or fails, or the app dies. `--baked false` hides the
models' baked files for the run, which makes each model build.
`--log-dir` keeps each start's whole log:

```sh
tyt vxl dev quest starts --count 10 --baked false --log-dir starts
```

Each start's line gives its load time, the most memory the app held, and
the error lines its process wrote, by tag:

```text
start 1: landed in 50199 ms, built; gpu most 1628 MB, resident most 1189 MB; error lines VrosSystemServiceRegistry 1
1 starts: 1 landed, 0 failed, 0 died, 0 timed out; loads 50199 to 50199 ms, median 50199
```

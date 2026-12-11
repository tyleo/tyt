# voxrender-bench-adb

Times the [Quest app](../voxrender-bench-quest/README.md) over adb with the
headset off the face. tyt's development build runs it as
`tyt vxl dev quest`.

Each command refuses while the headset is out of standby, as when someone
wears it, or while another run holds it. A run holds the headset awake off
the face. As the run ends, or at Ctrl-C, it stops the app, clears the app's
`debug.voxrenderbench` properties, and lets the headset sleep. A watchdog
on the headset does the same within 15 s of a run killed outright. Both
commands take `--apk` to install a build first and `--property` to set one
of the app's properties.

## time

`time` starts the app, waits for its first model, and holds the gallery's
view at each [pin](../voxrender-bench-quest/README.md#pins) in turn. An
empty pin leaves the view under the headset's pose:

```sh
tyt vxl dev quest time "1340 355 1310 0 30 1" table "" --property history_scale=0.7
```

The run reads each pin's frames once they settle, 7 s after the pin. It
prints the app's GPU time a frame for each window of 600 frames, the
budget's lines, the runtime's frame rates, and the app's memory as the pin
ends:

```text
pin "table" for 20 s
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

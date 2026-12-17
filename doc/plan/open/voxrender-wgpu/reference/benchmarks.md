# voxrender-wgpu benchmarks

_Part of the [voxrender-wgpu plan](../README.md)._ Each run gets a section with
its results and its device, OS and driver versions, GPU level, and
temperature. The [research](research.md)'s section 7 sets each benchmark's
threshold.

## B0 Quest 3, 2026-10-18

What the shipping runtime and driver expose. The app draws no scene: one
multiview pass clears both eyes. Each frame submits one projection layer
without depth.

- Device: Meta Quest 3, Horizon OS build 52433670048800520 on Android 14,
  OpenXR runtime Oculus 207.297.0
- GPU: Adreno 740, Qualcomm Vulkan driver build 810c66ceb7 dated 06/24/26,
  Vulkan 1.3.295
- wgpu 30.0.1 on Vulkan, openxr 0.22.0
- Command: the run steps in `voxrender-bench-quest`'s README, worn, at 90 Hz
- GPU level: 4 at 545 MHz, pinned through `debug.oculus.gpuLevel` and
  confirmed by VrApi
- Temperature: 30 to 32 C per VrApi

**Runtime.**

1. View configurations: PRIMARY_STEREO alone. The runtime lists no
   XR_VARJO_quad_views
2. Recommended image rect: 1680x1760 per eye, up to 8192, one sample
3. Motion vectors: 420x440 from XR_FB_space_warp and from each view of
   XR_EXT_frame_synthesis
4. XR_KHR_visibility_mask: listed. Every mask type is empty for both views
   once the session has focus
5. Swapchains: R8G8B8A8_SRGB color, D32_SFLOAT depth and R16G16B16A16_SFLOAT
   motion vectors all create three ways: with attachment usage alone, with
   OpenXR's unordered-access and mutable-format usage, and with Vulkan's
   STORAGE and MUTABLE_FORMAT through XR_META_vulkan_swapchain_create_info
6. Refresh rates: 72, 80, 90 and 120 Hz. The runtime starts at 72 Hz and
   takes the request for 90

**GPU.**

1. Vulkan: shaderInt64 and shaderFloat16 true, shaderSharedInt64Atomics
   false, rayQuery true
2. wgpu: EXPERIMENTAL_RAY_QUERY, MULTIVIEW with up to 6 views, SHADER_INT64,
   SUBGROUP and TIMESTAMP_QUERY_INSIDE_PASSES. No SHADER_F16
3. Indirect draws: `draw_indirect` and `draw_indexed_indirect` each turn 0
   of 4096 texels red, where the direct control turns all 4096. Neither
   dropping wgpu's indirect-call validation nor uploading the arguments
   through `write_buffer` changes the count
4. Indirect dispatch: `dispatch_workgroups_indirect` runs all 6 of its
   workgroups

**GPU frame times.** The app reports XR_META_performance_metrics over each
window of 600 frames after a 300-frame warm-up. Window 0 overlaps the launch
transition. VrApi counts three layers and about 1.56 ms of compositor time
during it. From window 1 on, VrApi counts one layer and no stale frames.

| Window | App p50 | App p99 | Compositor p50 | Compositor p99 |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 0.212 | 0.541 | 0.635 | 1.560 |
| 1 | 0.207 | 0.222 | 0.631 | 0.652 |
| 2 | 0.216 | 0.310 | 0.634 | 0.685 |
| 3 | 0.213 | 0.231 | 0.631 | 0.641 |
| 4 | 0.234 | 0.258 | 0.636 | 0.647 |
| 5 | 0.227 | 0.276 | 0.629 | 0.675 |

Times are in ms. An earlier run with the GPU unpinned held level 2 at
456 MHz. That run's compositor p50 was 0.731 ms, and its app p50 was
0.254 ms.

**Outcomes.**

1. B3 keeps arm (e) because ray query exists
2. The raster arms use direct draws over precomputed index ranges because
   indirect draws render nothing. B3 measures their CPU draw cost. The
   compute arm can use indirect dispatch
3. The compute arm writes the swapchain directly because STORAGE swapchains
   work
4. B9 compares in-app radial density with FDM because quad views are absent
5. Timewarp has no masked tiles to skip because the visibility mask is empty
6. The steady compositor p99 of at most 0.69 ms replaces the 1.3 ms
   placeholder in the research's 3.1. The app budget grows from 8.5 to
   9.1 ms. The contingency line takes the extra 0.6 ms. A depth layer or
   SpaceWarp can add compositor work. B10's full frame includes that work

## B1 desktop, 2026-10-18

The integer walk's ids and corner shadow bits on this Mac, against the
reference. The run times nothing, so it has no GPU level or temperature.

- Device: Apple M4 Max, Metal 4, macOS 27.0.1 (26A434)
- wgpu 30.0.1 on Metal. The adapter reports no driver version
- Command: `cargo run --release -p voxrender-bench-desktop -- b1 --size 256`
- Samples: each pixel's placement, cell, and face. On a pixel whose ids
  match, each light's four corner shadow rays, as whether each meets a
  surface
- Float walk: an f32 DDA over the same quantized inputs and tie order

| Scene | Views | Pixels | Shadow samples | Id mismatches | Shadow mismatches | Float id flips | Float shadow flips |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| cube | 1 | 65536 | 55176 | 0 | 0 | 0 | 0 |
| glass | 1 | 65536 | 128188 | 0 | 0 | 1 | 0 |
| glow | 1 | 65536 | 105484 | 0 | 0 | 0 | 0 |
| l-shape | 1 | 65536 | 89796 | 0 | 0 | 1 | 0 |
| room | 1 | 65536 | 133384 | 0 | 0 | 0 | 0 |
| spot-room | 1 | 65536 | 133384 | 0 | 0 | 0 | 0 |
| two-placements | 1 | 65536 | 57504 | 0 | 0 | 0 | 0 |
| precision views | 10 | 655360 | 0 | 0 | 0 | 19 | 0 |
| precision shadows, sparse | 3 | 196608 | 7031760 | 0 | 0 | 2 | 0 |
| precision shadows, dense | 3 | 196608 | 7186560 | 0 | 0 | 1 | 0 |
| precision shadows, stairs | 3 | 196608 | 6026240 | 0 | 0 | 0 | 0 |

The desktop half passes B1's line. The integer walk matches the reference on
every sample, including the shadow starts that two-placements carries into
the other grid in f32. A run at 64 by 64 pixels also matches everywhere.

The float walk flips 24 of 1,572,864 pixels and no shadow sample. The
research's simulation found f32 against f64 disagreeing on 2.3 to 8.0% of
corner samples. It traced that to input rounding, which the shared
quantization now removes for both walks. Every float flip is on a primary
ray.

**Bench scenes, 2026-10-19.** The research's five scenes joined B1 in S7,
run as above.

| Scene | Views | Pixels | Shadow samples | Id mismatches | Shadow mismatches | Float id flips | Float shadow flips |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| S1 art room | 2 | 131072 | 345556 | 0 | 0 | 6 | 0 |
| S2 city | 2 | 131072 | 376508 | 0 | 0 | 1 | 0 |
| S3 greenhouse | 3 | 196608 | 500392 | 0 | 0 | 10 | 0 |
| S4 foliage | 2 | 131072 | 174176 | 0 | 0 | 8 | 0 |
| S5 grazing floor | 2 | 131072 | 389416 | 0 | 0 | 7 | 0 |

The integer walk matches the reference on every sample of the five. The
earlier scenes' counts did not change.

**Tree walk, 2026-10-20.** S7's tree walk joined B1, run as above over all
sixteen scenes. It matches the reference on every id and shadow sample of
each. The integer and float counts did not change. A check build that lands
each skip one cell too far mismatches 0.4 to 4.3% of the pixels in S1 to S4.
S5 walks cell by cell, because every child its rays reach is a mixed leaf.

## B1 Quest 3, 2026-10-18

The integer walk's ids and corner shadow bits on the headset, against the
reference rendered there, and the GPU times of the walks and the chains.

- Device, GPU, wgpu, and openxr: as in B0
- Command: the run steps in `voxrender-bench-quest`'s README. The ids run
  before the session opens. The times run worn. The walks slow the frames
  to about 30 FPS
- GPU level: 4. VrApi showed 640 MHz on every sample of the first timing
  run. The second run showed 640 MHz on 101 of 117 samples and 285 MHz on
  16. The log did not record which samples fell inside the timed window
- Temperature: 40 C per VrApi
- Samples and float walk: as in B1 desktop

**Ids.**

| Scene | Views | Pixels | Shadow samples | Id mismatches | Shadow mismatches | Float id flips | Float shadow flips |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| cube | 1 | 65536 | 55176 | 0 | 0 | 0 | 0 |
| glass | 1 | 65536 | 128188 | 0 | 0 | 1 | 0 |
| glow | 1 | 65536 | 105484 | 0 | 0 | 0 | 0 |
| l-shape | 1 | 65536 | 89796 | 0 | 0 | 1 | 0 |
| room | 1 | 65536 | 133384 | 0 | 0 | 0 | 0 |
| spot-room | 1 | 65536 | 133384 | 0 | 0 | 0 | 0 |
| two-placements | 1 | 65536 | 57504 | 0 | 0 | 0 | 0 |
| precision views | 10 | 655360 | 0 | 0 | 0 | 10 | 0 |
| precision shadows, sparse | 3 | 196608 | 7031760 | 0 | 0 | 0 | 0 |
| precision shadows, dense | 3 | 196608 | 7186560 | 0 | 0 | 0 | 0 |
| precision shadows, stairs | 3 | 196608 | 6026240 | 0 | 0 | 0 | 0 |

The integer walk matches the reference on every sample, as on this Mac. The
float walk flips 12 pixels and no shadow sample, where this Mac's flipped 24.

**Times.**

- Kernels: the integer and float walks over the far wall scene 8 and 16
  cells deep, and the i32 and f32 chains of 64 links
- Each pass times one kernel over two 1680 by 1760 eyes with GPU
  timestamps. 300 passes warm up, and a window holds 600 per kernel
- Step ratio: the integer walk's growth from 8 to 16 cells deep over the
  float walk's
- This Mac: the device of B1 desktop, through
  `cargo run --release -p voxrender-bench-desktop -- b1-times`

| Kernel | Quest p50 | Quest p99 | Mac p50 | Mac p99 |
| --- | ---: | ---: | ---: | ---: |
| integer walk, 8 deep | 11.797 | 12.959 | 1.737 | 1.928 |
| float walk, 8 deep | 13.979 | 15.984 | 1.820 | 2.041 |
| integer walk, 16 deep | 18.121 | 20.119 | 3.236 | 3.467 |
| float walk, 16 deep | 21.870 | 22.829 | 3.172 | 3.391 |
| i32 chain | 17.246 | 19.203 | 0.651 | 0.824 |
| f32 chain | 16.835 | 18.796 | 0.593 | 0.674 |

Times are in ms, from one window on Quest and the second of three on this
Mac. The integer step costs 0.801x the float step on Quest and 1.108x on
this Mac. The i32 chain costs 1.024x the f32 chain on Quest and 1.098x on
this Mac. This Mac's three windows agree to within 0.5%.

The first Quest run timed the walks before their step rewrite. Its integer
walk took 23.8 and 47.9 ms and its float walk 15.2 and 24.0 ms, a step
ratio of 2.75x. Its three windows agreed to within 1%, and its 256-link
chains ran at 1.03x. The old integer step's cost came from indexing
vectors by a computed axis.

**Outcomes.**

1. B1 passes on Quest. The integer walk's ids and shadow bits match the
   reference everywhere
2. The integer step costs 0.80x a float step on Quest, under the 1.25x
   line. Decision 1 keeps the integer walk on Quest, so Quest's goldens
   need no float tolerance
3. On the Adreno 740, i32 add and compare cost about what f32 does. The
   research's doubt about integer throughput on Adreno does not apply to
   this walk
4. B1's NVIDIA, AMD, and phone runs wait for those devices

## B2 Quest 3, 2026-10-22

The step cost of four memory layouts and the primary ray rates of the tree
walk and hardware ray query, on the headset and on this Mac.

- Device, GPU, wgpu, and openxr: as in B0
- Command: the run steps in `voxrender-bench-quest`'s README. B1's ids run
  before the session opens. The times run worn. The slowest trace holds a
  frame for about 160 ms
- GPU level: 4. The run sampled no clock
- Temperature: 35 C on the SoC sensor right after the window
- This Mac: the device of B1 desktop, through
  `cargo run --release -p voxrender-bench-desktop -- b2-times` and
  `cargo run --release -p voxrender-bench-desktop -- b1 --size 256`

**Ids.** B1 gained the ray query's integer and float marches over 4^3 and
16^3 bricks. A TLAS of placements finds the candidate bricks that each march
walks. The float march carries the world ray into the grid through
the placement's transform. The counts are Quest's.

| Scene | Tree id mismatches | Tree shadow mismatches | Integer 4^3 id mismatches | Integer 16^3 id mismatches | Float 4^3 id flips | Float 16^3 id flips |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| cube | 0 | 0 | 0 | 0 | 3 | 3 |
| glass | 0 | 0 | 0 | 0 | 5 | 5 |
| glow | 0 | 0 | 0 | 0 | 5 | 5 |
| l-shape | 0 | 0 | 0 | 0 | 8 | 8 |
| room | 0 | 0 | 0 | 0 | 6 | 6 |
| spot-room | 0 | 0 | 0 | 0 | 6 | 6 |
| two-placements | 0 | 0 | 0 | 0 | 1 | 1 |
| precision views | 0 | 0 | 0 | 0 | 176 | 170 |
| precision shadows, sparse | 0 | 0 | 0 | 0 | 55 | 54 |
| precision shadows, dense | 0 | 0 | 0 | 0 | 55 | 55 |
| precision shadows, stairs | 0 | 0 | 0 | 0 | 38 | 38 |
| S1 art room | 0 | 0 | 0 | 0 | 130 | 130 |
| S2 city | 0 | 1 | 0 | 0 | 312 | 312 |
| S3 greenhouse | 0 | 0 | 0 | 0 | 326 | 326 |
| S4 foliage | 0 | 0 | 0 | 0 | 96 | 96 |
| S5 grazing floor | 0 | 0 | 0 | 0 | 715 | 715 |

The integer marches match the reference on every pixel of every scene. The
float marches flip 0.10% of S1's pixels, 0.24% of S2's, 0.17% of S3's, and
0.55% of S5's. This Mac's float counts fall within 1.2% of Quest's. Its
integer and tree counts match Quest's except on S2.

On Quest, one of S2's shadow samples mismatches for the integer, float, and
tree walks alike. The three walks see corner 3 of pixel (111, 114) in view 1
shadowed, where the reference rendered on the headset sees it lit. This Mac's
walks and reference agree there. The share stays far under B1's line.

**Step loops.** Each pass times one layout at one step count over two 1680
by 1760 eyes. 300 passes warm up, and a window holds 120 per kernel. Times
are in ms, from one window on each device.

| Kernel | Quest p50 | Quest p99 | Mac p50 | Mac p99 |
| --- | ---: | ---: | ---: | ---: |
| storage buffer, 8 steps | 4.616 | 6.861 | 0.589 | 0.726 |
| storage buffer, 16 steps | 11.282 | 12.719 | 1.159 | 1.327 |
| storage buffer, 32 steps | 22.372 | 23.471 | 2.299 | 2.555 |
| 3D texture, 8 steps | 6.760 | 7.036 | 0.571 | 0.574 |
| 3D texture, 16 steps | 11.929 | 12.924 | 1.119 | 1.259 |
| 3D texture, 32 steps | 28.090 | 28.923 | 2.214 | 2.489 |
| 2D array, 8 steps | 5.401 | 8.006 | 0.573 | 0.709 |
| 2D array, 16 steps | 14.217 | 15.885 | 1.121 | 1.281 |
| 2D array, 32 steps | 26.068 | 28.595 | 2.219 | 2.363 |
| u32-pair masks, 8 steps | 9.494 | 9.747 | 0.691 | 0.828 |
| u32-pair masks, 16 steps | 16.208 | 18.819 | 1.361 | 1.634 |
| u32-pair masks, 32 steps | 35.889 | 37.789 | 2.708 | 2.867 |

Each layout's least-squares line through its p50s against the step count:

| Layout | Quest ms per step | Quest Gsteps/s | Mac ms per step | Mac Gsteps/s |
| --- | ---: | ---: | ---: | ---: |
| storage buffer | 0.7332 | 8.07 | 0.0712 | 83.01 |
| 3D texture | 0.9061 | 6.53 | 0.0685 | 86.36 |
| 2D array | 0.8439 | 7.01 | 0.0686 | 86.20 |
| u32-pair masks | 1.1184 | 5.29 | 0.0840 | 70.37 |

Each Quest line's intercept falls between -1.3 and -0.3 ms because 8 steps
cost less per step than 16 or 32.

**Traces.** The tree walk and the four ray query arms trace S1 and S5 without
their lights. Both eyes trace the scene's view. The traces share the step
loops' window.

| Trace | Quest p50 | Quest Grays/s | Mac p50 | Mac Grays/s |
| --- | ---: | ---: | ---: | ---: |
| tree walk, S1 | 161.725 | 0.037 | 11.171 | 0.529 |
| ray query, integer march, 4^3, S1 | 83.260 | 0.071 | 8.888 | 0.665 |
| ray query, integer march, 16^3, S1 | 103.242 | 0.057 | 10.287 | 0.575 |
| ray query, float march, 4^3, S1 | 78.567 | 0.075 | 7.156 | 0.826 |
| ray query, float march, 16^3, S1 | 75.778 | 0.078 | 6.755 | 0.875 |
| tree walk, S5 | 19.469 | 0.304 | 1.288 | 4.592 |
| ray query, integer march, 4^3, S5 | 51.982 | 0.114 | 8.366 | 0.707 |
| ray query, integer march, 16^3, S5 | 33.703 | 0.175 | 4.330 | 1.366 |
| ray query, float march, 4^3, S5 | 53.033 | 0.112 | 7.084 | 0.835 |
| ray query, float march, 16^3, S5 | 38.138 | 0.155 | 3.862 | 1.531 |

The tree walk takes 18.6 loop iterations per ray on S1 and 2.7 on S5. That
is 0.68 and 0.83 Giterations/s on Quest, and 9.83 and 12.49 on this Mac. One
iteration costs about 12 storage-buffer steps on Quest and 8.4 on this Mac.
The Quest p99s sit within 6% of the p50s.

**Outcomes.**

1. R falls under 0.25 Grays/s on S1 and between 0.25 and 0.5 on S5. The best
   S1 rate is 0.078 Grays/s, from the ray query's float march over 16^3
   bricks. The best S5 rate is 0.304, from the tree walk. Under B2's
   threshold, the march serves only glass and shadows
2. At those rates, 3.5 ms marches about 4.6% of the default frame's 5.91 M
   pixels on S1 and 18% on S5
3. R picks B3's arms after S9 tries to raise these rates. At the rates
   above, B3 would build only (d), the greedy mesh, and (c), the hybrid,
   because (a), (b), and (e) march every pixel
4. Risk 2 holds. A storage-buffer step costs about 104 lane-cycles at
   545 MHz over 1536 lanes, where the research's ALU figure allowed 100 to
   170 for a whole hierarchical step
5. Bricks stay in storage buffers. They lead the 2D array by 15% and the 3D
   texture by 24% on Quest. A u32-pair mask step costs 1.5x a
   storage-buffer step
6. On Quest the ray query beats the tree walk by 2.1x on S1 and loses by
   1.7x on S5. Both stay candidates for the shadow march B5 measures

## B2 re-baseline, 2026-10-25

S9.2's profile of where B2's time goes. B2 runs on trusted modules with new
step variants and launch kernels, beside the tree walk with the checks.

- Device: Meta Quest 3, Horizon OS build 52641960028000520 on Android 14,
  OpenXR runtime Oculus 209.147.0. GPU, driver, wgpu, and openxr as in B0
- Command: the run steps in `voxrender-bench-quest`'s README, worn. Two
  windows ran at 07:22 and 07:24 and one at 13:35. The tables hold the 13:35
  window
- GPU level: 4. The 13:35 window ran 89% of its time at 640 MHz, 7% at 599,
  and 4% at 545, a mean of 633 MHz. The morning windows logged 545 to 640 MHz
  without the shares
- Temperature: 33 C per VrApi two minutes after the 13:35 window
- This Mac: the device of B1 desktop, through
  `cargo run --release -p voxrender-bench-desktop -- b2-times`
- Ids: B1 passes on both devices. Quest's counts match B2 2026-10-22's
  table

**Clock.** Level 4 moves between 545, 599, and 640 MHz every few seconds, so
every window blends the three. The three windows' trace medians agree
within 2%. Kernels under 15 ms agree within 10%. B2 2026-10-22 sampled no
clock. Its checked tree walk on S1 took 161.7 ms, against 135.6 ms now, and
that 1.19x falls near the 1.16x between a mean of 633 MHz and level 4's
floor of 545.

**Probes.**

1. Subgroups: an 8x8 dispatch runs as one 64-wide subgroup on Quest and two
   32-wide ones on this Mac
2. Quad views: with an OpenXR 1.1 instance and the manifest tag, the runtime
   offers PRIMARY_STEREO_WITH_FOVEATED_INSET. Its four views each recommend
   840x880, 2.96 M pixels in all, where PRIMARY_STEREO's two recommend
   5.91 M
3. Focal lengths: the left eye spans -54 to 40 degrees across and -55 to 44
   down to up, and the right eye mirrors it. At 1680x1760, f is 758.3 px
   across and 735.2 px up

**Step loops.** Each pass times one loop at one step count over two 1680 by
1760 eyes. Times are p50s in ms. The rate comes from each loop's
least-squares line through its three p50s.

| Loop | Quest 8 | Quest 16 | Quest 32 | Quest Gsteps/s | Mac 8 | Mac 16 | Mac 32 | Mac Gsteps/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| storage buffer | 5.176 | 10.138 | 19.599 | 9.86 | 0.254 | 0.470 | 0.901 | 219.25 |
| 3D texture | 4.802 | 10.518 | 20.510 | 9.09 | 0.243 | 0.444 | 0.846 | 235.13 |
| 2D array | 4.802 | 10.506 | 20.373 | 9.18 | 0.250 | 0.461 | 0.879 | 225.88 |
| u32-pair masks | 6.321 | 13.345 | 26.865 | 6.92 | 0.359 | 0.688 | 1.355 | 142.46 |
| buffer, start hoisted | 3.201 | 5.789 | 10.089 | 20.80 | 0.232 | 0.428 | 0.813 | 244.72 |
| buffer, two chains | 2.877 | 5.390 | 11.889 | 31.13 | 0.281 | 0.534 | 1.024 | 382.86 |
| buffer, vec4 loads | 3.108 | 6.598 | 13.752 | 13.32 | 0.258 | 0.478 | 0.916 | 215.54 |
| buffer, uniform address | 2.592 | 4.729 | 10.622 | 17.42 | 0.234 | 0.427 | 0.813 | 245.07 |

The trusted storage-buffer step runs 1.22x B2 2026-10-22's on Quest and
2.6x on this Mac. Hoisting the start doubles the Quest rate again. Two chains
run 1.50x one chain on Quest and 1.56x on this Mac. On Quest, vec4 loads cost
0.64x the hoisted rate and a uniform address 0.84x.

**Launches.** The compute launch runs the hoisted loop at 0 to 8 steps. The
fragment launch draws both eyes with one triangle each. Times are p50s in
ms.

| Launch | Quest | Mac |
| --- | ---: | ---: |
| compute, 0 steps | 2.318 | 0.106 |
| compute, 1 step | 2.319 | 0.159 |
| compute, 2 steps | 2.321 | 0.171 |
| compute, 4 steps | 2.323 | 0.172 |
| compute, 8 steps | 2.793 | 0.232 |
| fragment | 0.228 | 0.056 |

On Quest, a compute pass over both eyes takes at least 2.32 ms, 10x the
fragment pass over the same pixels. Up to 4 steps hide under that floor. A
pass takes the floor or its work, whichever is longer. The step loops' lines
start at 8 steps, above the floor, so their intercepts hold no launch cost.

The hoisted loop at 8 steps takes 3.201 ms in the step loops' rows and
2.793 ms as the compute launch, the same pipeline in the same window. The
morning windows show the same gap. The two differ only in the pass before
them: the 32-step masks loop, and the 4-step launch. On this Mac both take
0.232 ms. The pass before can move a short Quest kernel's time by up to
15%.

**Traces.** The tree walk, with and without the checks, and the four ray
query arms trace S1 and S5 without their lights.

| Trace | Quest p50 | Quest Grays/s | Mac p50 | Mac Grays/s |
| --- | ---: | ---: | ---: | ---: |
| tree walk, S1 | 108.036 | 0.055 | 8.505 | 0.695 |
| tree walk, checked, S1 | 135.578 | 0.044 | 11.180 | 0.529 |
| ray query, integer march, 4^3, S1 | 67.187 | 0.088 | 7.742 | 0.764 |
| ray query, integer march, 16^3, S1 | 75.620 | 0.078 | 8.615 | 0.686 |
| ray query, float march, 4^3, S1 | 44.752 | 0.132 | 6.216 | 0.951 |
| ray query, float march, 16^3, S1 | 42.175 | 0.140 | 5.700 | 1.037 |
| tree walk, S5 | 13.392 | 0.442 | 1.064 | 5.559 |
| tree walk, checked, S5 | 16.949 | 0.349 | 1.290 | 4.583 |
| ray query, integer march, 4^3, S5 | 42.555 | 0.139 | 7.320 | 0.808 |
| ray query, integer march, 16^3, S5 | 27.298 | 0.217 | 3.730 | 1.586 |
| ray query, float march, 4^3, S5 | 30.350 | 0.195 | 6.187 | 0.956 |
| ray query, float march, 16^3, S5 | 21.691 | 0.273 | 3.282 | 1.802 |

The checks cost the tree walk 1.25x on S1 and 1.27x on S5 on Quest, and
1.31x and 1.21x on this Mac.

**Iterations.** A counted walk splits each ray's loop iterations by the side
of the region each one leaves. The counts match on both devices.

| Scene | Iterations per ray | Cell steps | 4^3 skips | 16^3 skips | Quest Giterations/s | Mac Giterations/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| S1 | 18.6 | 3.8 | 5.2 | 9.5 | 1.02 | 12.91 |
| S5 | 2.7 | 2.7 | 0.0 | 0.0 | 1.20 | 15.12 |

On S1, 79% of the iterations skip a region. One S1 iteration costs about 20
hoisted steps on Quest and 19 on this Mac.

**Shader lines.** One Xcode Metal capture of the S1 tree walk on this Mac,
on 2026-10-24, costs each line of the generated Metal. The walk compiles to
80 registers. Shares are of the whole shader.

| Code | Share |
| --- | ---: |
| `tree_walk` | 88.75% |
| `leave()`, crossing a region | 29.74% |
| `leave()`'s f32 guess, `(high * ONE - origin) / direction` | 6.35% |
| `leave()`'s crossing on another axis | 5.29% |
| `leave()`'s floor and clamp of that crossing | 3.49% |
| `leave()`'s correction loops | about 2% |
| `enter()`, no line over 3.03% | 22.27% |
| `at % size`, an i32 modulo by a runtime 4 or 16 | 13.11% |
| `region_at` | 6.54% |
| the single-cell step | about 0.8% |

**Counters.** `ovrgpuprofiler -r` sampled each profiled kernel for 7 seconds
on Quest at 640 MHz, on 2026-10-25. The profile runs each kernel alone.

| Counter | Tree walk, S1 | Tree walk, S5 | Ray query, float, 16^3, S1 | Hoisted, 16 steps | Compute launch | Fragment launch |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| % Shaders Busy | 94.9 | 93.2 | 94.3 | 93.1 | 27.6 | 5.6 |
| % Shaders Stalled | 8.6 | 15.8 | 4.5 | 6.0 | 22.3 | 0.2 |
| % Shader ALU Capacity Utilized | 56.4 | 39.8 | 51.6 | 57.7 | 11.1 | 68.4 |
| % Time ALUs Working | 59.7 | 44.5 | 64.3 | 59.9 | 11.5 | 71.0 |
| % Time EFUs Working | 6.3 | 1.9 | 7.8 | 1.2 | 2.5 | 15.2 |
| % Wave Context Occupancy | 51.6 | 51.9 | 51.7 | 98.8 | 20.5 | 95.0 |
| % L1 Hit | 89.4 | 81.5 | 91.5 | 85.9 | 62.4 | 62.5 |
| % Global Buffer Read L2 Hit | 78.4 | 80.2 | 78.6 | 75.5 | 75.1 | 75.0 |
| % Stalled on System Memory | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| % RTU Busy | 0.0 | 0.0 | 31.2 | 0.0 | 0.0 | 0.0 |
| % BVH Fetch Stall | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 0.0 |
| % Time Compute | 95.4 | 94.8 | 95.3 | 95.0 | 30.5 | 0.0 |
| % Kernel Load Cycles | 5.1 | 6.4 | 5.6 | 6.6 | 70.4 | 92.1 |

The compute launch spends 67% of its time shading fragments, so the eye
clear and the compositor fill its column. The launch columns do not isolate
the launches.

**Registers.** On 2026-10-25, RenderDoc Meta Fork v207.0 captured one frame
of each kernel while the profile ran on Quest. Its
KHR_pipeline_executable_properties view shows the driver's statistics. A
register holds one vec4. A scratch slot holds 16 bytes.

| Kernel | Registers | Scratch slots | ALU fiber occupancy | Instructions |
| --- | ---: | ---: | ---: | ---: |
| tree walk | 20 | 0 | 50% | 4563 |
| ray query, float march, 16^3 | 23 | 168 | 50% | 1912 |
| buffer, start hoisted, 16 steps | 3 | 0 | 100% | 168 |

The driver flags any scratch use as slow.

**Outcomes.**

1. R stays under 0.25 Grays/s on S1 and between 0.25 and 0.5 on S5. The best
   S1 rate is 0.140, from the ray query's float march over 16^3 bricks. The
   best S5 rate is 0.442, from the tree walk
2. Trusted modules gain 1.25x on the tree walk. The rest of the gain over
   B2 2026-10-22 falls within the clock's 1.16x
3. The walk computes more than it waits. Its ALUs work 60% of the time and
   stall 8.6%, its L1 hits 89%, and system memory stalls stay at 0.1%. Two
   chains gain 1.5x, short of the 2x that would mark a latency-bound loop.
   Rung 3 stays ahead of rung 4
4. The walk holds 20 registers and no scratch. Rung 1 moves rung 5's trims
   up only past 24 registers or a spill, so the trims stay at rung 5. The
   counters' 52% matches the driver's cap of 50% occupancy at 20 registers.
   The step loop holds 3 registers and runs at 100% occupancy
5. Region skips dominate. `leave()`, `enter()`, and `at % size` take 65% of
   the S1 walk, and the single-cell step under 1%. `at % size` divides by a
   power of two, which a mask could replace
6. No compute pass over both eyes runs under 2.32 ms on Quest, 21% of a
   90 Hz frame. A fragment pass over the same pixels takes 0.23 ms
7. Quad views cut the recommended pixels to 2.96 M, half of stereo's
8. Wave64 on Quest drops rung 5's 16x8 groups, which waited on wave128
9. Each invocation of the ray query march uses 2.7 KB of scratch

## S9.3 raster, 2026-10-25

A bare greedy-mesh raster of S1 and S5 gives the march a rate to beat. B2
times it beside the traces, and B1 counts its id flips.

- Device: Meta Quest 3 as in B2 re-baseline, run off the face through the
  steps in `voxrender-bench-quest`'s README. Seven windows ran from 19:06 to
  19:22. The tables hold the last
- GPU level: 4. The window ran 83% of its time at 640 MHz, 12% at 599, and
  5% at 545
- This Mac: the device of B1 desktop, through
  `cargo run --release -p voxrender-bench-desktop -- b2-times`

**Raster.** voxsurface meshes each object once, merging quads by occupancy
alone, and each placement draws its object. Depth runs reversed in f32. Each
fragment finds the cell under the hit point and writes the hit as the
march's ids, packed into an `Rgba8Unorm` texel, the 4 bytes of a shaded
pixel. The march writes 16. S1 draws 1988 quads over 8 placements, and S5
draws 803,082. Three arms run:

1. Two passes, one per eye
2. One multiview pass
3. One multiview pass with 4x MSAA, resolved

**Times.** Both eyes draw each scene's view at 1680 by 1760. A pixel counts
as a ray. Times are p50s in ms.

| Kernel | Quest p50 | Quest Grays/s | Mac p50 | Mac Grays/s |
| --- | ---: | ---: | ---: | ---: |
| tree walk, S1 | 106.517 | 0.056 | 8.981 | 0.658 |
| ray query, float march, 16^3, S1 | 42.183 | 0.140 | 6.034 | 0.980 |
| raster, two passes, S1 | 1.073 | 5.512 | 0.058 | 101.158 |
| raster, multiview, S1 | 1.112 | 5.319 | 0.061 | 97.343 |
| raster, multiview, 4x MSAA, S1 | 1.129 | 5.240 | 0.077 | 77.218 |
| tree walk, S5 | 13.601 | 0.435 | 1.130 | 5.235 |
| raster, two passes, S5 | 9.664 | 0.612 | 0.756 | 7.822 |
| raster, multiview, S5 | 8.928 | 0.662 | 0.955 | 6.192 |
| raster, multiview, 4x MSAA, S5 | 11.036 | 0.536 | 1.194 | 4.951 |

The seven windows' raster p50s agree within 7%, apart from the fifth, which
ran up to 1.16x slower.

**Ids.** B1 passes on both devices. The raster's flips count for the record.
On Quest at 256 by 256, they reach 0.12% of S1's pixels, 0.32% of S2's, and
0.68% of S5's. The reference walks quantized rays and the raster samples the
exact projection, so a pixel near a cell edge can land on either side. A few
pixels fall through cracks where a greedy quad's edge meets another's
corner. S3's hits need 34 bits, so B1 leaves it out.

**Outcomes.**

1. On S1 the raster runs 99x the tree walk and 39x the best march. On S5 it
   runs 1.5x the tree walk
2. S5's raster takes 8.9 ms, 80% of a 90 Hz frame, for 1.6 M triangles an
   eye. S1's raster takes 1.07 ms for 4000 triangles an eye, 4.7x the
   fragment launch
3. Multiview saves 8% on S5 and costs 4% on S1 on Quest. On this Mac it
   costs 1.26x on S5
4. 4x MSAA costs 1.24x on S5 and 1.02x on S1 on Quest, against the
   multiview pass
5. The march is behind on both scenes. The gap is smallest on S5, whose
   grazing floor holds 0.8 M quads

## S9.4 rung 2, 2026-10-27

Rung 2 makes three changes in turn and times each on this Mac through
`b2-times`. Each change stays only when it wins. B1 then gives the same ids
and shadows as before rung 2 on every scene. A Quest run confirms the batch.

- This Mac: the device of B1 desktop. Spotlight and media analysis loaded
  it through most runs and moved its times by up to 2.6x. Each comparison
  alternates its builds, three windows a run, and compares builds within a
  round
- Quest: the device of B2 re-baseline at GPU level 4, run off the face on
  2026-10-31. Each window ran 75% to 81% of its time at 640 MHz
- Times are each build's median p50 in ms

**Masks.** Each region's cube aligns to its power-of-two size. In the tree
walk and the float march, `& ~(size - 1)` replaces the runtime `% size`.

| Kernel | Before | Masks | Gain |
| --- | ---: | ---: | ---: |
| tree walk, S1 | 9.072 | 8.437 | 1.08x |
| tree walk, S5 | 1.133 | 1.136 | 1.00x |
| ray query, float march, 16^3, S1 | 6.071 | 5.631 | 1.08x |
| ray query, float march, 16^3, S5 | 3.498 | 3.304 | 1.06x |

**f32 jumps.** A region larger than a cell ends in one f32 jump in place of
`leave()`'s guess and correction loops. The jump takes each axis's exit time
from the exact integer distance to its face times the ray's reciprocal. It
then floors the ray's point at the soonest exit, clamped into the region. A
single cell keeps the integer step. Four variants ran:

| Variant | S1 gain | S5 gain | B1 |
| --- | ---: | ---: | --- |
| Every step f32, exits from per-ray reciprocals | 1.41x | 0.93x | fails: 0.11% to 0.24% of the precision scenes' shadow samples flip |
| Every step f32, exits from exact integer distances | 1.38x | 0.91x | passes: up to 0.004% of a scene's ids flip |
| Integer cell steps, f32 jumps set up once per ray | 1.39x | 0.97x | exact |
| Integer cell steps, f32 jumps set up in the jump | 1.37x | 1.00x | exact |

The last variant stays. It also gains 1.16x on the integer ray-query march's
S1 and 1.01x on its S5, since that march runs the tree walk.

**Placement cull.** Three parts ran in turn, against the f32 jumps:

1. Each walk ends one cell past the nearest hit so far: 0.96x on S1. S1
   lists its room first, so the room's walls set the nearest hit and no
   walk ends sooner
2. The walks also run last placement first: 1.02x on S1, 0.97x on S5. S1's
   iterations per ray fall from 18.6 to 16.7
3. An f32 slab test against the grid padded by a cell also skips the
   integer entry of a ray that misses: 1.30x to 1.35x on S1, 0.94x to 1.02x
   on S5. In forward order, the slab test gains 1.17x on S1

All three stay.

**Rung 2.** Three alternating runs of the build before rung 2 against the
build after it:

| Kernel | Gain per run |
| --- | ---: |
| tree walk, S1 | 1.94x, 2.06x, 1.91x |
| tree walk, S5 | 0.88x, 1.03x, 0.90x |
| ray query, integer march, 16^3, S1 | 1.17x, 1.26x, 1.16x |
| ray query, integer march, 16^3, S5 | 0.99x, 1.01x, 0.97x |
| ray query, float march, 16^3, S1 | 1.05x, 1.10x, 1.03x |
| ray query, float march, 16^3, S5 | 1.02x, 1.10x, 1.02x |

**Quest.** The build after rung 2 ran one window, then the build before it
ran three, then the build after it ran three more. Each kernel's p50s agree
within 1% across a build's windows. The table compares the three-window
runs:

| Kernel | Before | After | Gain |
| --- | ---: | ---: | ---: |
| tree walk, S1 | 107.187 | 80.683 | 1.33x |
| tree walk, checked, S1 | 135.617 | 71.912 | 1.89x |
| tree walk, S5 | 13.715 | 16.456 | 0.83x |
| tree walk, checked, S5 | 17.175 | 17.585 | 0.98x |
| ray query, integer march, 16^3, S1 | 75.684 | 58.694 | 1.29x |
| ray query, integer march, 16^3, S5 | 28.250 | 28.237 | 1.00x |
| ray query, float march, 16^3, S1 | 42.034 | 37.331 | 1.13x |
| ray query, float march, 16^3, S5 | 22.245 | 20.519 | 1.08x |
| raster, two passes, S5 | 10.155 | 13.662 | 0.74x |
| raster, multiview, S5 | 9.235 | 11.708 | 0.79x |
| raster, multiview, 4x MSAA, S5 | 11.036 | 11.201 | 0.99x |

S1's iterations per ray fall from 18.6 to 16.7, as on this Mac. Rung 2
leaves the raster's code alone. Yet in both runs after rung 2, the S5
raster's two-pass and multiview arms run slower. In rung 3, a third run of
the same build ran those arms 1.16x and 1.09x faster than the second. The S1
raster stays within 8%.

**Outcomes.**

1. The tree walk runs about 2x on this Mac's S1. The research expected 3.3x
   on S1 and 1.5x on S5 from the f32 walk and the cull
2. S5 runs 0.88x to 1.03x on this Mac. Its rays leave 2.7 regions, all
   single cells, so the f32 jumps never run there. The slab test and the end
   add their cost to each of its walks
3. On both devices, the tree walk gives the reference's ids and shadows on
   every B1 scene. The research's switch to the exact per-level exit does
   not fire
4. Quest confirms the batch on S1: 1.33x for the tree walk and 1.29x for
   the integer march, below the Mac's 2x. S5 loses more on Quest, at 0.83x
5. With its checks, the tree walk runs 1.89x on Quest's S1 and outruns the
   walk without them. Rung 4's footprint reads can show how the checks
   change the compiled walk
6. The S5 raster's two-pass and multiview arms move by up to 1.16x between
   runs of one build. The S9.3 bar holds

## S9.4 rung 3, 2026-10-31

Rung 3 adds boxes over the empty space the walk crosses. As in rung 2, this
Mac times each change against the build before it in three alternating rounds
of three windows. B1 gives the same tables as before rung 3.

**Tile boxes.** Each empty tile in the root stores the box of empty tiles
around it, up to 15 tiles a side. The f32 jump crosses the box in one step.

| Kernel | Before | Tile boxes | Gain per round |
| --- | ---: | ---: | ---: |
| tree walk, S1 | 4.181 | 3.218 | 1.30x, 1.30x, 1.26x |
| tree walk, checked, S1 | 4.644 | 3.585 | 1.30x, 1.30x, 1.23x |
| tree walk, S5 | 1.048 | 1.085 | 0.97x, 0.97x, 0.92x |
| ray query, integer march, 16^3, S1 | 7.010 | 7.312 | 0.96x, 0.97x, 0.92x |
| ray query, integer march, 16^3, S5 | 3.681 | 3.776 | 0.97x, 0.99x, 0.94x |
| ray query, float march, 16^3, S1 | 5.221 | 5.340 | 0.98x, 0.99x, 0.94x |
| ray query, float march, 16^3, S5 | 3.069 | 3.114 | 0.99x, 0.99x, 0.94x |

S1's iterations per ray fall from 16.7 to 8.6. Its 16^3 skips fall from 9.2
to 1.1, and its 3.1 cell steps and 4.4 4^3 skips stay. The integer march
cuts each box down to its brick. The float march leaves the boxes out. Both
marches pay for the box check in each region lookup.

**Quest.** Tile boxes ran three windows on Quest, off the face at GPU level
4 as in rung 2. The build before them then ran three more. Those runs land
within 1% of rung 2's on every walk.

| Kernel | Before | Tile boxes | Gain |
| --- | ---: | ---: | ---: |
| tree walk, S1 | 80.297 | 72.110 | 1.11x |
| tree walk, checked, S1 | 71.890 | 56.002 | 1.28x |
| tree walk, S5 | 16.413 | 16.026 | 1.02x |
| tree walk, checked, S5 | 17.345 | 14.308 | 1.21x |
| ray query, integer march, 16^3, S1 | 58.945 | 60.775 | 0.97x |
| ray query, integer march, 16^3, S5 | 28.103 | 28.998 | 0.97x |
| ray query, float march, 16^3, S1 | 37.306 | 38.168 | 0.98x |
| ray query, float march, 16^3, S5 | 20.295 | 21.147 | 0.96x |

The iteration counts match this Mac's. B1 passes on Quest.

**Child boxes.** The walk grows a box around an empty child from the node's
mask words. It adds a layer at a time along each axis the ray moves on. Two
variants ran against tile boxes:

| Variant | S1 iterations | S1 gain per round | S5 gain per round |
| --- | ---: | ---: | ---: |
| Up to 3 rounds of growth | 5.6 | 0.84x, 0.84x, 0.84x | 0.86x, 0.86x, 0.86x |
| 1 round of growth | 6.2 | 0.97x, 0.90x, 0.90x | 0.92x, 0.86x, 0.86x |

The float march leaves the growth off, yet it ran 0.92x with the 3-round
variant.

**Outcomes.**

1. Tile boxes halve S1's iterations. The research's model predicted 18.2
   to 9.75. The walk gains 1.30x in time, under the research's 1.6x to 1.9x
   and over the stop line at half the 1.94x iteration ratio. Tile boxes
   stay
2. Child boxes cut S1's 4^3 skips from 4.4 to 1.4 and lose on every
   kernel. S5's walks rarely grow a box and still lose 14%, so the growth
   costs the walk even where it does not run. The stop rule fires, and
   child boxes drop. The research profiles before adding more boxes
3. 2^3 coalescing needs to know which cells of a leaf are empty without
   reading their indices. It waits for rung 4's leaf occupancy masks
4. Quest gains 1.11x on S1 from half the iterations, so each iteration
   costs 1.73x as much there. Iterations no longer set the walk's time on
   Quest
5. The walk with the checks gains more on Quest: 1.28x on S1 and 1.21x on
   S5. It runs S1 in 56.0 ms against the plain walk's 72.1

## S9.4 raster then march, 2026-11-11

The first of S9.4's new approaches: a raster of boxes with a march in each
fragment. B1 checks its ids, and B2 times it beside the tree walk and S9.3's
raster.

- Device: Meta Quest 3 as in B2 re-baseline, run off the face at GPU level
  4. Each table gives its window's clock
- This Mac: the device of B1 desktop, through
  `cargo run --release -p voxrender-bench-desktop -- b2-times`
- Times are p10s in ms. The Mac's are the median of three windows

**Timer.** Two copies of one kernel read 3.2 and 4.0 ms at p50 in one Quest
window. A pass runs about 0.75 ms longer when the compositor interrupts it,
and which passes it interrupts follows the kernels around them. Two changes
answer it:

1. Each kernel takes turns of 20 passes in a row, and the first 4 of a turn
   go untimed
2. A window reports each kernel's least and p10 times beside its p50 and
   p99. The copies agree within 1% at p10

The sections before this one hold p50s from single-pass turns.

**Box raster.** Each tile of each object gives the box around its live
cells. One instanced draw puts each placement's boxes on screen, and each
fragment marches its pixel's ray through its box. The fragment writes its
hit as S9.3's raster packs it. Five arms run:

1. The ray query's integer march over the 64-tree along the pixel's
   quantized ray. Back faces draw, and each fragment writes its hit's depth
2. The ray query's float march, drawn the same way
3. A mask march, hit depth. Each tile holds a bit per cell. A fragment
   starts at the point the rasterizer gives it on its box and steps a cell
   at a time through the bits. It writes its hit's depth
4. The mask march, face depth. A fragment discards a miss and keeps its
   face's depth. The boxes draw front faces, nearest box first. A box that
   crosses another placement's box draws as arm 3 does
5. Arm 4 with solid boxes. A tile first gives up to four slabs of live
   cells alone, which draw as plain faces with no march

**Ids.** B1 passes on both devices. The integer march gives the reference's
ids on every scene, so the boxes' coverage and depth add no mismatch. The
other arms' flips count for the record. On Quest at 256 by 256:

| Scene | Raster | Float march | Mask, hit depth | Mask, face depth | Solid and mask |
| --- | ---: | ---: | ---: | ---: | ---: |
| precision views | 0.043% | 0.026% | 0.027% | 0.026% | 0.026% |
| S1 art room | 0.120% | 0.100% | 0.122% | 0.150% | 0.153% |
| S2 city | 0.320% | 0.238% | 0.315% | 0.315% | 0.315% |
| S4 foliage | 0.114% | 0.073% | 0.107% | 0.111% | 0.111% |
| S5 grazing floor | 0.680% | 0.546% | 0.590% | 0.631% | 0.631% |

**Depth probe.** The first box rasters drew front faces under a declared
depth bound, `@early_depth_test(less_equal)`, and gained nothing. A probe
then drew four costly layers over both eyes, each behind the last, in the
open and behind a near layer. Quest at 545 MHz:

| A costly fragment | Open | Behind a near layer |
| --- | ---: | ---: |
| writes color alone | 1.615 | 0.519 |
| can discard | 1.667 | 0.520 |
| writes depth | 7.079 | 7.445 |
| writes depth under the bound | 6.951 | 7.430 |

On Quest a fragment that writes depth always runs, with or without the
bound. A fragment that can discard is rejected like a plain one. On this
Mac a discarding layer hides behind a near layer and behind no layer of its
own kind. A depth-writing layer never hides.

**Times.** One Quest window ran every trace at 640 MHz for 87% of its time,
599 for 3%, and 545 for 10%.

| Kernel | Quest | Quest Grays/s | Mac |
| --- | ---: | ---: | ---: |
| tree walk, S1 | 61.715 | 0.096 | 3.215 |
| ray query, float march, 16^3, S1 | 37.685 | 0.157 | 5.331 |
| raster, two passes, S1 | 0.916 | 6.456 | 0.053 |
| box raster, integer march, S1 | 19.373 | 0.305 | 1.776 |
| box raster, float march, S1 | 10.661 | 0.555 | 1.011 |
| box raster, mask march, hit depth, S1 | 3.266 | 1.811 | 0.418 |
| box raster, mask march, face depth, S1 | 2.538 | 2.330 | 0.366 |
| box raster, solid boxes and mask march, face depth, S1 | 1.372 | 4.310 | 0.195 |
| tree walk, S5 | 15.477 | 0.382 | 1.072 |
| ray query, float march, 16^3, S5 | 19.343 | 0.306 | 3.096 |
| raster, two passes, S5 | 7.870 | 0.751 | 0.698 |
| box raster, integer march, S5 | 27.344 | 0.216 | 2.446 |
| box raster, float march, S5 | 20.944 | 0.282 | 2.042 |
| box raster, mask march, hit depth, S5 | 3.395 | 1.742 | 0.498 |
| box raster, mask march, face depth, S5 | 3.125 | 1.892 | 0.457 |
| box raster, solid boxes and mask march, face depth, S5 | 3.183 | 1.858 | 0.456 |
| raster, two passes, S2 | 136.953 | 0.043 | 14.335 |
| box raster, integer march, S2 | 146.909 | 0.040 | 12.371 |
| box raster, float march, S2 | 101.096 | 0.058 | 8.946 |
| box raster, mask march, hit depth, S2 | 23.293 | 0.254 | 2.967 |
| box raster, mask march, face depth, S2 | 12.302 | 0.481 | 2.051 |
| box raster, solid boxes and mask march, face depth, S2 | 14.317 | 0.413 | 1.985 |

S2's 1025 placements take the walks and the ray queries seconds a pass, so
only the rasters trace it.

Two more windows ran the face-depth arms alone, at 545 MHz for 98% and
100% of their time. Their p10s agree within 1%:

| Kernel | S1 | S5 | S2 |
| --- | ---: | ---: | ---: |
| box raster, mask march, face depth | 2.539 | 3.161 | 14.491 |
| box raster, solid boxes and mask march, face depth | 1.373 | 3.175 | 14.198 |

**Boxes.** How each scene's view splits its boxes:

| Scene | Tiles | Solid boxes | Marched boxes | Marched boxes that cross |
| --- | ---: | ---: | ---: | ---: |
| S1 | 388 | 381 | 45 | 13 |
| S5 | 4096 | 0 | 4096 | 0 |
| S2 | 25,301 | 3697 | 21,604 | 6957 |

A slab stays in the march when the cells left would cover over half of the
face it shows them. Without that rule S5's floor gave a slab under every
tile, and S5 ran 4.8 ms against 4.0 for the mask march alone, in p50s from
single-pass turns.

**Counts.** A counting build of arm 3 on this Mac, at 512 by 512, gives the
work per pixel when every box a ray crosses marches:

| Scene | Fragments | Cell steps | Hits |
| --- | ---: | ---: | ---: |
| S1 | 1.32 | 3.90 | 1.26 |
| S5 | 0.92 | 3.14 | 0.81 |
| S2 | 6.47 | 30.43 | 5.27 |

About a third of S5's fragments hit behind a nearer hit, and about two
thirds of S2's do. `ovrgpuprofiler` sampled the face-depth arms on Quest,
one pass a frame at 90 Hz. Its counters cover every fragment the GPU
shades. With no kernel fragments they show 16 M fragments a frame at 28
instructions each:

| Kernel | Instructions per fragment | Wave context occupancy |
| --- | ---: | ---: |
| mask march, S1 | 112 | 76% |
| solid boxes and mask march, S1 | 74 | 88% |
| mask march, S5 | 140 | 65% |
| mask march, S2 | 216 | 62% |

**Crossing boxes.** A build that keeps every box under face depth, right
or wrong, ran S2's mask march in 4.35 ms at 545 MHz against 14.49. The
boxes that cross cost S2 about 10 ms. The tiles share real space: S2's
tree crowns reach 1.9 m from trunks that stand 0.95 m inside a block's
corner, and its buildings start 0.55 to 1.95 m inside it.

**Variants that lost.**

1. Front faces under the declared depth bound, in p50s at 640 MHz from
   single-pass turns: the integer march ran S1 in 19.3 ms against 19.7 for
   back faces, the float march in 12.3 against 10.6, and the mask march in
   3.3 against 3.4. S5 ran 28.0 against 28.0, 24.4 against 21.0, and 4.9
   against 4.9
2. Boxes around 8^3 and 4^3 bricks ran S5 in 5.98 and 10.61 ms against
   3.20 for tiles, at 545 MHz
3. Sixteen distance bands, each drawing its solid boxes and then its
   marched ones, ran S5 in 3.92 ms against 3.16 for one draw, and S1 in
   1.32 against 1.37. The 15 more draws an eye cost S5 about 25 us each
4. A crossing tile's box gave way to the boxes of its 4^3 bricks, and only
   the bricks that still crossed kept hit depth. Of S2's 226,647 such
   boxes, 80,718 still crossed

**Outcomes.**

1. The solid and mask arm traces S1 in 1.37 ms and S5 in 3.18 at 545 MHz,
   both under B3's 3.5 ms. The times hold ids alone, without B3's shading
   load. The arm runs 45x the tree walk on S1 and 4.9x on S5
2. Against S9.3's raster the arm runs 0.67x on S1 and 2.5x on S5. On S2 it
   runs 9.6x and still takes 14.3 ms
3. Quest rejects a fragment before it runs only when the fragment writes
   no depth. Face depth follows from that. It gains 1.29x on S1, 1.09x on
   S5, and 1.89x on S2 over hit depth
4. A third of S2's marched boxes cross another placement's box and keep
   hit depth, which costs S2 about 10 of its 14.5 ms. S2 also runs with no
   LOD
5. Solid boxes take about 95% of S1's marched fragments and gain 1.85x
   there. S5 has none
6. The mask march's flips stay near the greedy-mesh raster's: 0.15%
   against 0.12% on S1, and 0.63% against 0.68% on S5
7. A pass's p50 moves by up to 24% with the compositor. A p10 compares two
   kernels within 1%
8. A full-screen draw costs about 25 us on Quest, so the boxes stay in few
   draws
9. The mask march runs at 62% to 76% occupancy and 112 to 216 instructions
   a fragment. Rung 4's register work now applies to this shader

## Headset view, 2026-11-11

The box raster as a live view. The Quest app draws a bench scene around the
wearer each frame, in place of its benchmarks.

- Device: Meta Quest 3 as in B2 re-baseline, off the face on a desk with
  tracking on, at 90 Hz and GPU level 4
- Command: the View steps in `voxrender-bench-quest`'s README
- Each frame sorts the scene's boxes nearest first on the CPU and draws
  both eyes in one multiview pass, from each eye's tracked pose and
  frustum. The pass runs the solid boxes and the mask march under face
  depth
- A hit takes its cell's base color, the sun without shadows, and the
  hemisphere, under the contract's tonemap. B3's shading load asks for
  more
- GPU times are the app's frame time from XR_META_performance_metrics over
  windows of 600 frames, in ms. The CPU time is the sort and the uploads

| Scene | Frame rate | GPU p50 | GPU p99 | CPU | GPU clock |
| --- | ---: | ---: | ---: | ---: | ---: |
| S1 | 90 Hz | 1.71 to 1.92 | 2.09 | 0.25 | 545 MHz |
| S5 | 90 Hz | 3.69 to 3.74 | 3.84 | 1.48 | 545 MHz |
| S2 | 71 Hz | 12.57 to 12.60 | 13.58 | 6.29 | 640 MHz |

VrApi reports no stale frames on S1 and S5, with the GPU busy 18% and 43%
of the time. On S2 it reports 22 stale frames a second and the GPU busy
97%.

**Outcomes.**

1. S1 and S5 hold 90 Hz in the headset with both eyes' own views. S1 leaves
   82% of the GPU idle, and S5 57%
2. The shaded S5 frame takes 3.7 ms against 3.2 for B2's ids. The view
   adds each eye's frustum, a material read, and the shading
3. S2 misses 90 Hz on both the GPU and the CPU. Its 25,301 boxes take
   6.3 ms a frame to sort and upload

## Box raster open ends, 2026-11-11

The open ends the raster-then-march round left, in the checklist's order.

- Device, commands, and GPU times: as in the two sections above
- CPU times are a frame's `BoxView::prepare` on Quest in ms, averaged over
  600 frames

**A box that holds an eye.** No bench view stood inside a box with live
cells, so B1 gained one: S4's garden from an empty cell inside a bush.
Under face depth the view showed a farther leaf on 38.7% of its pixels on
this Mac, at 64 by 64. The box that holds the eye draws its back faces.
The box behind it draws a front face on the same plane, and the two tied
in depth. Back faces now draw first and a part in 1024 nearer. The view
then flips no pixel on this Mac and 1 of 65,536 on Quest, and B1 passes on
both. The headset view also dropped a solid box within 2 cm of an eye. It
now draws every solid box.

**Frame CPU.** The view sorted and uploaded every box each frame. S2's
2.2 ms split into 0.56 for the placements' matrices, 0.27 for the boxes'
distances, 0.66 for the sort, 0.57 to copy the boxes in order, and 0.12 to
upload them. The order only feeds the depth test, so a sort now holds
until the head has moved 25 cm. The boxes within that reach draw their
back faces meanwhile.

| Scene | Boxes | Each frame sorts | A frame between sorts | A frame that sorts |
| --- | ---: | ---: | ---: | ---: |
| S1 | 426 | 0.25 | 0.08 | |
| S5 | 4096 | 0.45 | 0.08 | 0.28 |
| S2 | 25,301 | 2.25 | 0.24 | 1.11 |

A stale order costs the GPU nothing. With every sort taken from a point
25 cm off the head, the app's GPU frame time read 1.62 ms on S1 against
1.63, 3.77 on S5 against 3.75, and 12.65 on S2 against 12.60.

**Trims.** Five changes to the mask march's fragments, each kept for a
gain of 3% or more on S1 or S5. Times are Quest p10s in ms at 545 MHz, one
window a row. B1 passes on both devices after the last.

| State | Mask, S1 | Solid and mask, S1 | Solid and mask, S5 | Solid and mask, S2 |
| --- | ---: | ---: | ---: | ---: |
| Before | 2.539 | 1.371 | 3.167 | 14.213 |
| 1. A flat output gives the face's axis | 2.435 | 1.267 | 2.998 | 13.964 |
| 2. A loop ahead of the march leaves the first live cells | 2.248 | 1.214 | 2.736 | 12.906 |
| 3. The loops count no steps | 2.109 | 1.181 | 2.603 | 12.119 |
| 4. The setup stays in floats | 2.012 | 1.173 | 2.514 | 11.897 |
| 5. The projection is a constant, and a solid face knows its side | 2.042 | 1.080 | 2.523 | 11.984 |

1. Both triangles of a box's face start at a corner no other face starts
   at. A flat output of that corner reaches the face's fragments alone,
   so a fragment reads its face's axis and side where it took 19
   instructions to find them from its point
2. A ray that starts inside a box takes no hit in the live cells it starts
   in. The march's loop tracked that in a flag every step. A loop of its
   own now steps such a ray to its first empty cell
3. The loops end on the ray's distance to the box's far faces and count
   nothing. A finite ray always reaches that distance. The vertex stage
   sends a corner whose position or ray is not finite to the origin, so no
   other ray reaches a fragment
4. The box's low and high cells reach the fragment as floats, and the
   start cell, its bit, and the distances to the next faces come from
   them with no integer step
5. A module is built for one view, so the view's projection folds into
   it. A solid box's fragment takes the side of its face from the flat
   output and computes no ray

`ovrgpuprofiler` counts the compositor's fragments with the kernel's. A
frame with no kernel fragments shows 14 M fragments and 0.34 G
instructions, so the earlier section's instructions per fragment mix the
two. The kernel's share of a frame's instructions:

| Kernel | Before | After | Occupancy after |
| --- | ---: | ---: | ---: |
| solid boxes and mask march, S1 | 0.74 G | 0.59 G | 86% |
| solid boxes and mask march, S5 | 1.30 G | 1.05 G | 66% |

**Passes.** A render pass that holds one draw runs in a faster mode on
Quest. The mask arm on S5 draws its 4096 boxes through one pipeline, so
the same boxes in one draw or several show the mode alone:

| S5's 4096 boxes | ms |
| --- | ---: |
| One draw | 2.545 |
| Two draws of 2048 | 3.211 |
| Sixteen draws | 3.224 |
| Two draws, the second of one box | 3.166 |
| Two draws, the pipeline set once | 3.164 |
| Two draws, each from instance 0 | 3.217 |
| Two passes of one draw, the second loading the first's color and depth | 2.578 |

A second draw of any size slows the whole pass, and more draws cost no
more. `ovrgpuprofiler` shows 14 vertices shaded a box in such a pass
against 8. S2's 25,301 boxes ran in 8.0 ms as two draws in a pass and in
4.9 as a pass a draw, so the slower mode costs 110 to 160 ns a box. A
pass that loads the last pass's color and depth costs under 0.02 ms.
S1's 426 boxes go the other way: 1.26 ms in one pass against 1.39 at p50
as a pass a run. The driver has no setting for the mode. Its name is a
guess: a pass that renders straight to memory with no binning would
cost less a box and more a pixel.

The earlier section's 25 us a draw came from this switch. Its sixteen
bands lost on S5 because they left the faster mode.

**Crossing boxes.** A box that crossed another placement's box wrote its
hits' depth, and such a fragment runs before its depth test. Under face
depth the nearest face wins a pixel. That face holds the pixel's first
hit as long as each front face's fragment finds the first hit of any
placement inside its box, because a nearer hit in another box lies in
that box's span of the ray and so past the winning face. A fragment of a
box that shares space with others steps through its tile and then
through each of those boxes. No box then needs its hits' depth.

| Scene | Marched boxes | That cross | Crossers | Most a box |
| --- | ---: | ---: | ---: | ---: |
| S1 | 45 | 13 | 22 | 8 |
| S2 | 21,604 | 6157 | 14,070 | 22 |
| S4 | 1247 | 54 | 92 | 4 |

The table follows a tighter crossing test. Two boxes cross only where
no axis parts them as they lie. The first test compared the world boxes
around them. S2 had 6957 crossing boxes under that test.

Each step's p10 on the solid and mask arm, in ms at 545 MHz:

| State | S1 | S5 | S2 |
| --- | ---: | ---: | ---: |
| After the trims | 1.080 | 2.523 | 11.984 |
| The tighter crossing test | | | 11.780 |
| Crossing boxes step through their crossers, in one pass | 1.261 | 2.552 | 7.921 |
| A pass a run from 1024 boxes | 1.260 | 2.603 | 4.890 |
| Stray cells come off as boxes | 1.260 | 2.299 | 4.938 |
| Three faces a box from 1024 boxes | 1.260 | 2.068 | 4.733 |

1. A crosser carries a box around the space the two boxes share, in the
   first box's cells. A ray that misses that space skips the crosser.
   Without the test S2's crossing fragments ran in 10.9 ms where they
   now run in 8.0, both in one pass
2. A shader's size costs every fragment that runs it. With every marched
   box through the crossing fragment, S5 ran in 3.45 ms against 2.55,
   though it has no crosser. A front fragment that called the shared
   march ran S5 in 2.83 ms against 2.61 with a loop of its own. The
   boxes that cross no other keep a small fragment and their own run
3. S1's 13 crossing boxes are its crates. Their fragments cost more than
   their depth writes did, 1.26 ms against 1.08
4. Stray cells lost under two draws in a pass. With a pass a run they
   win on S5, where each tile's pebbles leave its box a layer lower.
   Taken wherever a layer was an eighth full, they also took 92,512
   cells off S2's tree crowns, and S2 ran in 10.8 ms. The cells come off
   only before a layer that is at least half full
5. A box drew 12 triangles and the pipeline culled half. The three faces
   toward the view make 6. S5's 23,296 boxes gained 0.33 ms and S2's
   25,301 gained 0.2, about 1 ns a triangle an eye. S1 shaded a tenth
   more fragments over the faces, 16.6 M a frame against 15.1, and ran
   in 1.51 ms against 1.26. The cause is not known. S1 keeps its
   corners

The headset view after these steps, as in the section above:

| Scene | Frame rate | GPU p50 | CPU | GPU busy | GPU clock |
| --- | ---: | ---: | ---: | ---: | ---: |
| S1 | 90 Hz | 1.87 | 0.08 | 24% | 545 MHz |
| S5 | 90 Hz | 2.61 to 2.64 | 0.08 | 33% | 545 MHz |
| S2 | 90 Hz | 5.71 to 5.73 | 0.27 | 62% | 545 MHz |

**Variants that lost.**

1. Loops that end on a compare of the distance's bits, which a NaN also
   ends, ran S5 in 2.620 ms against 2.603 for trim 3 and 2.736 before it,
   and the mask arm on S1 in 2.188 against 2.109
2. Distance bands that drew each band's boxes that cross no other and
   then its boxes that do, in one pass, ran S2 in 8.0 to 8.2 ms at 1, 2,
   4, 8, and 16 bands
3. One sorted run with every marched box through the crossing fragment
   ran S2's mask arm in 4.95 ms and S5 in 3.45. The pass a run reaches
   4.9 on S2 and keeps S5's fragment small

**Outcomes.**

1. A frame's CPU time on S2 falls from 2.25 ms to 0.24, and to 0.08 on S1
   and S5. The earlier section's 6.3 ms predates the f32 sort
2. A frame that sorts takes S2 1.1 ms. A head at walking pace sorts about
   every 16th frame
3. A view from inside a box with live cells was wrong under face depth
   and no bench view showed it. B1's new scene covers it
4. The trims take 21% off S1, 20% off S5, and 16% off S2. The march's
   occupancy stays at 62% to 66%
5. S2 runs in 4.7 ms against 14.2 at the round's start, and its view
   holds 90 Hz at 5.7 ms. Every box now keeps its face's depth under a
   perspective view, but for a crossing box within 25 cm of the head
6. On Quest a pass of one draw costs less a box and more a pixel. A draw
   of 1024 boxes or more takes a pass a run. Each earlier loss that put
   a second draw in a pass needs this in mind: the sixteen bands, S5's
   slabs, and the first trial of stray cells
7. S5 runs in 2.07 ms against 3.17. Its far rays still skim a layer of
   its top cells, which waits for B6's LOD
8. S1 runs in 1.26 ms against 1.37. Its crates' crossing fragments cost
   0.18 ms more than their depth writes did

## Shading load, 2026-11-11

B3's shading load in the box raster's fragments, on the headset view.

- Device and method: as in Headset view. GPU times are the app's frame
  time at p50 in ms, at 545 MHz unless a row gives another clock
- The load so far: one sun with per-corner shadows read from a prefilled
  memo, the hemispheres under corner occlusion, Lambert and GGX, emission,
  and the tonemap. The bloom add is not in it. A smooth face reflects the
  sky alone, where the reference traces its mirror ray
- Image check: `voxrender-bench-desktop view-check`, on this Mac at 256 by
  256. It draws the view and the reference's image of it and counts the
  pixels that hit something opaque and have a channel off by over 8 of
  255

**Memo.** The contract casts a corner's shadow ray from a point 2^-10 of a
cell inside the face's edges. The research planned a memo keyed by face
with a bit a corner. The rays allow less: every face that shares a
lattice point casts a ray through the same cells from it, apart from the
cell beside the face that a ray crosses when it leaves past the corner on
both of the face's axes. `LitRows` holds one bit a lattice point. The
shader reads that cell from the tile's opaque cells. An axis the rays
stay still along takes a bit for either edge of a cell because such a ray
keeps to its face's side of the lattice plane.

| Scene | Corner samples | Differ from the reference |
| --- | ---: | ---: |
| S1 | 5784 | 0 |
| S5 | 10,004 | 0 |
| two placements | 2024 | 0 |
| S4 | 5196 | 10 |

S4's sun moves two cells up for each cell along z. Its rays cross two
lattice planes at once, and a ray's inset decides which it crosses first.
One bit cannot hold both orders. A tile's rows take 289 words a
light, against 1536 for a bit a corner of each lit face.

The fill casts each ray through the reference's walk on the CPU, which
crosses every placement for each ray. S1 and S5 fill in 1 to 3 s on this
Mac. A scene of over 64 placements draws without shadows, S2 among them.

**Image.**

| Scene | Opaque pixels | Off by over 8 | Mean difference of 255 |
| --- | ---: | ---: | ---: |
| cube | 13,794 | 0 | 0.005 |
| S1 | 53,296 | 7 | 0.022 |
| S5 | 31,818 | 100 | 0.324 |
| S4 | 31,125 | 176 | 0.161 |

**Times.**

| View | S1 | S5 | S2 |
| --- | ---: | ---: | ---: |
| Base color, sun, and hemispheres | 1.87 | 2.61 | 5.71 |
| The load, first cut | 3.79 | 5.37 | 10.3 at 640 MHz |
| The box hands over its tile's shading words | 3.29 | 5.18 | 9.5 at 640 MHz |

1. With the sun's term off the first cut ran S1 in 3.01 ms and S5 in
   4.27, and with the occlusion off in 3.53 and 4.94
2. A shaded fragment read the first word of its tile's materials and the
   tile's place among the tiles before the reads that depend on them. The
   box now carries both to the fragment

**Variants that lost.**

1. A shading pass. The boxes wrote each pixel's hit to an Rg32Uint
   target, and one pass over both eyes shaded the hits. S1 ran in 5.19 ms
   against 3.79 and S5 in 6.12 against 5.37. S2 ran in 9.2 against 10.3.
   With the shading off, the hits and the last pass alone took S1 2.48 ms
   and S5 3.5, against 1.87 and 2.61 for the plain view. The pass's
   shading took 2.6 to 2.7 ms on both scenes
2. Occlusion and shadow bits read a row at a time: three rows for a face
   across x or y in place of eight cells, and two rows in place of four
   corners. S1 ran in 3.21 ms against 3.29, and S5 in 5.6 against 5.18
3. A read of each field of a placement in place of the whole record ran
   S1 in 3.96 ms against 3.79

**Outcomes.**

1. The shaded view matches the reference's image to 0.01% of S1's pixels
   and 0.3% of S5's
2. One bit a lattice point gives the reference's corner shadows where the
   sun's direction holds no small whole ratio between two components. A
   sun that does needs a plane for each order its rays cross lattice
   planes in, or a nudge of its direction in the contract
3. S1 meets B3's 3.5 ms line at 3.29 ms, before the bloom add. S5 takes
   5.18 ms. All three views hold 90 Hz but S2 at 640 MHz, which holds 89
4. A shaded pixel costs S5 about three times what it costs S1. S5's
   pixels each land on another voxel, and its tiles hold 12 MB of words.
   The same shading in a pass of its own cost S5 as much, so the cost
   follows the reads and not the march around them
5. The fill needs the GPU before S2 can cast shadows or a caster can
   move. That is B5


## Shading load, instructions and reads, 2026-11-11

What a shaded fragment costs on Quest, and the cuts that followed.

- Device, method, and image check: as in Shading load. Times are the
  view's GPU frame time at p50 in ms at 545 MHz. The headset rests off
  the face. Its pose moves a time by a few percent between sittings, so a
  row's times come from one sitting
- Counters: `ovrgpuprofiler` over 10 s of a view, less its counts over
  the cube scene's view, which holds the compositor's share
- Driver statistics: the Quest app's pipeline probe,
  `debug.voxrenderbench.statistics`

**Counters before the cuts.**

| Counter | S1 | S5 |
| --- | ---: | ---: |
| Fragments a frame | 3.95 M | 2.89 M |
| Instructions a fragment | 413 | 650 |
| Buffer loads a fragment | 9.4 | 14.5 |
| Shaders stalled | 2.2% | 8.3% |
| ALU capacity in use | 69% | 48% |
| Stalled on system memory | 0.02% | 0.53% |
| Buffer bytes read from memory a second | 6.7 MB | 1.03 GB |
| GPU ms | 3.27 | 5.27 |

A count of shades a covered pixel on this Mac, through the first view at
1680 by 1760: S1 1.18, S5 1.00, S2 1.43. With the solid boxes drawn after
the marched ones: 1.11, 1.08, 1.25.

**Cuts.**

| Step | S1 | S5 | S2 |
| --- | ---: | ---: | ---: |
| Start | 3.27 | 5.20 | 9.5 at 640 MHz |
| A record a surface cell | 2.41 | 4.10 | 7.41 |
| A cell's entry leads to its material in one read | 2.36 | 3.94 | 7.22 |
| A vertex hands its fragments the eye's ray | 2.14 | 3.91 | 7.10 |
| A tile's cells run by y first | 2.12 | 3.76 | 7.1 |
| The bloom add | 2.24 | 3.89 | 7.31 |

1. A record a surface cell. The fragment took its corners' occlusion from
   eight opaque cells and its corners' light from four lattice bits and a
   side cell. A tile's words now hold two occlusion words for each
   surface cell, and `LitCorners` a word of lit corners for each surface
   cell of each placement. The fragment finds its cell's record by a
   count of bits. S5's fragment fell to 433 instructions and 7.3 loads
2. The fill now casts each corner's ray where the sun's direction lets a
   ray cross two lattice planes at once inside the grid. S4's view fell
   from 176 pixels off to 74, with a mean difference of 0.095. Every
   other image stayed as it was
3. Materials. A cell read its entry among its tile's materials, then the
   material's id, then the material. A tile's materials now follow one
   another in the view's materials, so the entry leads there in one read
4. The eye's ray. A fragment turned its ray to the world through three
   axes it read. A vertex now turns it, and the fragment reads one axis
5. Cell order. A cell's index took x first, which spread a floor's layer
   over every sixteenth word of its tile
6. The bloom add ends B3's load. A fragment samples a texture a quarter
   of the target's size at its pixel and adds it before the tonemap.
   Nothing fills the texture yet. The statistics and the parts below
   predate it. With it `front` holds 604 instructions in 10 registers

**Driver statistics.** A stage's static counts at the last step. A
register holds one vec4.

| Fragment stage | Instructions | Reads | Registers | Fiber occupancy |
| --- | ---: | ---: | ---: | ---: |
| `front` | 582 | 4 | 9 | 62% |
| `solid` | 467 | 4 | 7 | 75% |
| `crossed` | 1035 | 12 | 17 | 62% |
| `inside` | 679 | 2 | 10 | 50% |
| `exact` | 686 | 5 | 10 | 50% |

With shading that writes the cell alone, `front` holds 155 instructions
in 5 registers at 100% and `solid` 48 in 3. Across the variants below,
occupancy read 100% at 5 registers and under, 75% at 7 and 8, 62% at 9,
and 50% at 10. `crossed` read 75% at 16 registers.

**S5's fragment, a part at a time.** Each row removes one part of the
shading at the last step. The view takes 3.78 ms.

| Shading | ms |
| --- | ---: |
| The cell alone | 2.13 |
| No material reads | 3.40 |
| No sun | 3.19 |
| No hemispheres | 3.31 |
| No tonemap | 3.60 |

Before the last three cuts the view took 4.01 ms. With constant
occlusion and light in place of the surface records it took 3.38, and
with constant axes in place of the placement's 3.97.

**S5's shading by distance.** The cell alone past a distance, before the
last two cuts. The view takes 4.03 ms and 2.19 with the cell alone.

| The cell alone past | ms |
| --- | ---: |
| 2 m | 2.27 |
| 4 m | 2.95 |
| 8 m | 3.28 |
| 16 m | 3.64 |

**Variants that lost or tied.**

1. Shading after the march's loop in place of inside it: S5 5.20 ms
   against 5.20
2. The lighting's dot products as picks along the grid's axes, with the
   sun's direction in the placement's record: S1 2.33 ms against 2.39, S5
   4.45 against 4.2, S2 7.6 against 7.4. `front` rose from 9 registers to
   10
3. The geometry's scalars before the material reads: `front` fell to 8
   registers and rose from 606 instructions to 667. S5 ran in 4.20 ms
   against 4.09 and S1 in 2.47 against 2.39
4. The march's setup only where the ray's first cell is empty: S5 4.05 ms
   against 4.04
5. A march that carries its last face and distance out of the loop in
   place of through it, three forms: `front` at 8 registers, S5 within 1%
6. Two material reads in place of three, with the reflectance worked out
   in the fragment: `front` rose from 595 instructions to 614
7. Color in 16-bit floats, read through the probe alone: `front` fell
   from 9 registers to 8 and rose by 52 instructions. wgpu reports no
   16-bit floats on Quest
8. A cell's material entry in its surface record, with made-up values:
   S5 3.84 ms against 4.05. The materials' step above took the simpler
   layout

**Outcomes.**

1. A shaded fragment on Quest computes more than it waits. The cuts that
   won removed instructions and reads that depend on other reads. The
   register count moved times less than the instruction count did
2. Under B3's whole load S1 takes 2.24 ms against the 3.5 ms line and
   S5 3.89. S2 takes 7.31 ms at 545 MHz, where it took 9.5 at 640 without
   the bloom add
3. Past 8 m, S5's floor holds about a fifth of the view's pixels and
   takes 41% of its shading time. Each pixel there lands in another cell
   and reads lines no other pixel shares. A record a face in place of a
   cell would shrink those reads, and B6's LOD would remove them
4. With the cell alone S5's view takes 2.13 ms of the 3.76 it took
   before the bloom add. Its top layer is 85% full, so most of its rays
   hit the cell they enter by
5. S2 shades 1.43 times a pixel. Its solid boxes draw before its marched
   ones and shade under them

## Shadow fill on the GPU, 2026-11-11

The view's corner shadows, filled by a compute pass in place of the
reference's walk on the CPU.

- Device, method, and image check: as in Shading load
- Fill check: `voxrender-bench-desktop lit-check`, on this Mac. It fills
  a scene's lit corners on the GPU and again on the CPU, and counts the
  corners that differ. Every live cell counts as opaque
- The fill: `LitFill`. An invocation takes one surface cell. For each of
  the cell's faces toward the sun with no live cell before it, it casts
  the contract's ray from each corner through voxrender-wgpu's integer
  walk. A ray walks the placements whose box, seen along the light,
  covers some of its tile's and reaches as far toward the light

**Fill.**

| Scene | Surface cells | Lit corners | Differ from the CPU's |
| --- | ---: | ---: | ---: |
| cube | 8 | 48 | 0 |
| l-shape | 54 | 184 | 0 |
| two placements | 48 | 240 | 0 |
| precision shadows, sparse | 1406 | 3602 | 0 |
| precision shadows, stairs | 720 | 2496 | 0 |
| S1 | 182,466 | 107,743 | 15 |
| S5 | 2,110,883 | 3,771,285 | 0 |
| S4 | 721,598 | 1,199,271 | 2348 |

S1's and S4's rays cross other placements' grids. The GPU carries a
ray's start to another grid in f32, as B1's walks do, and the CPU's fill
in f64.

**Image.**

| Scene | Opaque pixels | Off by over 8 | Mean difference of 255 |
| --- | ---: | ---: | ---: |
| cube | 13,794 | 0 | 0.005 |
| S1 | 53,296 | 7 | 0.022 |
| S5 | 31,818 | 100 | 0.327 |
| S4 | 31,125 | 67 | 0.089 |
| S2 | 62,236 | 17 | 0.046 |

**Quest.** The view's GPU frame time at p50 in ms at 545 MHz: S1 2.24, S5
3.97, S2 7.08. S2 took 7.31 without its shadows. The view's first frame
comes about 2 s after the app starts, on each scene.

**Outcomes.**

1. The GPU's fill gives the CPU's corners on S5 and the small scenes. S2's
   view matches the reference's image on all but 17 pixels
2. S2 casts its shadows on Quest in 7.08 ms, 0.2 ms under its time
   without them. A face with no lit corner skips the sun's term
3. The fill runs once, as the view is built. A caster that moves needs
   its tiles and the tiles it shadows filled again, which B5 times

## Trial models, 2026-11-11

The box view over models an agent built from prompts: the 35 Voxel Json
documents of the `fable-5-2-xhigh` run of voxel-creations' prompt trials.
A model holds 2693 to 4.1 million voxels of 0.5 mm to 2 m, and the 35 hold
16.7 million.

- Devices: this Mac for the image check, and Quest 3 as in Headset view
- Scene: `model_scene`. A model's objects stand at their nodes' placements
  under vxl's studio rig, seen from vxl's hero view
- Image check: `voxrender-bench-desktop view-check <model>` at 256 by 256
- Quest: the Models steps in `voxrender-bench-quest`'s README, on a tour
  of 20 s a model. A model a meter across sits on its table 1.1 m before
  the headset. The GPU time is the app's frame time at p50 in ms
  over the windows of 600 frames within a model's stay, at 545 MHz
- Load: the ms on Quest from a model's document to its view, on a thread
  beside the frames

| Model | Voxels | Opaque pixels | Off by over 8 | Mean difference of 255 | Load, ms | GPU p50, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| bridge/bridge | 2,215,101 | 11,562 | 3,106 | 8.31 | 3,183 | 0.77 |
| candelabra/candelabra | 113,699 | 5,611 | 1,703 | 5.07 | 735 | 0.57 |
| cart/cart | 29,896 | 14,914 | 962 | 2.69 | 518 | 0.58 |
| chair/chair | 145,858 | 11,706 | 486 | 1.60 | 678 | 0.53 |
| chess-set/chess-set | 4,148,552 | 15,752 | 2,386 | 2.07 | 3,610 | 0.91 |
| chest/chest | 191,641 | 21,827 | 4,536 | 3.89 | 680 | 0.82 |
| city/city | 882,493 | 17,394 | 1,707 | 1.55 | 1,470 | 1.06 |
| cottage/mushroom-cottage | 630,474 | 14,883 | 1,507 | 2.26 | 1,096 | 0.86 |
| crane/crane | 69,084 | 5,256 | 664 | 2.83 | 595 | 0.61 |
| dollhouse/dollhouse | 689,035 | 20,779 | 517 | 1.53 | 1,246 | 1.36 |
| dragon/dragon | 880,077 | 12,351 | 3,598 | 4.31 | 1,340 | 1.09 |
| dungeon-kit/corner | 25,600 | 29,306 | 11 | 0.48 | 550 | 0.52 |
| dungeon-kit/doorway | 12,480 | 19,302 | 6 | 0.17 | 530 | 0.47 |
| dungeon-kit/floor | 4,096 | 18,378 | 2 | 0.02 | 533 | 0.34 |
| dungeon-kit/kit | 58,560 | 10,174 | 3 | 0.29 | 580 | 0.40 |
| dungeon-kit/room | 58,560 | 25,754 | 20 | 0.30 | 560 | 0.55 |
| dungeon-kit/wall | 16,384 | 20,722 | 7 | 0.24 | 544 | 0.42 |
| fish-tank/fish-tank | 531,684 | 18,339 | 14,121 | 59.27 | 1,525 | 0.68 |
| guitar/guitar | 279,799 | 6,498 | 779 | 1.84 | 853 | 0.56 |
| knight/knight | 2,693 | 14,998 | 10 | 0.06 | 538 | 0.56 |
| lantern/lantern | 49,036 | 10,508 | 5,532 | 23.46 | 580 | 0.65 |
| living-room/living-room | 373,095 | 29,255 | 623 | 1.30 | 876 | 1.20 |
| log-cabin/log-cabin | 1,277,584 | 15,545 | 70 | 0.50 | 1,698 | 1.21 |
| pirate-ship/gun-deck | 638,612 | 24,087 | 1,044 | 2.21 | 1,187 | 1.37 |
| pocket-watch/pocket-watch | 81,882 | 5,365 | 2,592 | 16.67 | 603 | 0.60 |
| potion/potion | 23,800 | 9,278 | 8,066 | 82.76 | 559 | 0.57 |
| ramen-stand/ramen-stand | 778,898 | 18,860 | 3,776 | 4.27 | 1,350 | 1.16 |
| robot/robot | 23,601 | 11,886 | 700 | 1.31 | 550 | 0.55 |
| spaceship/bridge | 218,965 | 28,748 | 4,719 | 17.11 | 697 | 0.76 |
| sword/sword | 9,988 | 2,013 | 544 | 7.43 | 542 | 0.34 |
| tree/oak-tree | 955,675 | 11,000 | 33 | 1.06 | 1,425 | 1.09 |
| valley/valley | 240,332 | 20,742 | 526 | 1.67 | 1,045 | 1.81 |
| village/village | 526,157 | 15,834 | 75 | 0.76 | 1,028 | 1.10 |
| well/well | 192,275 | 14,691 | 633 | 2.23 | 755 | 0.71 |
| wizard-tower/wizard-tower | 356,340 | 10,241 | 186 | 1.76 | 853 | 0.79 |

**Outcomes.**

1. Every model loads and holds 90 Hz on its table. The GPU takes 0.34 to
   1.81 ms a frame. A larger model drops 1 to 5 frames in the second it
   lands
2. The eight models with no metal, smooth, glass, or glowing material draw
   as the reference does. Under 0.1% of the pixels differ on the dungeon
   kit's six and the knight, and 0.3% on the oak
3. Glass draws opaque. The potion differs on 87% of its pixels, the fish
   tank on 77%, and the lantern on 53%. Each hides what its glass holds
4. The other 24 models hold metal, smooth, glass, or glowing materials and
   differ on 0.5% to 48% of their pixels. The run does not split a model's
   difference by cause
5. A load takes 0.5 s for the smallest models and 3.6 s for the chess
   set's 4.1 million voxels

## Records by row, 2026-11-12

The words a shaded fragment reads of its tile, cut from six to three.

- Device, method, image check, and driver statistics: as in Shading load,
  instructions and reads. Times are the view's GPU frame time at p50 in ms
  at 545 MHz. Each row's times come from sittings that alternate its build
  with the one before the change
- Every layout is a whole build whose image `view-check` compares with the
  reference's on this Mac

**Layouts.** The words count what a fragment reads of its tile, apart
from its materials' values.

| Layout | Words | Loads | S1 | S5 | S2 | S4 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before | 6 | 6 | 2.21 | 3.95 | 7.06 | 3.28 |
| Groups | 6 | 6 | 2.19 | 3.73 | 6.94 | |
| Groups in one load | 9 | 3 | 2.26 | 3.68 | 7.07 | 3.29 |
| Rows | 4 | 4 | 2.17 | 3.62 | 6.87 | 3.21 |
| Rows, with the material in the lit word | 3 | 3 | 2.16 | 3.55 | 6.70 | 3.11 |

1. Before. A fragment read its cell's bit in the march, the cell's entry
   among the tile's materials, a surface word and a count for the cell's
   place among the tile's surface cells, an occlusion word, and a word of
   lit corners. Each sat in words of its kind
2. Groups. Each 32 cells' bits, surface bits, and count sit in four words
   in a row. A surface cell's two record words hold its occlusion and its
   material
3. Groups in one load. The march loads a group's four words at once and
   hands them to the shading. Two cells' records fill four words
4. Rows. A word holds the bits of a row of 16 cells along z under the
   count of the tile's record cells before the row. A record cell is a
   live cell of a row that holds a surface cell, so a count of the row's
   bits gives a cell's place with no surface bits. The march's load
   then gives the place
5. The material in the lit word. A lit word's high 8 bits hold the cell's
   place among its tile's materials, which the view writes before the
   fill. A fragment then reads one occlusion word

**Driver statistics.** A fragment stage's instructions before and after.
Each stage's registers and occupancy stayed as they were.

| Fragment stage | Before | After |
| --- | ---: | ---: |
| `front` | 604 | 556 |
| `solid` | 493 | 457 |
| `crossed` | 1056 | 1034 |
| `inside` | 700 | 639 |
| `exact` | 696 | 631 |

**Record cells.** A row's live cells under the surface take records too.
The record cells for each surface cell, with every live cell opaque:

| Scene or model | Tiles | Surface cells | Record cells | For each surface cell |
| --- | ---: | ---: | ---: | ---: |
| S1 | 372 | 166,354 | 181,086 | 1.09 |
| S2 | 777 | 246,296 | 290,061 | 1.18 |
| S4 | 1286 | 352,903 | 358,049 | 1.01 |
| S5 | 4096 | 2,110,883 | 2,917,021 | 1.38 |
| valley | 807 | 240,323 | 240,332 | 1.00 |
| chess set | 1239 | 574,068 | 938,024 | 1.63 |
| dragon | 404 | 101,166 | 257,357 | 2.54 |
| city | 624 | 187,786 | 563,837 | 3.00 |
| log cabin | 588 | 156,116 | 531,104 | 3.40 |
| oak tree | 521 | 86,826 | 369,675 | 4.26 |

A record cell takes 8 bytes of its object's words and 4 of each
placement's lit words. Rows along the best axis for each tile would take
1.00 to 3.32 record cells for each surface cell. The view keeps z.

**Probes that misled.** Three probes worked out a cell's place from its
index alone and read real words there. S5's view ran in 3.30 to 3.38 ms
under them, against 3.62 for the layout they stood for. The made-up place
lands on cells under the floor's top layer, whose faces the sun does not
reach. A face with no lit corner skips the sun's term. A probe has to
read what the fragment branches on from the cell it shades.

**Hidden faces.** Four pixels of S5's 1680 by 1760 view hit a face that
looks into an opaque cell, where a ray slips between two boxes' faces. A
record held zeros for such a face, and under the row layout those pixels
drew black. A hidden face now holds open corners, and the pixels draw
their material under the sky. S5's image then differs from the
reference's on 99 pixels of 31,818, from 100.

**Outcomes.**

1. S5 takes 3.55 ms against the 3.5 ms line, from 3.95. S2 takes 6.70 from
   7.06, S4 3.11 from 3.28, and S1 2.16 from 2.21
2. Each word a fragment stopped reading of its tile gave S5 0.05 to
   0.1 ms. A word beside the one the march had just read was among them.
   Nine
   words in three loads ran as six words in six loads did
3. The two words left are a cell's occlusion, which its object holds, and
   its lit corners, which each placement holds. One word for both would
   copy the occlusion to each placement, at 12 bytes a placed record
   cell. S2 holds 18.9 million of them
4. B6's LOD remains for the floor past 8 m

## Overdraw, 2026-11-12

Four ways to keep a solid box's fragments from shading under a marched
box's hit. None stays.

- Device, method, and image check: as in Records by row. Times are the
  view's GPU frame time at p50 in ms at 545 MHz, in sittings that
  alternate a build with the kept one
- Shades a covered pixel: on this Mac, through the first view at 1680 by
  1760. A build whose fragments each add 1 of 255 to a black target gives
  the count

**Shades a covered pixel.**

| Order | S1 | S5 | S2 | S4 |
| --- | ---: | ---: | ---: | ---: |
| Kept: the solid boxes, then the marched ones | 1.21 | 1.03 | 1.47 | 1.40 |
| A depth pass of the solid boxes | 1.03 | 1.03 | 1.18 | 1.03 |
| Four bands of distance | 1.15 | 1.03 | 1.46 | 1.34 |
| One run, nearest first | 1.13 | 1.10 | 1.30 | 1.03 |

**Quest.**

| Order | S1 | S5 | S2 | S4 |
| --- | ---: | ---: | ---: | ---: |
| Kept | 2.16 | 3.54 | 6.74 | 3.14 |
| A depth pass of the solid boxes | 2.16 | 4.02 | 6.53 | 3.04 |
| The depth pass, with vertices that carry a position alone | 2.16 | 4.02 | 6.52 | 3.02 |
| Four bands of distance | 2.13 | 3.68 | 6.80 | 3.18 |
| One run, nearest first | 2.36 | 3.88 | 6.57 | 2.89 |
| One run, with a way out for a solid box | 2.27 | 4.42 | 6.61 | 2.95 |

1. A depth pass. The solid boxes draw their depth and no color, then the
   marched boxes draw, then the solid boxes shade where their depth still
   holds. S5's 19,200 solid boxes cost 0.48 ms to draw a second time with
   their varyings or without. S5 had no shade to save
2. Four bands. The marched boxes that cross no box split into four bands
   by distance. A solid box draws in the band whose marched boxes start no
   farther than it lies, ahead of them. S2's marched boxes hide solid
   boxes of their band, and each band adds two passes
3. One run. The solid boxes and those marched boxes draw in one run,
   nearest first, through the march's fragment, which hits a solid box's
   first cell. A solid box's fragment then runs the march's 556
   instructions at 50% occupancy, where `solid` holds 457 at 75%. A stray
   cell's box also sorts behind the wider box of the layer under it
4. A way out. `front` shades a solid box before the march's setup. The
   stage then holds the shading twice

**Outcomes.**

1. The order stays. S1 shades 1.21 times a covered pixel, S2 1.47, and S4
   1.40
2. A second draw of a box costs Quest about 25 ns. A depth pass pays for a
   scene whose solid boxes hide under marched hits, S2 and S4 here, and
   costs one whose boxes are many and whose solid pixels show
3. No sort by a box's distance orders two boxes of unlike size that
   overlap on screen

## Shadow fill as casters move, 2026-11-12

What the view's fill of corner shadows would cost a frame if a placement
moved.

- Device: Quest 3, as in Headset view
- Fill time: the wall time of `LitFill::fill` and the wait for its
  dispatches, as the view is built and before the session draws. A probe
  logged it and is not checked in
- Reach: for each placement, the placed tiles of other placements whose
  list of casters holds it, and the tiles it holds, counted on this Mac
  by a probe that is not checked in

**The whole fill on Quest.**

| Scene | Record cells | ms | ns a cell |
| --- | ---: | ---: | ---: |
| S1 | 199,006 | 12.2 | 61 |
| S4 | 739,110 | 50.5 | 68 |
| S2 | 18,921,736 | 769 | 41 |
| S5 | 2,917,037 | 40.2 | 14 |

**A placement's reach.** The median placement of each scene, and the one
with the most.

| Scene | Placements | Shadows, tiles | Shadows, cells | Holds, tiles | Holds, cells |
| --- | ---: | ---: | ---: | ---: | ---: |
| S1, median | 8 | 29 | 20,160 | 8 | 8,952 |
| S1, most | | 140 | 81,830 | 248 | 117,160 |
| S4, median | 24 | 92 | 28,645 | 47 | 23,939 |
| S4, most | | 1237 | 478,274 | 1024 | 250,000 |
| S2, median | 1025 | 35 | 24,845 | 31 | 20,485 |
| S2, most | | 24,650 | 18,744,144 | 625 | 160,000 |

**Outcomes.**

1. A placement that moves changes the light on the tiles it holds, on the
   tiles whose casters held it before the move, and on those whose
   casters hold it after
2. The median placement's own tiles and the tiles it shadows hold 29,000
   cells on S1, 45,000 on S2, and 53,000 on S4. At each scene's rate
   their fill takes 1.8 ms, 1.9 ms, and 3.6 ms on Quest, for one
   placement that moves and before the tiles it comes to shadow
3. B5's line for the shadow memo is 1.0 ms a frame. A fill of whole
   tiles does not fit it for one mover. B5 needs a finer rule for what a
   move changes, or another shadow for movers

## A crossing box that holds the eye, 2026-11-12

The last fragments that wrote their hits' depth, on a view from inside a
bush.

- Device, method, and image check: as in Records by row
- View: B1's inside a bush, S4's garden from an empty cell inside a bush.
  Its sort deals 16 marched boxes near the head that cross no box, 7 that
  cross one, 1177 and 47 farther ones, and 1098 solid boxes

**Before.** A marched box within 25 cm of the head drew its back faces,
because an eye can come to stand inside it before the next sort. One that
crossed another placement's box wrote its hits' depth through `exact`: a
farther box that crosses it draws a front face nearer than its back
face, and only a hit's depth put its hit ahead of that face. A fragment
that writes its depth runs before its depth test, so each of the 7 boxes
marched every pixel its back faces covered.

**After.** Such a box draws in two runs:

1. Its front faces draw through `crossed` with the farther boxes'. An eye
   outside the box sees them
2. Its back faces draw first, through `held`, at the nearest depth. The
   vertex stage draws them only for an eye within 2 cm of the box. The
   fragment's ray starts at the eye, or where it enters the box, and
   steps through the box's tile and through each box that shares space
   with it. Its first hit is the pixel's, so the nearest depth is its
   to take. Every later fragment of the pixel fails its depth test before
   it runs

`held` shades 739,200 of the view's 2,956,800 pixels on this Mac.

| Build | Inside a bush, ms | GPU clock | S1 | S5 | S2 | S4 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before | 8.36 to 8.44 | 640 MHz | 2.16 | 3.54 | 6.74 | 3.14 |
| The 7 boxes through `inside`, which no crossing box may use | 5.72 to 5.87 | 545 MHz | | | | |
| After | 5.59 to 6.38 | 545 MHz | 2.17 | 3.58 | 6.74 | 3.15 |

The image check passes on every bench scene as before. The inside view
differs from the reference on no pixel, before and after.

**Outcomes.**

1. The view takes 5.6 to 6.4 ms at 545 MHz where it took 8.4 at 640. No
   fragment of the view writes its depth
2. An eye within 2 cm of a box and outside it starts its ray where it
   enters the box and takes the nearest depth all the same. A hit in
   another box within those 2 cm would lose the pixel

## The crossing test as placements move, 2026-11-12

What the test for boxes that share space would cost a frame if placements
moved.

- Device: this Mac's CPU, one thread
- Test: `PlacedBox::crossers` over a scene's boxes, timed by a probe that
  is not checked in. The test sorts the boxes along x and compares those
  whose spans meet

| Scene | Marched boxes | Solid boxes | That cross | Crossers | ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| S1 | 45 | 381 | 13 | 22 | 0.03 |
| S4 | 1247 | 1098 | 54 | 92 | 0.25 |
| S5 | 4096 | 19,200 | 0 | 0 | 1.26 |
| S2 | 21,604 | 4721 | 6155 | 14,255 | 13.70 |

S2's median placement holds 30 marched boxes, and 2 boxes of other
placements cross it. S4's holds 28, and 8 cross it.

**Outcomes.**

1. A placement that moves changes the crossers of its boxes and of the
   boxes that crossed it before the move or cross it after
2. A scene of S1's size tests whole in 0.03 ms, so S6's view can test
   every box each frame. A scene of S2's size needs the test for the
   movers' boxes alone, about a thousandth of its 13.7 ms a mover
3. The view holds no moving placement yet. S6 brings the test into a
   frame, with the lit words of the shadow fill section above

## A pass a run for every draw, 2026-11-12

Why S1 shaded a tenth more fragments over three faces a box than over
its corners, and what the answer changed.

- Device, method, and image check: as in Records by row. A model's times
  come from the gallery, as in Trial models, with the model held for 24 s
- Counters: `ovrgpuprofiler` over 10 s of S1's view

A draw of under 1024 boxes drew every run in one pass, over its boxes'
corners. From 1024 boxes up each run took a pass of its own, and a run of
front faces drew three faces a box. The plain ids set that line: S1's 426
boxes ran 10% faster in one pass, and 19% slower over three faces.

**S1 under the shaded view.**

| Passes | Faces | ms | Fragments shaded a second |
| --- | --- | ---: | ---: |
| One | Corners | 2.17 | 1.078 G |
| One | Three faces | 2.08 | 1.074 G |
| A pass a run | Corners | 2.03 | 1.075 G |
| A pass a run | Three faces | 2.04 | 1.075 G |

The counts hold the compositor's fragments too.

**Models.**

| Model | Boxes | One pass, corners | One pass, three faces | A pass a run, corners | A pass a run, three faces |
| --- | ---: | ---: | ---: | ---: | ---: |
| dungeon kit floor | 4 | 0.33 | 0.33 | 0.33 | 0.33 |
| knight | 4 | 0.53 | | | 0.51 |
| sword | 37 | 0.34 | | | 0.30 |
| valley | 876 | 1.64 | 1.64 | 1.11 | 1.11 |
| dollhouse | 904 | 1.25 | 1.25 | 0.93 | 0.92 |
| chess set | 1579 | | | | 0.87 |

**The gallery.** A tour of 20 s a model, as in Trial models, against that
section's times. The times also hold the cut of Records by row.

| Model | Trial models | Now |
| --- | ---: | ---: |
| valley | 1.81 | 1.13 |
| pirate ship gun deck | 1.37 | 1.01 |
| dollhouse | 1.36 | 0.95 |
| log cabin | 1.21 | 0.82 |
| living room | 1.20 | 0.91 |
| chess set | 0.91 | 0.87 |
| knight | 0.56 | 0.52 |
| dungeon kit floor | 0.34 | 0.34 |

The 35 models take 0.31 to 1.13 ms, from 0.34 to 1.81. Each loads and
holds 90 Hz. The smallest load in 0.4 s, from 0.5, with fewer pipelines
to build.

**Outcomes.**

1. Under the shaded view S1 shades as many fragments over three faces as
   over corners. The tenth does not show
2. A pass a run suits every draw. Valley draws in 1.11 ms where it took
   1.64, the dollhouse in 0.93 from 1.25, and S1 in 2.04 from 2.17. The
   draws of 4 boxes hold their time. The faces change nothing a model
   shows
3. `BoxDraw` drops its line at 1024 boxes. Every run takes a pass of its
   own, and a run of front faces draws three faces a box
4. B1's float flips on the box raster move by up to 5 pixels a scene
   under three faces, within its line

## S9.4 rungs 6 and 9, 2026-11-12

The ladder's decision on the compute walk, and the floor of a compute
launch by its workgroups.

- Device and method: as in B2 re-baseline. A launch kernel runs the
  hoisted loop with no step over both eyes at 1680 by 1760. Times are
  p10s in ms at 545 MHz, alike over two windows
- Kernels: `b2-times` with `launch` for its kernels' text

**The launch by its workgroups.**

| Launch | Workgroups | Quest ms | ns a workgroup | Mac ms |
| --- | ---: | ---: | ---: | ---: |
| Compute, 4x4 groups | 369,600 | 11.390 | 31 | 0.399 |
| Compute, 8x8 groups | 92,400 | 2.547 | 28 | 0.105 |
| Compute, 16x8 groups | 46,200 | 1.275 | 28 | 0.054 |
| Compute, 16x16 groups | 23,100 | 0.639 | 28 | 0.029 |
| Fragment | | 0.249 | | 0.034 |

At 8x8 groups the launch takes 2.547 ms with no step and 2.553 with 4.

**Rung 6.** The ladder reads the compute walk's rate on S1 against 0.15,
0.25, and 0.5 Grays/s. The rates so far, on Quest:

| Arm | S1 | S5 |
| --- | ---: | ---: |
| Tree walk, after rung 3 | 0.096 | 0.382 |
| Ray query, float march over 16^3 bricks | 0.157 | 0.306 |
| Box raster, ids | 4.31 | 1.86 |
| Box raster, the shaded view | 2.90 | 1.66 |

The shaded view's rate is its 5.9 M pixels over its frame time, 2.04 ms on
S1 and 3.57 on S5.

**Outcomes.**

1. A compute launch on Quest costs 28 ns a workgroup, whatever the
   group holds. Groups of 16x16 take a pass over both eyes from 2.55 ms
   to 0.64. A fragment pass takes 0.25
2. Rung 6 takes its second case for the compute walk: its tuning stops.
   Rungs 4 and 5 expect 1.2x to 1.5x and a few percent a trim, and the
   walk would need 45x to meet the box raster. The profile of the walk
   after rung 3 and the tiles of pixels that walk together do not run
   because no frame holds a compute walk
3. The box raster's march passes rung 6's third case, 0.5 Grays/s on S1
   and 1.0 on S5. It is the front end S9 hands on
4. A compute walk still fills the corner shadows as a view is built.
   B7's study of glass can weigh a compute walk at 16x16 groups, 0.64 ms
   before its first step, against a fragment pass

## S9.4 rung 8, the ray query over triangles, 2026-11-12

The ray tracing unit's rate with triangles in place of bricks that a
shader marches.

- Device and method: as in B2 re-baseline. Times are p10s in ms over both
  eyes at 1680 by 1760. One Quest window ran at 640 MHz for 96% of its
  time
- The arm: `RayQueryTrace::triangles`. Each object's BLAS holds its
  greedy quads as two triangles each, the quads the raster of S9.3 draws.
  A ray's first hit comes from the unit, and the shader takes the cell
  from the hit's point and its quad's face
- Kernels: `b2-times` with `ray query` for its kernels' text

| Arm | Quest S1 | Quest S5 | Mac S1 | Mac S5 |
| --- | ---: | ---: | ---: | ---: |
| Integer march, 4^3 bricks | 66.463 | 41.902 | 7.807 | 7.426 |
| Integer march, 16^3 bricks | 60.271 | 26.869 | 7.305 | 3.756 |
| Float march, 4^3 bricks | 41.508 | 28.148 | 5.952 | 5.950 |
| Float march, 16^3 bricks | 37.681 | 19.456 | 5.328 | 3.095 |
| Triangles | 7.138 | 14.874 | 1.699 | 1.548 |

B1 passes on both devices. On Quest the triangles flip 131 of S1's 131,072
pixels and 710 of S5's, where the float march over 16^3 bricks flips 130
and 715.

**Outcomes.**

1. Triangles trace S1 at 0.83 Grays/s on Quest, 5.3 times the best march,
   and S5 at 0.40, 1.3 times. The ladder's line for the arm is 0.3 on S5
2. The box raster traces the primary rays at 4.31 and 1.86, so the ray
   query stays off them. It is the arm at hand for a second ray: a
   reflection, a mover's shadow, or a ray through glass
3. Past the launch's floor a ray costs 0.84 ns on S1 and 2.15 on S5.
   These rays are a view's, which run alike from pixel to pixel. A
   second ray's cost is not measured
4. The rung meant to find what fills the march's 2.7 KB of scratch. The
   triangles run no march, and the scratch stays unread

## S9.5 start bounds, 2026-11-12

A start bound's best case on the box raster.

- Device and method: as in Records by row
- A start bound told a compute march where a ray could start. The box
  raster starts a ray on its box's face, and a bound can only spare a
  march that finds no hit in its box
- Test: a probe that is not checked in. A `front` fragment reads a prior
  frame's depth at its pixel and discards ahead of its march when its box
  ends before that depth. The headset rests still, so the prior depth
  needs no reprojection and spares every such march. The second eye, the
  crossed halves, and a head that moves can spare no more

| Build | S1 | S5 | S2 | S4 |
| --- | ---: | ---: | ---: | ---: |
| No bound | 2.04 | 3.59 | 6.78 | 3.19 |
| The read alone, of a prior depth that holds nothing | 2.08 | 3.74 | 7.06 | 3.30 |
| The bound | 2.06 | 3.83 | 6.97 | 3.31 |

**Outcomes.**

1. The read of the prior depth costs 0.04 to 0.28 ms. The marches it
   spares give back 0.09 ms on S2 and nothing on S1, S4, and S5
2. Start bounds drop. A box's face is already the bound a march needs

## S9.6 lossy cuts, and a box's cost, 2026-11-12

The cut that fits the box raster is fewer pixels. Its test also split a
frame's time into a part for its boxes and a part for its pixels.

- Device, method, and image check: as in Records by row
- Scale: `debug.voxrenderbench.scale`, the part of the eyes' recommended
  size the app draws along each side

**The view by its scale.**

| Scale | Each eye | Pixels | S1 | S5 | S2 | S4 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 1680 by 1760 | 5.91 M | 2.04 | 3.58 | 6.78 | 3.17 |
| 0.8 | 1344 by 1408 | 3.78 M | 1.45 | 2.83 | 5.02 | 2.26 |
| 0.5 | 840 by 880 | 1.48 M | 0.74 | 2.01 | 3.08 | 1.22 |

A line through a scene's times fits all three within 0.01 ms:

| Scene | Boxes | ms at no pixel | ns a pixel |
| --- | ---: | ---: | ---: |
| S1 | 426 | 0.31 | 0.29 |
| S4 | 2345 | 0.57 | 0.44 |
| S5 | 23,296 | 1.49 | 0.35 |
| S2 | 26,325 | 1.84 | 0.84 |

The cube's view takes 0.30 ms, so a frame's passes cost that much and a
box about 55 ns: 1.2 ms of S5's frame and 1.5 of S2's.

**Boxes.** Three changes to what a box costs, at scale 1:

| Build | S1 | S5 | S2 | S4 |
| --- | ---: | ---: | ---: | ---: |
| Before | 2.03 | 3.55 | 6.81 | 3.18 |
| No stray cells as boxes, 8192 boxes on S5 | 2.04 | 4.26 | 6.74 | 3.18 |
| No solid boxes | 2.87 | 4.23 | 6.49 | 3.01 |
| Three faces over 7 corners | 2.03 | 3.40 | 6.72 | 3.15 |

A box drew its three faces toward the view over 12 vertices, four a
face. The faces hold 7 corners. A face's two triangles can start at its
corner that no other face holds, which keeps the face's flat values.
B1 passes, and the image check moves by under 6 pixels a scene.

**The other cuts.**

1. Quad views. The runtime offers four views of 840 by 880, 2.96 M pixels
   where stereo holds 5.91 M. By the lines above, with a box's cost for
   each pair of views, they would take S1 1.49 ms, S4 2.44, S2 6.15, and
   S5 4.03. The app does not draw them yet
2. Stereo hit copying and iteration caps belong to a march from the eye.
   A raster draws each eye's faces, and a march ends within its box.
   Neither ran

**Outcomes.**

1. S5 takes 3.40 ms over 7 corners a box, under B3's 3.5 ms line
2. A box costs Quest about 55 ns a frame, most of it by its triangles.
   The 7 corners save 6 ns of it. Stray cells as boxes still pay: S5
   takes 0.7 ms more without them
3. The scale waits for the project lead's eye. At 0.8 the scenes take 71%
   to 79% of their time
4. Quad views pay where pixels set the time, S1 and S4, and cost S5
   until B6's LOD holds its boxes down

## S9.7 the final run, 2026-11-12

B2 with S9's code, and the headset view R leaves standing.

- Device and method: as in B2 re-baseline. One window of 120 passes a
  kernel over both eyes at 1680 by 1760, at 640 MHz for 70% of its time,
  599 for 5%, and 545 for 25%. Times are p10s in ms, and a rate is the
  eyes' 5.91 M rays over the time
- B1 passes on Quest ahead of the window

| Trace | S1 ms | S1 Grays/s | S5 ms | S5 Grays/s | S2 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tree walk | 61.785 | 0.096 | 16.434 | 0.360 | |
| Tree walk, checked | 53.371 | 0.111 | 14.828 | 0.399 | |
| Ray query, float march, 16^3 bricks | 37.723 | 0.157 | 19.401 | 0.305 | |
| Ray query, triangles | 7.138 | 0.828 | 14.825 | 0.399 | |
| Raster, two passes | 0.872 | 6.78 | 7.956 | 0.743 | 136.985 |
| Raster, multiview, 4x MSAA | 1.267 | 4.67 | 12.661 | 0.467 | 177.837 |
| Box raster, mask march, face depth | 2.491 | 2.37 | 2.302 | 2.57 | 4.061 |
| Box raster, solid boxes and mask march, face depth | 1.469 | 4.03 | 1.884 | 3.14 | 5.360 |

The launches read as in S9.4 rungs 6 and 9. A pass a run costs the plain
ids on S1 0.2 ms, 1.47 against 1.26 in one pass. S2's last row moved with
the clock: its least pass took 4.038 ms.

**The headset view.** The box raster with solid boxes under B3's shading
load: one sun with corner shadows, the hemispheres under corner
occlusion, Lambert and GGX, emission, the bloom add, and the tonemap. App
GPU frame time at p50 in ms at 545 MHz, 90 Hz on each:

| View | Start of S9.4's box raster open ends | Now |
| --- | ---: | ---: |
| S1 | 2.24 | 2.03 |
| S5 | 3.89 | 3.40 |
| S2, with its shadows | 7.31 | 6.72 |
| S4 | 3.28 | 3.15 |
| Inside a bush | 8.4 at 640 MHz | 5.84 |
| The gallery's 35 models | 0.34 to 1.81 | 0.31 to 1.13 |

**Outcomes.**

1. R is the box raster's rate. It shades S1's both eyes in 2.03 ms and
   S5's in 3.40, under B3's 3.5 ms line. The tree walk B2 began with
   traces S1's ids in 61.8 ms
2. S2 runs with LOD off as a stress test and takes 6.72 ms
3. B3's arms beside the box raster: the greedy-mesh raster traces S1's
   ids faster and S5's four times slower, and its 4x MSAA costs S5 4.7 ms
   more. The ray query over triangles stays for second rays. No arm
   marches in compute

## Mirror rays, 2026-11-12

A first cut of the reference's traced reflection in the box view.

- Devices and method: this Mac for the image check, over the 35 trial
  models as in Trial models, and Quest 3 as in Records by row. A model's
  Quest time comes from the gallery with the model held for 22 s
- The reference: a face whose roughness is under 1 traces its mirror ray
  and shades what the ray meets in full. The face shows that light by its
  smooth share, one less its roughness squared, times its reflectance,
  and the hemispheres along the mirror ray by the rest
- The view: a fragment casts the mirror ray through a hardware ray query
  where that share of its reflectance passes 1 in 64. The scene's
  placements make a TLAS, and each object's BLAS holds the greedy quads of
  its opaque cells as triangles, each quad of one material. The quad the
  ray meets shades flat: its emission, and its color under the sun and
  the hemispheres with no shadow and no occlusion. A ray that leaves the
  scene sees the hemispheres

**Image check.** The pixels off by over 8 of 255, over the 35 models:

| Mirror rays | Pixels off |
| --- | ---: |
| None, with the hemispheres under the face's occlusion | 65,263 |
| Where it passes 1 in 64 | 43,224 |

With the hemispheres unoccluded wherever no ray was cast, the count read
66,083 at 1 in 8 and 63,637 at 1 in 16.

| Model | Before | Where the share passes 1 in 64 |
| --- | ---: | ---: |
| candelabra | 1702 | 37 |
| chess set | 2386 | 381 |
| chest | 4536 | 1001 |
| ramen stand | 3779 | 989 |
| cart | 964 | 319 |
| robot | 699 | 170 |
| dragon | 3599 | 1881 |
| pocket watch | 2592 | 1685 |
| lantern | 5534 | 3110 |
| spaceship bridge | 4718 | 3635 |
| potion | 8066 | 8066 |
| fish tank | 14,121 | 13,958 |

The four models with glass hold 28,769 of the 43,224 pixels left. The
bench scenes' materials are rough, and their images hold as they were.

**Quest.** A ray query in a fragment's module costs the fragment whether
or not it casts a ray. The view keeps two modules: a tile draws through
the one with the query where one of its materials can cast a ray.

| View | No mirror rays | The query in every module, no ray cast | Rays, the query in every module | Rays, the query in the mirror tiles' module |
| --- | ---: | ---: | ---: | ---: |
| S1 | 2.03 | 2.80 | 2.80 | 2.07 |
| S5 | 3.43 | 4.06 | 3.98 | 3.41 |
| S2 | 6.72 | 8.5 at 599 MHz | 8.5 at 599 MHz | 6.74 |
| S4 | 3.14 | 4.23 | 4.23 | 3.17 |
| knight | 0.52 | | | 0.51 |
| candelabra | 0.49 | 0.58 | 1.02 | 1.05 |
| pocket watch | 0.52 | 0.64 | 1.25 | 1.25 |
| chest | 0.71 | 0.89 | 1.96 | 1.99 |
| valley | 1.09 | 1.44 | 2.26 | 1.95 |
| chess set | 0.85 | 0.98 | 2.61 | 2.65 |

A model with mirror tiles loads in about twice its time: the chess set in
5.7 s from 3.3, and the candelabra in 2.3 s from 0.7.

**Outcomes.**

1. Mirror rays take the models' pixels off the reference from 65,263 to
   43,224. Most of the gain comes from faint reflections on smooth
   dielectrics, which fall between 1 in 64 and 1 in 16
2. A model on its table takes 0.5 to 1.8 ms more and holds 90 Hz. A scene
   with no mirror tile takes what it took
3. The query's weight in a module costs S1 0.77 ms with no ray cast. A
   second ray belongs in a module of its own
4. Left for the plan's study: shadows and occlusion at what the ray
   meets, glass along the ray, a TLAS that follows a placement that
   moves, a model's load time, and a line in the frame budget

## A rough face's reflection, 2026-11-12

The project lead found every reflecting trial model too shiny in the
headset. The reference showed what a face's mirror ray meets by one minus
the face's GGX alpha. A brass at roughness 0.5 then mirrored the scene at
three quarters of a mirror's strength, where its lobe would blur the scene
past reading. This run looks for a rule one ray can follow.

**Setup.** A chart model at 6 mm a voxel steps the roughness over five
columns: 0.05, 0.2, 0.35, 0.5, and 0.8. Each column holds a gold sphere, a
steel sphere, a red plastic sphere, and a flat steel slab under a striped
post and a block, before a wall of four colors. The truth is the reference
with its mirror ray replaced by 128 or 256 GGX samples of the face's lobe,
each a traced ray under Fresnel and Smith visibility. Four views render at
768 pixels square: the slabs, the spheres, one at 6 degrees over the
floor, and one at 60. A rule scores by its mean difference from the truth
in steps of 255, over the image and over its detail. The detail is the
image less its blur over 4 pixels. The truth, the trial rules, and the
scores ran as a patch that is not checked in.

**The rule.** A GGX lobe puts `t / (alpha^2 + t)` of its facets within the
angle of tangent squared `t` of the normal. A facet at that angle moves
the mirror ray's landing by twice the tangent times the distance. The
share of the lobe that lands within `s` cells of what the ray meets `d`
cells away is then `1 / (1 + (2 * alpha * d / s)^2)`. What the ray meets
shows by that share, and the blurred hemisphere fills the rest.

**Trials.** Whole image, then detail, on each view.

| Rule | Slabs | Spheres | At 6 degrees | At 60 degrees |
| --- | ---: | ---: | ---: | ---: |
| One minus alpha, as it was | 3.56, 2.54 | 5.58, 4.03 | 3.07, 2.13 | 3.27, 2.39 |
| No ray | 6.21, 4.02 | 7.84, 4.57 | 4.19, 2.72 | 5.84, 4.41 |
| The lobe within 1 cell | 3.82, 2.02 | 5.55, 3.25 | 2.75, 1.52 | 3.75, 2.45 |
| The lobe within 2 cells | 3.60, 2.05 | 5.31, 3.32 | 2.67, 1.55 | 3.53, 2.33 |
| The lobe within 4 cells | 3.46, 2.20 | 5.17, 3.58 | 2.69, 1.69 | 3.30, 2.29 |
| The lobe within 2 cells, with the occlusion over the alpha's share of the hemisphere | 3.42, 1.95 | 5.17, 3.20 | 2.58, 1.49 | 3.47, 2.27 |

Three more trials ran with the lobe within 1 cell:

1. One GGX sample a point in place of the mirror ray, fixed to the face,
   scores 6.9 on the slabs. The image is noise
2. A reflectance that rises toward grazing scores no better than the
   reflectance at normal incidence. Karis's fit of the split sum scores
   3.69, 5.71, 3.13, and 4.03 over the four views, a Schlick rise capped
   by the roughness 3.92, 5.50, 3.02, and 3.40, and the reflectance at
   normal incidence 3.82, 5.55, 2.75, and 3.75
3. An occlusion that counts a second bounce off the face's like moves a
   rough gold sphere's mean color by 2 steps of 255

**The box view against the reference.** The 35 trial models' pixels off the
reference, of 543,559. The box view's ray ends where its share of the
face's reflectance falls to 1 in 64.

| Box view | Pixels off |
| --- | ---: |
| One minus alpha in both, as it was | 43,224 |
| The lobe's share in both | 45,915 |
| The same with no ray under a reach of 2 cells | 51,294 |
| The same with no ray under a reach of 4 cells | 58,558 |
| The same with no ray under a reach of 8 cells | 64,462 |
| The lobe's share, and a quad within two cells takes its face's occlusion | 41,982 |
| The same with no ray under a reach of 2 cells, and the face's occlusion where none is cast | 45,638 |

A rough dielectric now mirrors what touches it at a twentieth of its
light. The reference shades that with its shadow and occlusion. The box
view shades it flat, which shows in a crease. The dollhouse's roof moved
from 447 pixels off to 2678. A quad near the face lies in the same crease.
The face's occlusion stands in for the quad's. The bench scenes
hold: S1 6 pixels off, S5 99, S2 17, and S4 72.

**Quest.** A tour of the gallery, 15 seconds a model. App GPU p50 in ms.
The first rule cast a ray from a face whose reflectance times one minus
alpha passed 1 in 64. Under the lobe's share every face short of fully
rough casts one because what touches it shows whole. The last column casts
none from a face whose ray would end within two cells, which a dielectric's
does from a roughness of 0.8. The face's occlusion then stands in for what
the ray would meet, as it did under the first rule.

| Model | One minus alpha | The lobe's share | No ray under a reach of 2 cells |
| --- | ---: | ---: | ---: |
| chess set | 2.79 | 1.97 | 1.99 |
| dragon | 2.93 | 2.07 | 2.04 |
| chest | 2.31 | 1.87 | 1.77 |
| pocket watch | 1.50 | 1.30 | 1.31 |
| valley | 2.25 | 3.37 | 1.79 |
| oak tree | 0.82 | 1.66 | 0.73 |
| well | 1.06 | 1.29 | 0.94 |
| dungeon wall | 0.43 | 0.60 | 0.40 |

The lobe's share ends a smooth face's ray early, and the chess set draws
in 71% of its time. It also casts a ray from each rough face of the valley,
which took half again its time. The reach of two cells takes those rays
back at 45,638 pixels off the reference, from 41,982.

**A shadow at what a mirror ray meets.** The quad a mirror ray meets takes
the sun with no shadow. A trial cast a second ray from the point toward the
sun and dropped the sun where a quad stood in its way. The trial models'
pixels off fell from 30,151 to 29,944 and the roughness chart's from 2489
to 2391. Quest's app GPU p50 in ms:

| Model | Sun whole at a mirror's hit | Sun shadowed |
| --- | ---: | ---: |
| chess set | 2.01 | 2.87 |
| dragon | 2.21 | 2.98 |
| pocket watch | 1.34 | 1.85 |
| valley | 1.89 | 2.08 |

The second ray costs a smooth model a third again its time for 207 pixels
of 543,559. The trial drops.

**Outcomes.**

1. What a mirror ray meets shows by the share of the face's lobe that
   lands within two cells of it, `1 / (1 + (alpha * cells)^2)`, in the
   reference and in the box view. The rule beats the old one on detail in
   every view and on the whole image in three of four. A brass at
   roughness 0.5 mirrors at a half what lies 4 cells away, and at a
   seventeenth what lies 16
2. The reflectance stays the one at normal incidence. No rise toward
   grazing scored better against the truth
3. A face casts no ray that would end within two cells. Every trial model
   then draws in its old time or less on Quest, and a model of smooth
   faces in two thirds of it
4. The chart joins the bench's test models
5. What a mirror ray meets keeps the sun with no shadow. A shadow ray
   there costs more than it shows

## Bloom in the box view, 2026-11-12

The box view adds the contract's bloom under the settings vxl's review
renders take: strength 1, radius 0.03, threshold 1. B4 was to time the
research's fused path: a pre-pass for the bloom's source, a pyramid, and
the add and the tonemap in the primary pass.

**The source on Quest.** The candelabra's five flames glow. Its view takes
1.03 ms with no bloom. Two sources ran, the first in parts.

| Bloom | App GPU, ms |
| --- | ---: |
| None | 1.03 |
| One pass over a quarter-size target | 1.09 |
| The levels alone, nine passes | 1.30 |
| The eyes' fragments leave their emission in their alpha, and a pass reads the eyes back, one texel in 16 | 1.27 |
| The same loop over 16 texels of a small texture | 1.45 |
| The same pass over all 16 texels of the eyes | 3.19 |
| That pass and the levels | 3.39 |
| A pass that adds the halo over the sky, on the whole eye | 1.50 |
| The glowing boxes drawn at half size, the levels, and the sky's halo within the halo's reach | 1.51 |

Reading both eyes back costs 2 ms, whatever reads them. The view draws
the source in its place: the boxes whose tiles hold an emission over the
threshold, through a module that writes that emission where a ray query
finds nothing between the eye and the hit. The source comes before the
frame's passes, so the halo is the frame's own.

**The halo against the reference.** The mean difference from the
reference's image over the whole image, in steps of 255, at 512 and at 1024
pixels square.

| Source | Candelabra | Ramen stand |
| --- | ---: | ---: |
| The eyes read back, 16 texels a pixel | 0.131, 0.115 | 0.458, 0.360 |
| The boxes drawn at a quarter of the eyes' size | 0.136, 0.116 | 0.785, 0.492 |
| The boxes drawn at half size and halved once | 0.131, 0.114 | 0.469, 0.368 |

A tube a pixel wide falls between a quarter-size target's samples. A level
blurs by about 3 pixels of the eyes times two to its place, and an octave
of the contract falls to the level nearest its blur: a first level at 2 or
at 2.5 pixels scores 0.565 and 0.491 on the ramen stand, and one at 3 to
4.5 scores the same as 3.

**The gallery on Quest.** App GPU p50 in ms, with the reach of two cells.

| Model | No bloom | Bloom |
| --- | ---: | ---: |
| candelabra | 1.03 | 1.51 |
| lantern | | 1.66 |
| fish tank | | 1.74 |
| spaceship bridge | | 1.75 |
| city | | 2.15 |
| ramen stand | | 2.67 |

Each holds 90 Hz. A model that glows loads 0.6 to 0.7 s later: the
source's module compiles too.

A scene with no emission over the threshold builds no bloom, and its
fragments leave the halo's sample out. The bench scenes' views gain by
it: S1 takes 1.87 ms, S5 3.30, S2 6.5, and S4 2.96.

**The box view against the reference.** Both bloom now. The 35 trial
models' pixels off go from 45,638 to 51,760. The ramen stand holds 3524 of
them, from 818, and the spaceship's bridge 6074, from 3668. They lie
beside thin emitters, where the two narrowest octaves share one level.

**Outcomes.**

1. The box view blooms as the contract does: the emission over the
   threshold, in a halo the fragments add before the tonemap and a last
   pass adds over the sky
2. A model that glows takes about 0.5 ms more on Quest, against B4's line
   of 0.6. A scene that does not glow takes 0.1 to 0.2 ms less than it did
3. No pass reads the eyes back. That costs 2 ms on Quest
4. Left: a level for each of the two narrowest octaves, an emission behind
   glass, and B4's depth and motion vectors

## Glass in the box view, 2026-11-12

The box view drew every live cell as opaque: a tank hid its fish. It now
draws the contract's transmission in a pass after the opaque ones.

**The 35 trial models against the reference.** Pixels off of 543,559, with
bloom in both.

| Model | Glass drawn opaque | Glass walked |
| --- | ---: | ---: |
| fish tank | 14,354 | 7776 |
| potion | 8072 | 6933 |
| spaceship bridge | 6074 | 4590 |
| lantern | 3334 | 1366 |
| bridge | 2757 | 899 |
| all 35 | 51,760 | 38,468 |

The light under glass stays off. The reference tints the sun and its
shadow by each pane they cross, and the box view lights the fish whole.

**Quest.** App GPU p50 in ms. The first walk kept every cell that passes
light and read the opaque cells from their own tile: three loads a cell.
The second keeps the busy cells, and its boxes hold the surfaces alone.

| Model | Glass drawn opaque | Every cell walked | Busy cells walked | The same with no sun on glass | The same with the tint alone |
| --- | ---: | ---: | ---: | ---: | ---: |
| fish tank | 1.74 | 8.57 | 4.42 | 3.98 | 3.50 |
| potion | 0.87 | 4.11 | 2.45 | 2.16 | 1.75 |
| lantern | 1.66 | 3.30 | 2.61 | | |

Each holds 90 Hz. The surfaces' shade takes a third of what glass costs
the fish tank. The fragments and their steps take the rest.

**Glass behind its tile's opaque box.** A glass box held its tile's
surfaces alone. The opaque view's depth holds each box's face, so the depth
test dropped a glass fragment wherever the opaque box of its tile lay
before it, though the box's cells hid nothing there. The gravel under a
tank's pane showed through holes in the tint. A glass box now spans its
tile's opaque cells too. A fragment drops out where its ray misses the box
around the surfaces. Pixels off, then Quest's app GPU p50 in ms:

| Model | Surfaces' box | Busy cells' box | Surfaces' box, ms | Busy cells' box, ms |
| --- | ---: | ---: | ---: | ---: |
| fish tank | 7776 | 6805 | 4.49 | 5.61 |
| potion | 6933 | 6927 | 2.50 | 2.63 |
| spaceship bridge | 4590 | 4299 | 1.79 | 1.91 |
| lantern | 1366 | 1399 | 2.69 | 2.94 |
| all 35 | 38,468 | 37,006 | | |

**The sun through glass.** The shadow fill passed glass as empty space, so
a pane threw no shadow and the gravel in a tank took the sun whole. The
fill now carries the light through each surface a ray crosses. A cell
keeps the tint that reaches it. The glass chart is the bench's
`test-models/glass-chart.ts`. Pixels off, then Quest's app GPU p50 in ms:

| Model | Sun whole | Sun tinted | Sun whole, ms | Sun tinted, ms |
| --- | ---: | ---: | ---: | ---: |
| fish tank | 6805 | 2655 | 5.65 | 5.66 |
| potion | 6927 | 5552 | 2.64 | 2.67 |
| spaceship bridge | 4299 | 4281 | 1.92 | 1.95 |
| lantern | 1399 | 1362 | 2.95 | 2.98 |
| glass chart | 4514 of 14,488 | 3165 | 2.01 | 2.00 |
| all 35 | 37,006 | 31,329 | | |

The models load in the same time. `lit-check` counts the same corners as
before on the scenes it ran: S1 differs on 15 of 107,743.

**Where a glass fragment's time goes.** The fish tank on Quest, with more
of the glass fragment's work switched on in each row. App GPU p50 in ms:

| The glass fragments | ms |
| --- | ---: |
| Drop out at once | 2.18 |
| Test the surfaces' box and blend nothing | 2.30 |
| Walk, and shade no surface | 3.00 |
| Tint by each surface | 4.24 |
| Add each surface's light from the hemispheres | 5.09 |
| Add the sun on each surface | 5.68 |

The surfaces' shade took 2.7 of the 3.5 ms. `ovrgpuprofiler` counted
1.25 G fragment instructions a frame with the walk alone and 1.80 G with
the shade, at 12 M fragments either way with the compositor's among them:
the time follows the instructions run. Three changes cut them and leave
each pixel as it was:

1. A fragment works out its ray's cosines to the faces on each axis once.
   A surface took them from its placement's axis each time
2. A material with no diffuse color, no emission, and a reflectance with
   no hue reads 3 values of its 7, and its Fresnel terms take one channel.
   The sun's highlight runs where the face's lobe holds the half vector
3. A ray that leaves a material by the axis it entered on reuses the
   entry's shade

| Model | Before, ms | After, ms |
| --- | ---: | ---: |
| fish tank | 5.73 | 4.90 |
| potion | 2.70 | 2.46 |
| lantern | 2.98 | 2.77 |
| spaceship bridge | 1.96 | 1.94 |
| glass chart | 2.03 | 1.82 |

Two trials lost on the fish tank. Materials as 8-bit words in the tiles'
buffer, with one copy of the shade in a loop of a surface a turn, took
6.95 ms against 5.30: 2.44 G instructions a frame. The terms a face's two
surfaces share, worked out once in a loop over the two, took 5.32 against
5.07.

**Fewer glass fragments.** A trial dropped three of every four glass
fragments at the fragment's start, by its pixel, to see what a quarter of
the fragments would cost. App GPU p50 in ms, after the sun on a glass
surface below:

| The glass fragments | fish tank | potion |
| --- | ---: | ---: |
| All shade | 5.01 | 2.56 |
| One pixel of each 2 by 2 shades | 4.59 | 2.41 |
| One 2 by 2 of each 4 by 4 shades | 4.36 | 2.30 |
| One 16 by 16 of each 32 by 32 shades | 3.87 | 1.88 |
| All drop out, known when the shader compiles | 2.18 | |

A fragment that drops out by a test still costs most of what one that
shades does, the more so the finer the pattern. The count that sets the
time is the count the rasterizer starts. A return after the drop changed
nothing. What a pass at half the eyes' size would save stays unmeasured:
it starts a quarter of the fragments and needs the opaque depth at that
size and a pass to lay it over the eyes.

**The sun on a glass surface.** A glass surface took the sun whole: a
potion's liquid lit up inside its bottle. The shadow fill now lights each
glass cell's surfaces. A surface scales the sun's term by its cell's
light. Pixels off, then Quest's app GPU p50 in ms:

| Model | Sun whole | Sun filled | Sun whole, ms | Sun filled, ms |
| --- | ---: | ---: | ---: | ---: |
| fish tank | 2655 | 2555 | 4.89 | 5.01 |
| potion | 5552 | 4874 | 2.48 | 2.64 |
| spaceship bridge | 4281 | 4231 | | |
| lantern | 1362 | 1210 | 2.78 | 2.86 |
| glass chart | 3165 of 14,488 | 3178 | | |
| all 35 | 31,329 | 30,151 | | |

A model with glass loads 0.1 s later. With no sun on glass at all the
potion read 3956 and the lantern 1022, and the fish tank 7941: the water's
diffuse color needs the sun.

**An eye inside a material.** `view-check` on the glass chart from other
eyes, through `--eye` and `--look-at`:

| Eye | Opaque pixels | Off by over 8 | Mean difference of 255 |
| --- | ---: | ---: | ---: |
| The model's hero view | 14,488 | 3178 | 3.76 |
| Low before the chart | 30,584 | 6730 | 3.86 |
| In the tank's water | 29,099 | 12,917 | 25.1 |
| In the block of glass | 45,288 | 32,436 | 22.1 |

The contract lets a ray leave the material it starts in for nothing. A
walk here starts over in each tile, so the tank's far wall charges the
water's exit and the room beyond an eye in the water draws blue. Each view
draws whole, with no torn tile.

**Outcomes.**

1. Glass, water, and what sits inside them draw as the contract draws
   them, with the sun tinted and shadowed through them and on them
2. The fish tank takes 5.0 ms on Quest with its holes closed, 3.3 more
   than with its water opaque. B7's line was 1.0 ms. A glass fragment
   costs about what an opaque one does, and the tank shows three to a
   pixel
3. Left: the walk's cost, a mirror ray through glass and from it, and an
   eye inside a material. A pane in the chart shows the floor's reflection
   in the reference and the sky's here


## The arms that lost, 2026-11-13

The bench dropped every arm the box raster beat. Commit `b3d98488` is the
last that holds them. At that commit `voxrender-bench-desktop` runs `b1`,
`b1-times`, and `b2-times`, and the Quest app runs B1, B2's timer, and the
profile, as the sections above ran them.

| Gone | Its runs above |
| --- | --- |
| The tree walk and its 64-tree | B2, S9.4 rungs 2 and 3, S9.7 |
| The ray query's marches over bricks and triangles | B2, S9.4 rung 8 |
| The first box rasters, which drew ids | S9.4 raster then march |
| The greedy-mesh raster | S9.3 raster |
| The step loops, the launch kernels, and the depth and subgroup probes | B2 re-baseline, S9.4 rungs 6 and 9 |
| B1's id check, B2's timer, and the kernel profile | B1, B2 |

The view draws the same after the pass. `view-check` on this Mac counts 6
pixels off on S1, 99 on S5, 17 on S2, 72 on S4, and none inside a bush.
`lit-check` counts 15 of S1's 107,743 corners.

## A headset's two eyes against the reference, 2026-11-13

`view-check --headset` draws a Quest 3's two eyes in one frame and compares
each with the reference's image of it. The left eye spans -54 to 40 degrees
across and -55 to 44 down to up, and the right eye mirrors it. The eyes sit
64 mm apart about a scene's first view.

- Device: this Mac, 256 pixels square
- Each cell counts the pixels off by over 8 of 255 among those that hit
  something opaque

| Scene | One view | Left eye | Right eye |
| --- | ---: | ---: | ---: |
| S1 | 6 of 53,296 | 6 of 59,967 | 12 of 46,633 |
| S5 | 99 of 31,818 | 99 of 36,738 | 102 of 36,740 |
| S2 | 17 of 62,236 | 21 of 63,307 | 18 of 63,306 |
| S4 | 72 of 31,125 | 60 of 35,065 | 81 of 40,214 |
| Inside a bush | 0 of 65,536 | 2 of 65,536 | 51,834 of 65,536 |
| PBR chart | 2489 of 19,163 | 173 of 1444 | 162 of 1434 |
| Chess set | 85 of 15,752 | 12 of 1181 | 13 of 1178 |
| Pocket watch | 1437 of 5365 | 113 of 438 | 102 of 378 |
| Fish tank | 2555 of 18,339 | 248 of 1389 | 234 of 1359 |

A model fills few pixels of an eye's wide view from its hero view's
distance. Inside the bush the right eye lands in a leaf's cell, 2 cm
wide. One view from that eye's place is off on 45,855 pixels too.

**Outcomes.**

1. An eye whose edges sit off its axis draws as one view does. The two
   eyes agree with the reference at the same rates on every scene and
   model whose eyes sit in empty cells
2. An eye inside an opaque cell draws apart from the reference, under one
   view or two
3. The one-view counts equal the counts from before the four-edge view,
   and `voxrender-cpu`'s goldens hold

## Level of detail, a study, 2026-11-13

What the research's footprint rule would buy the box raster, before a rule
joins the contract.

**The estimate.** Each tile takes the level whose cells span 1.4 pixels
from a scene's first view, at Quest 3's 758 pixels a unit of tangent. This
Mac counts each scene's tiles by level:

| Scene | A voxel | Tiles | Level 0 | Level 1 | Level 2 | Level 3 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| S1 | 1 to 2 cm | 388 | 388 | 0 | 0 | 0 |
| S4 | 2 cm | 2297 | 2297 | 0 | 0 | 0 |
| S5 | 2 cm | 4096 | 3662 | 434 | 0 | 0 |
| S2 | 5 to 50 cm | 25,301 | 11,457 | 10,626 | 3178 | 40 |

At cells of 1 pixel S5 keeps every tile at level 0.

**The trial.** A scratch scene swapped each of S2's 1025 placements for a
coarser object by its distance. A coarse cell is live where a child is and
takes its children's commonest material. App GPU p50 on Quest 3 at 545 MHz
over two runs each. The last column counts a still of the first view at
840 by 880 on this Mac against the full scene's, off by over 8 of 255:

| S2 | Placements at levels 0, 1, 2, and past | Boxes | ms | Pixels off |
| --- | --- | ---: | ---: | ---: |
| Full | 1025, 0, 0, 0 | 26,325 | 6.50 to 6.63 | |
| Cells at 1.4 pixels | 517, 360, 147, 1 | 16,572 | 6.18 | 47 of 739,200 |
| Cells at 2.8 pixels | 242, 275, 360, 148 | 8660 | 5.66 to 5.70 | 389 of 739,200 |

**Outcomes.**

1. The rule reaches S2 and the far end of S5. S1, S4, and a model on its
   table sit too near for a level past 0
2. A box the rule removes saves 41 to 51 ns, as the frame's split says.
   Cells at 1.4 pixels save S2 0.4 ms of 6.6, and cells at 2.8 save 0.9
3. S2 misses B3's 3.5 ms line by its pixels, which take 5.0 ms. The rule
   leaves them
4. A still changes on few pixels. What a level's switch looks like as the
   head moves stays unseen

## Where S2's frame goes, 2026-11-13

Why S2's view takes four times S1's time, and what three exact cuts give
back.

- Device and method: as in Records by row, in one sitting. The headset
  rests off the face and looks 7 degrees up from each scene's first view
- Counters: `ovrgpuprofiler` over 10 s of a view at 90 frames a second,
  less its counts over the cube scene's view
- Runs: a scratch build ends a frame after its first run of boxes or its
  second. A run's share is the difference of two builds because its work
  follows from the runs before it alone
- Unshaded: a scratch build whose hit writes its cell alone
- Counts: a scratch build on this Mac draws the eyes the headset logged,
  at 1680 by 1760. A fragment that passes its depth test adds one to its
  pixel. A miss adds one through a twin of its box that draws just before
  the box and writes no depth

**S2 against S1.**

| | S1 | S2 |
| --- | ---: | ---: |
| GPU ms over the cube's 0.37 | 1.54 | 6.27 |
| Pixels a box covers, of the eyes' 5.91 M | 3.45 M | 5.64 M |
| Fragments a frame | 3.93 M | 8.67 M |
| Fragments a covered pixel | 1.15 | 1.54 |
| Fragments that march | 15% | 60% |
| Instructions a fragment | 227 | 325 |

This Mac counts 3.98 M fragments for S1 and 8.70 M for S2, within 1% of
the headset's. Quest runs the fragments that pass their depth tests at
their turns and no others.

**S2's runs.**

| Run | Boxes | Fragments | That miss | ms | ms unshaded | Instructions a fragment |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Solid | 4721 | 3.32 M | | 1.18 | 0.57 | 233 |
| Marched | 15,449 | 4.64 M | 0.82 M | 3.88 | 3.06 | 359 |
| Marched, crossing | 6155 | 0.74 M | 0.05 M | 1.21 | 1.04 | 525 |

Shading takes 1.6 of the frame's 6.3 ms. Of the 7.82 M fragments that
shade, 2.18 M end under a nearer one.

**The marches by what they draw.** A march reads a cell a step, its first
included.

| Cells | Marches | That miss | Cells read | A hit | A miss |
| --- | ---: | ---: | ---: | ---: | ---: |
| Buildings, 20 to 30 cm | 2.50 M | 0.21 M | 6.2 M | 1.7 | 10.7 |
| Trees, 10 cm | 1.84 M | 0.59 M | 14.9 M | 7.3 | 9.8 |
| Cars, 5 cm | 0.90 M | 0.07 M | 1.6 M | 1.7 | 2.9 |

A tree's crown fills 55% of an ellipsoid. The box around a tile's part of
it holds empty corners. The tile under the crown holds the trunk and the
crown's base in one box.

**A march that skips.** A tile held each cell's distance from its nearest
live cell, 4 bits a cell: the most of the offsets along the axes. A march
read the distance in place of the cell's bit and moved that many cells at
once. The image check and the counts of hits and misses hold on every
scene.

| | S1 | S5 | S2 | S4 | Inside a bush |
| --- | ---: | ---: | ---: | ---: | ---: |
| Cells read, kept | 1.6 M | 3.5 M | 22.7 M | 7.9 M | 46.7 M |
| Cells read, skipping | 1.1 M | 3.5 M | 12.2 M | 5.2 M | 32.1 M |
| Quest ms, kept | 1.91 | 3.32 | 6.64 | 3.02 | 5.72 |
| Quest ms, skipping | 1.86 | 3.78 | 7.02 | 3.53 | 6.78 |

A move that can skip holds about twice a step's instructions. A hit then
reads its row's word after the distance. S2's fragments ran 6% more
instructions and the bush's 35% more. A cell of S5's floor lies beside a
live cell, where the distance skips nothing.

**Boxes outside the view.** A sort dropped the boxes outside both eyes'
frusta, 7137 of S2's 26,325. S2 ran in 6.57 ms against 6.64, 8 ns a box.

**Boxes behind nearer ones.** 454 of S2's boxes own a pixel of either
eye's image: 87 solid, 302 marched, and 65 that cross. Drawn alone they
give this Mac the full view's image. Quest runs them in 4.77 ms against
6.63 and shades 8.16 M fragments. The 18,734 boxes inside the view that
own no pixel cost S2 1.8 ms, about 95 ns each with their fragments.

By the driver's counters S2's triangles cover 23.2 M pixels a frame. The
454 boxes' cover 9.3 M.

**The low-resolution depth test.** The driver's count of pixels the test
kills reads zero on every view. The view's near plane lies a millionth of
a meter out, which leaves each depth under what the test resolves. With
the plane at 5 cm the test kills 2.2 M pixels a frame on S2. The view
takes 6.66 ms against 6.64, S1 1.83 against 1.91, and S5 3.29 against
3.32. A fragment that can discard writes no depth for the test to read,
and S2's walls march.

**Outcomes.**

1. S2's frame costs 4.1 times S1's from one pose: 2.2 times the
   fragments, 1.43 times the instructions a fragment, and 1.29 times the
   time an instruction
2. The march and the boxes hold S2's time. Unshaded, the frame takes 4.7
   of its 6.3 ms
3. Trees run 35% of S2's marches and read 66% of their cells
4. The skipping march loses on every scene but S1. Steps are too small a
   share of a fragment for a costlier step to pay
5. A box outside the view costs 8 ns. A frustum test on the CPU has
   0.06 ms of S2 to save
6. A test that keeps hidden boxes from drawing has up to 1.9 ms of S2's
   6.6 to win. No other bench scene hides most of its boxes: S5 shows
   21,044 of 23,296, S4 1040 of 2345, and S1 200 of 426
7. A hidden box costs by its triangles. The low-resolution depth test
   kills pixels once the near plane lets it, and S2's time holds

## Glass's cost, exact cuts, 2026-11-13

What the fish tank's glass fragments do, and three exact changes to them.
One stays.

- Device and method: as in Trial models, with a model held for 26 s.
  Builds take turns in one sitting
- Counts: this Mac, as in Where S2's frame goes, through a model's view
  drawn for both eyes

**The fish tank's glass fragments, counted.** The surfaces' box leaves
the holes that Glass behind its tile's opaque box closed.

| Glass fragments | The busy cells' box | The surfaces' box |
| --- | ---: | ---: |
| Start | 6.01 M | 3.94 M |
| Cross the surfaces' box | 4.39 M | 3.94 M |
| Pass a surface | 3.08 M | 2.88 M |
| Cells read | 44.4 M | 34.3 M |

**The fish tank on Quest, by what its glass fragments do.** App GPU p50
in ms, before the change below:

| The glass fragments | The busy cells' box | The surfaces' box |
| --- | ---: | ---: |
| None: the frame ends before the glass | 1.96 | |
| Drop out at once | 2.18 | |
| Drop out after the test of the surfaces' box | 2.16 | |
| Walk, and shade no surface | 2.96 | 2.71 |
| All | 4.95 | 4.15 |

Closing the holes cost the tank 0.8 ms. The 6.0 M fragments take 0.2 ms
to start and drop. The walks and the surfaces take the rest.

**Clip distances.** A vertex stage gave each vertex of a glass box its
distances inside the rays that cross the surfaces' box: two across each
axis, from the two lines through the eye that touch the box's shadow
along the axis. The rasterizer then starts the 4.39 M fragments alone.
Each model's count of pixels off the reference holds on this Mac. Quest's
driver loses the device when it builds the pipeline under multiview. The
fragments the stage spares cost under 0.2 ms.

**Steps to the surfaces through bits.** A walk took its steps from the
face of the busy cells' box, with a test for a surface at each. A cell
before the surfaces' box is opaque or empty. A ray now steps to that box
through the tile's bits. The walk starts there.

| Model | Before | After | Pixels off the reference |
| --- | ---: | ---: | ---: |
| fish tank | 4.98 | 4.65 | 2555 |
| potion | 2.55 | 2.55 | 4874 |
| lantern | 2.79 | 2.75 | 1210 |
| spaceship bridge | 1.92 | 1.90 | 4231 |
| glass chart | 1.82 | 1.72 | 3178 |

Each count holds. The images move on 9 pixels of 2.96 M at the most. From
an eye low in the glass chart the old walk left 20 stray pixels that the
new one draws as their neighbors.

**A record of surfaces.** A walk kept the surfaces it met in a register
of four and shaded them in a loop of their own. The images hold. The fish
tank takes 6.20 ms against 4.67, the potion 3.68 against 2.57, and the
lantern 3.39 against 2.76.

**Outcomes.**

1. The fish tank takes 4.65 ms on Quest, from 4.98. Closing its holes now
   costs it 0.5 ms
2. Glass fragments that drop out a box at a time cost little. The
   earlier trial's patterns among a pixel's neighbors cost most of a
   shade
3. Quest's driver fails a pipeline with clip distances under multiview
4. Quest gains nothing from shading a wave's surfaces together. What the
   record adds to a step costs more

## Boxes behind slabs, 2026-11-13

A test that keeps S2's hidden boxes from drawing, by three mechanisms.
The third stays.

- Device and method: as in Where S2's frame goes, in one sitting. A
  scratch build takes its mechanism from a property, and builds take
  turns
- CPU: the app's time to ready a view's frame, a mean over 600 frames
- Exact: this Mac draws a view with a mechanism on and off after the same
  frames from other eyes, and compares the two images' bytes

**Last frame's boxes, then a depth pyramid.** A frame drew the boxes the
last frame's test passed. Passes then reduced the frame's depth to the
farthest of each 8 by 8 pixels, and on through four coarser levels. A
compute pass tested each box's rectangle against that pyramid and wrote a
word of flags a box. Each run then drew again, and a vertex stage placed
only the boxes that passed with no draw yet. The images matched on this
Mac in 44 runs. On Quest S2 took 7.44 ms against 6.57:

| Step | ms |
| --- | ---: |
| The first draw leaves out the boxes the last test hid | -0.97 |
| The pyramid | 1.02 |
| The test | 0.18 |
| The second draw of each run | 0.64 |

The pyramid's first level reads both eyes' 5.9 M depths. With one read of
four depths a texel in place of 16, the level costs 0.27 ms. The coarser
levels cost 0.05 ms together. From S2's first view the test passed 1661
of the 26,325 boxes.

**Slabs.** A slab is a box of an object's opaque cells alone, such as the
inner layer of a wall. A box shows an eye no pixel when it lies whole
behind a slab's face, inside the four planes through the eye and the
face's edges. From S2's first view 19,707 boxes lie in the view. The 64
slabs the eye sees widest hide 17,514 of them. The 16 widest hide 13,319,
and all 4027 hide 18,294.

**Slabs' shadows in a compute pass.** A compute pass tested each box's
corners against each eye's shadows and wrote the flags. One draw of each
run followed. Each 64 boxes first sorted the shadows by the box around
them. S2:

| Build | ms |
| --- | ---: |
| No test | 6.65 |
| 16 shadows | 6.28 |
| 32 shadows | 6.31 |
| 64 shadows | 6.15 to 6.38 |
| 64 shadows, with draws that read flags the test leaves alone | 7.21 |

The pass costs 0.15 ms and 0.0065 ms more a shadow. With 64 shadows the
draws save 1.06 ms.

**Slabs' shadows on the CPU.** `BoxHide` tests the world box around each
box as a frame is readied. The frame's runs leave out the boxes it hides
from both eyes, and the shaders stay as they were. This Mac's images
match with the test on and off in 96 runs: 16 scenes and models, each
after six runs of frames from other eyes, with every scene tested.

| Scene | Boxes | Left out | Before | After | CPU before | CPU after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| S2 | 26,325 | 22,743 | 6.63 | 5.12 | 0.28 | 1.14 |
| S5 | 23,296 | 0 | 3.30 | 3.34 | 0.10 | 0.11 |
| S1 | 426 | no test | 1.88 | 1.84 | 0.09 | 0.09 |
| S4 | 2345 | no test | 3.01 | 3.01 | 0.10 | 0.10 |

The test's time on S2, as it came down:

| The test | ms a frame |
| --- | ---: |
| Each group of 64 boxes against each shadow, then its boxes | 5.3 |
| A tree a placement. One tree in 16 searches, and the rest ask only whether a box's last shadow still holds it | 1.1 |
| Nodes of 44 bytes with each tree's root first | 0.80 |

A scene under 4096 boxes has no test. With one, S1 left out 41 boxes and
S4 14. Neither frame's time moved, and the tests cost 0.10 and 0.18 ms of
CPU. Finding an object's slabs takes this Mac about 20 ms a million
cells. No trial model has 4096 boxes.

**Outcomes.**

1. S2 takes 5.12 ms on Quest, from 6.63, for 0.9 ms of CPU. A box left
   out saves 66 ns
2. Reading a frame's depth back costs what S2's hidden boxes do. The
   pyramid takes 1.0 ms, and the draw it spares takes 1.0 ms
3. A compute pass before the draws costs 0.15 ms with no work in it. A
   box the vertices drop still costs its vertices, about 20 ns
4. Slabs' shadows hide what the depth hid on S2, and need no depth
5. No other bench scene and no trial model gains
6. The headset rests through each run. The test's time under a moving
   head is unmeasured

## A moving head, 2026-11-13

The test of hidden boxes under a head that walks, and three cuts to what
a walk costs a frame's CPU.

- Device and method: as in Boxes behind slabs, in one sitting.
  `debug.voxrenderbench.walk` walks the wearer 60 m down S2's street and
  back, with a step's bob and a look of 60 degrees to each side. Builds
  draw the same views because the walk steps by frames drawn. A scratch
  build times each part of a frame's work and takes a property that turns
  the test off
- CPU: the app's time to ready a view's frame, as a mean and a p99 over
  600 frames. A range spans a run's windows
- Stale: the stale frames a second in VrApi's log, past a run's start
- Exact: this Mac draws six views of the bench scenes before and after
  the cuts, and the images' bytes match

**Before the cuts.** S2 at 1.4 m a second:

| Build | GPU p50 | GPU p99 | CPU mean | CPU p99 | Stale |
| --- | ---: | ---: | ---: | ---: | ---: |
| No test | 5.7 to 6.2 | 6.6 to 7.9 | 0.45 to 0.50 | 3.1 to 3.3 | 0 to 1 |
| The test | 4.5 to 5.3 | 5.1 to 6.2 | 2.2 to 2.7 | 5.4 to 6.2 | 1 to 5 |

The test spares the GPU what it does at rest. At this speed the boxes
sort each 16 frames, and some box's answer changes each frame.

**Three cuts.**

1. A sort lists each run's boxes in the order they draw. A deal copies
   the listed boxes the test leaves in. Before, a deal filtered the
   sorted keys once a run, eight times over
2. An aim ranks a slab from its center, axes, and face areas, which the
   build keeps, and picks the 64 widest with no sort of the rest. Before,
   an aim built the shadow of each of S2's 4027 slabs to read one number
3. The keys sort in three radix passes of 11 bits

A frame's parts on S2 under the walk:

| Part | Comes | ms before | ms after |
| --- | --- | ---: | ---: |
| Each placement's matrices | each frame | 0.27 | 0.27 |
| The test | each frame | 0.69 to 0.82 | 0.72 to 0.84 |
| A deal with the test | each frame | 1.0 to 1.5 | 0.29 to 0.43 |
| A deal with no test | each sort | 1.6 to 1.7 | 0.75 to 0.89 |
| A sort | each sort | 0.94 to 1.07 | 0.87 to 1.03 |
| An aim | each sort | 2.1 to 2.4 | 0.40 to 0.54 |

The sort after the cuts makes the runs' lists too. With the lists and
`sort_unstable` a sort took 1.27 to 1.52 ms.

**After the cuts.** S2:

| Run | GPU p50 | GPU p99 | CPU mean | CPU p99 | Stale |
| --- | ---: | ---: | ---: | ---: | ---: |
| At rest | 5.17 | 5.2 | 1.11 to 1.30 | 2.0 to 2.1 | 0 |
| 1.4 m a second | 4.5 to 5.1 | 5.0 to 6.0 | 1.38 to 1.70 | 2.7 to 3.2 | 0 |
| 5 m a second | 4.6 to 4.9 | 5.2 to 7.1 | 1.60 to 1.83 | 3.2 to 3.5 | 0 |
| 1.4 m a second, no test | 5.8 to 6.3 | 6.6 to 7.8 | 0.39 to 0.45 | 2.1 to 2.5 | 0 |
| 5 m a second, no test | 5.9 to 6.0 | 6.5 to 6.8 | 0.61 to 0.65 | 2.2 to 2.6 | 0 |

At 5 m a second the boxes sort each 5 frames. S5 under the walk takes
0.17 to 0.21 ms of CPU with its test and 0.16 to 0.19 without, 1.4 to 1.7
at p99 either way. Its test takes 0.014 ms a frame.

The scenes at rest, with the view's code from before the cuts and after
in turn:

| Scene | GPU p50 before | GPU p50 after |
| --- | ---: | ---: |
| S1 | 1.96 to 1.98 | 1.85 to 1.98 |
| S4 | 3.03 to 3.12 | 3.08 to 3.17 |

The headset's battery read 42 C by then. Both builds run S4 0.1 ms over
its time in Boxes behind slabs.

**Outcomes.**

1. Under a walk the test spares S2's GPU 1.1 to 1.4 ms a frame and costs
   its CPU 1.0 to 1.3 ms, against 0.9 at rest
2. A frame that sorts takes 2.7 to 3.2 ms of CPU, from 5.4 to 6.2, and
   the stale frames are gone
3. A view with no test gains too. Its frame that sorts takes 2.1 to
   2.5 ms, from 3.1 to 3.3
4. Each frame of a walk still pays the test's 0.8 ms and a deal's 0.3 to
   0.4
5. The walk is a script. A worn headset's motion is unmeasured

## Glass at half size, a ceiling, 2026-11-13

What a model's glass would cost at a quarter of its pixels, before the
passes that glass at half size adds.

- Device and method: as in Trial models, with a model held for 24 s.
  Builds take turns in one sitting
- The probe: a scratch build draws a model's glass runs through a
  viewport half the target's width and height. Each glass box then covers
  a quarter of its pixels, and a fragment's work stays as it was. The
  image is wrong, and the glass tests its depth against another part of
  the frame

| Model | Glass at full size | Glass at a quarter of its pixels | Saved |
| --- | ---: | ---: | ---: |
| fish tank | 4.65 | 3.18 | 1.47 |
| potion | 2.49 | 1.53 | 0.96 |
| lantern | 2.74 | 2.18 | 0.56 |

The fish tank takes 1.96 ms with no glass, as Glass's cost found. Its
glass takes 2.69 ms at full size and 1.22 at a quarter of its pixels: 45%
of the time for 25% of the fragments.

**What glass at half size adds.** None of it is built or timed here.

1. A second pass over the glass. Glass at half size keeps its tint and
   its light apart until a pass lays them over the eyes. The tint and the
   light take a pass each because a fragment blends two colors into one
   target alone. A walk that shades no surface takes under a third of the
   time of one that shades them all
2. A read of the eyes' depth at half size. One read of four depths a
   texel took 0.27 ms in Boxes behind slabs
3. Two targets at half size to store, and a pass over the eyes that lays
   them down

By the times above and the bloom's, those come to an estimated 1.1 to
1.4 ms. A tint kept as one number would need one pass over the glass. It
loses the tint's hue.

**Outcomes.**

1. A quarter of the glass's pixels saves the fish tank 1.5 ms, the
   potion 1.0, and the lantern 0.6. That is the most glass at half size
   can save them
2. The estimate of what it adds leaves the fish tank 0.1 to 0.4 ms and
   costs the lantern time. Glass at half size is not built

## The 5 km valley, 2026-11-13

A valley far past the trial models' size, and the copy of it the gallery
can load.

- The model: `src/valley/valley.voxjz` of the voxel-creations repo at its
  commit 5d370ac. A valley 5120 m square at 2 m voxels, filled at its
  surface alone. It holds 23,250,129 voxels in 130 objects of up to 256
  cells a side
- Device and method: as in Trial models, with the model held for 40 s.
  This Mac draws the model's hero view at 840 by 880 through `view`
- Memory: the most this Mac's process held, and the app's on Quest from
  `dumpsys meminfo`

**The copies.** vxl merges each block of cells into one voxel that takes
the block's commonest material, and the node's scale keeps the scene's
size:

```sh
vxl object downsample --factor 4 --keep any --select '**' valley.voxjz merged.voxjz
vxl node set scale --scale 8 8 8 --select-index 0 merged.voxjz valley-5km.voxjz
```

`--keep any` keeps a block that holds one live cell. The default keeps a
block half full, which leaves 17,875 voxels of a surface one voxel thick.

| Voxel | Voxels | File | This Mac | Its memory |
| --- | ---: | ---: | --- | ---: |
| 2 m | 23,250,129 | 15.5 MB | fails after 18 s: a buffer of 5.34 GB | 24.6 GB |
| 4 m | 7,183,587 | 4.9 MB | fails: a buffer of 670 MB | 3.2 GB |
| 8 m | 1,726,621 | 1.2 MB | draws in 3.7 s | 0.70 GB |
| 16 m | 388,504 | 0.28 MB | draws in 2.1 s | 0.13 GB |

The buffers that fail hold the shadow fill's cells, a word for each cell of
each object's grid. wgpu's limit for a buffer is 256 MB.

**The 8 m copy on Quest.** It loads in 8.4 to 8.6 s and draws from the
table stand in 6.15 ms at p50 and 6.37 at p99, at 90 frames a second. The
app holds 916 MB, 623 MB of it graphics. From the table stand an 8 m voxel
spans about 1.4 pixels at the model's middle.

**Outcomes.**

1. The gallery opens with the valley at 8 m voxels, a voxel for about
   each 13 of the model's
2. The view sizes its buffers by the cells of each object's grid. The
   valley's 130 grids hold 1.34 billion cells for 23 M voxels
3. From the table stand the 8 m copy shows what the eyes can resolve. A
   wearer who grows the model or stands in it needs the 2 m voxels near
   the head alone, which is level of detail's work


## The valley at 2 m, 2026-11-13

The valley's own 23 M voxels in the headset, where the gallery showed a
copy at 8 m.

- The model, the device, and the method: as in The 5 km valley. The Quest
  runs set `debug.voxrenderbench.model valley-5km-2m`
- The detail: `debug.voxrenderbench.detail` on Quest and `--detail` on this
  Mac, the fewest pixels a voxel spans before a coarser copy draws
- The stands: the table stand, and a life-size stand 300 m up at the
  valley's middle, set by a scratch patch the tree does not hold

**What stopped the load.** Five things grew with the cells of each object's
grid or past what one binding holds. Each fell in turn:

| What grew | Its size at 2 m | What holds now |
| --- | --- | --- |
| The loaded document, and the scene of it | 5.7 GB, and 17.9 GB | One object's grid at a time, and each object's tiles |
| The shadow bake's cells | 5.34 GB | A word a tile and a bit a cell of each tile with a cell: 45 MB |
| A mirror ray's quads | 28 M quads | The quads within reach of a cell that casts a ray |
| The tiles' words in one binding of 128 MB | 290 MB | Three pages |
| The lit words in one binding | 186 MB | The same pages |

The valley's snow and foam cast a mirror ray 3.5 and 7.8 cells long. A
quad farther than that from each of their cells meets no ray. The valley
holds 88,285 tiles, 92,722 boxes, and 23.2 M record cells.

The bake then lost the device on Quest. It queued a dispatch for each
65,536 cells at once, and the valley's rays run long. A fill now waits for
each dispatch and sizes the next to take 3 ms.

**The load.** Seconds to the first frame, and how the steps moved them:

| Step | Quest, 2 m | This Mac, 2 m |
| --- | ---: | ---: |
| Tiles, pages, and a paced bake | 123 | 38 |
| Coarser copies kept | 136 | 44 |
| A thread a spare core, and the slab search over rows of bits | 58 | 7.3 |
| A mirror ray's quads on those threads | 53 | 6.8 |

Quest 3 gives an app three cores. Two threads build there, and the third
draws. The slab search was over half of a build's time. Of the 53 s, the tiles take 31, the
shadow bake 16, and the quads 3. The headset holds 90 frames a second
through the load. Free memory falls from 3.8 GB to 2.5 GB.

The 4 m copy loads on Quest in 21 s at the first step. The 8 m copy loads
in 2.8 s at the last, from 8.4 s before the work.

**The frame from the table stand, Quest.** GPU ms at p50 and p99:

| Model | Detail | p50 | p99 | Frames a second |
| --- | --- | ---: | ---: | ---: |
| 2 m | none | 35.57 | | 25 |
| 2 m | 1.4 pixels | 5.98 | 6.22 | 90 |
| 4 m copy | none | 9.87 | 10.55 | 90 |
| 8 m copy | none | 6.50 | 6.66 | 90 |

The 8 m copy took 6.15 ms before the work. The 0.35 ms it gained is not
yet traced. A quad now holds one material, which gives the snow's mirror
rays more triangles, and the headset ran 4 C warmer.

**The frame at life size, Quest.** From the stand at the valley's middle,
where forest fills most of each eye:

| Detail | p50 | p99 | Frames a second |
| --- | ---: | ---: | ---: |
| 1.4 pixels | 15.51 to 19.01 | | 45 |
| 2.8 pixels | 12.25 | 13.18 | 68 and up |
| 5.6 pixels | 8.28 | 8.39 | 85 to 90 |

The three times at 1.4 pixels come from three headings. The other rows hold
one heading, which takes 18.82 ms at 1.4.

**What the detail costs the image.** `view-check` over a 256 pixel image,
as pixels off by over 8:

| Scene | No detail | 1.4 pixels |
| --- | ---: | ---: |
| S1 | 6 of 53,296 | 223 |
| S5 | 99 of 31,818 | 8,122 |
| S2 | 17 of 62,236 | 817 |
| S4 | 72 of 31,125 | 3,912 |

A 256 pixel image puts far more of a scene under 1.4 pixels a voxel than a
headset's eye does. This Mac's life-size view of the valley at 1680 by 1760
changes 30 pixels of 2,956,800.

**Outcomes.**

1. The valley's 2 m voxels load in the headset in 53 s and hold 90 Hz from
   the table with the detail at 1.4 pixels
2. With no detail the table draws 93,000 boxes of voxels a third of a pixel
   wide at 25 frames a second
3. At life size from within, the detail at 1.4 pixels draws at 45 frames a
   second. A forest's tiles are mostly empty, and a ray crosses several
   before it meets a cell
4. The bake's rays still step a cell at a time through tiles with no cell.
   A step a tile would cut most of its 16 s

## Glass over what stands before it, 2026-11-29

A river that drew over the trees between it and the eye.

- Device: this Mac's GPU, and the Quest for the frame's time
- Model: the valley at 2 m, with the detail at 1.4 pixels
- View: `view` at 800 by 600 from a treetop 50 m short of the river, with
  the view's headset scale set to the table stand's 4096 by a probe that is
  not checked in

**Before.** A box held an eye that stood within 2 cm of the headset's
meters of it. A glass box that holds an eye draws its back faces at the
nearest depth, which no opaque depth beats. From the table a headset meter
spans 4096 m of the valley, so every water box within 82 m of the eye drew
over the trees before it. The image differed from the same view at a scale
of 1 on 18,794 of 480,000 pixels.

**After.** A box holds an eye within a 64th of a cell of it, at any scale.
The two images differ on 1 pixel. A view from just over the water differs
on 4 pixels between the scales, and one from under it on none.

| Check | Before | After |
| --- | ---: | ---: |
| The treetop view, pixels off from a scale of 1 | 18,794 | 1 |
| `view-check` and `view` over the bench scenes and four glass models, files that changed | | 0 of 37 |
| Quest, the 8 m valley from the table, GPU p50 in ms | 6.36 to 6.46 | 5.95 to 6.22 |

**Outcomes.**

1. A glass box draws over nearer boxes only for an eye within a 64th of a
   cell of it
2. The reach no longer grows with the headset's scale. The slack still
   does, because it measures how far a head moves between sorts

## Far cells that shimmer, 2026-11-29

The valley's far peaks shimmered as the Mac's gallery moved.

- Device: this Mac's GPU, and the Quest for the frame's time
- Model: the valley at 2 m, with the detail at 1.4 pixels
- View: `view` at 1400 by 874, whose pixels span the angle the gallery's
  window gives its own, toward snowy peaks 4 to 5 km off. A probe that is
  not checked in draws a path of eyes through one view
- Change: the mean change of a pixel's color from one frame to the next
  over the peaks, in percent of full scale
- Error: the root mean square difference from a reference with 16 samples a
  pixel and every voxel, in the same percent

**Cause.** A far cell spans 0.7 to 1.4 pixels. A pixel takes one sample.
Each cell of the snow shows a white top and a gray side. The sample lands
on one of them, and a turn of a quarter pixel moves it to the other.
Multisampling cannot help because a cell's edges lie inside its box's face,
where one fragment shades every sample.

**What could still it.** Each row draws five frames that turn a quarter of
a pixel apiece.

| Draw | Change | Error |
| --- | ---: | ---: |
| One sample a pixel, as before | 5.30 | 12.65 |
| Every voxel, with no detail | 7.33 | 11.85 |
| The detail at 2.8 pixels | 2.97 | 14.82 |
| Coarser cells that take the material showing the most faces | 5.32 | 12.53 |
| Two samples a pixel | 3.98 | 9.23 |
| Four samples a pixel | 3.14 | 8.03 |
| 16 samples a pixel | 2.26 | 6.92 |
| The reference | 1.93 | 0 |
| One sample under a 1-2-1 blur | 1.96 | 6.63 |
| A history of one part new in ten, worked out from the frames | 0.95 | 5.93 |

The lead picked the history on 2026-11-29.

**After.** `ViewHistory` settles each frame against the frames before.

| Path | Change before | Change after |
| --- | ---: | ---: |
| A turn of a quarter pixel a frame | 5.30 | 0.94 |
| Flying ahead at 2 m a frame | 3.08 | 0.83 |
| A strafe of 1 m a frame | 6.80 | 1.17 |
| A still view, frames 8 to 15 | 0 | 0.34 |
| A still view, frames 70 to 79 | 0 | 0.10 |
| Forested hills 1 to 2 km off in a turn of 2.25 pixels a frame, each frame moved onto the next | 1.08 | 0.25 |

| Check | Before | After |
| --- | ---: | ---: |
| A frame of the turn, error | 12.68 | 5.88 |
| `view --history`, error, where 16 samples a pixel give 6.92 | 12.65 | 6.97 |
| A turn of 2 pixels a frame that stops, difference from the settled image at the stop, 16 frames on, and 48 frames on | | 3.0, 1.1, 0.4 |
| The gallery's frames a second from the table with no cap, by a probe that is not checked in | 375 | 386 |
| `view-check` and `view` over the bench scenes and four glass models with no history, files that changed | | 0 of 37 |

The Quest's app GPU time at p50 in ms over windows of 600 frames, with the
headset still on a desk:

| View | No history | History |
| --- | ---: | ---: |
| S1 | 1.99 | 3.58 |
| S5 | 3.45 | 4.78 |
| S2 | 4.97 | 6.65 |
| The 8 m valley from the table | 6.19 | 7.34 |
| The 2 m valley from the table, with the detail at 1.4 pixels | 4.64 to 5.14 | 6.57 to 6.62 |

**Outcomes.**

1. The history cuts the far peaks' change by 5.6 times in a slow turn, to
   half the reference's. A frame's error falls to what 16 samples a pixel
   give
2. A still view's edges draw smooth. Its pixels change by a 10th of a
   percent a frame once it settles, where they held still before
3. More samples lose. Four a pixel cost four times the fragments and leave
   three times the history's change
4. A moving view's cells keep their whole history up to 6 pixels wide and
   none from 16. With no such rule a turn of 4 pixels a frame smeared the
   near trees. The first build drew the line at 2 and 6 pixels, and the
   lead still saw the hills near the peaks shimmer. A forest's cells span
   2 to 5 pixels there, and their change fell from 1.08 to 0.67 alone
5. The material a coarser cell takes changed 270 of the image's pixels.
   The speckle comes from each cell's bright and dark faces
6. This Mac shows no cost at the table. The history adds 1.2 to 1.7 ms to
   a Quest frame's GPU time

## The valley's own voxels in the gallery, 2026-11-29

The Quest's gallery opened with the valley's copy at 8 m voxels. A voxel of
that copy merges 64 of the valley's, which leaves a forest as blocks 8 m
wide. The lead grew the model in the headset and saw the blocks where the
trees stand. The gallery now opens with the valley at 2 m.

- Device, model, and method: as in The valley at 2 m, with the headset
  still on a desk
- The detail: 1.4 pixels, which a gallery now takes while
  `debug.voxrenderbench.detail` is unset
- The stands: a probe that is not checked in sets each stand and a head
  that looks down by the row's degrees. The stands within the valley lie
  over a forest before its river, at `1340 55 1310`

**The frame.** App GPU ms over windows of 600 frames:

| Stand | p50 | p99 | p50 with the history | p99 |
| --- | ---: | ---: | ---: | ---: |
| The table, 13 degrees down | 2.69 | 2.71 | 4.19 to 4.32 | 4.45 |
| 300 m over the forest, 30 degrees down | 16.6 | 18.1 | 19.3 | 19.8 |
| 95 m over it, 17 degrees down | 15.6 | 15.8 | | |
| 25 m over it, 21 degrees down | 13.7 | 14.8 | 15.5 | 15.7 |
| Life size on its floor, level | 7.75 | 7.83 | 8.35 | 8.42 |

The records before took the table's frame from wherever the headset lay.
That place changes from one day to the next. From one such place the
valley at 2 m took 6.10 to 6.26 ms at 1.4 pixels and 24.1 with every voxel.
The 8 m copy took 6.2 to 6.3 there.

**The load.** The valley's first frame comes 53.6 to 54.2 s after the app
starts. With every voxel and no coarser copy it comes after 47.5 s. The 8 m
copy took 2.8 s. The app holds 2.45 GB with the copies and 2.32 GB without.

**Outcomes.**

1. The gallery opens with the valley's 23 M voxels. The 8 m copy left the
   headset
2. A gallery draws at 1.4 pixels unless the property sets a count. A count
   of 0 draws every voxel. Each voxel of the valley within 1.08 km of an
   eye spans over 1.4 pixels and draws. A bench scene still draws every
   voxel unless the property sets a count
3. The table draws in 2.69 ms. Within the valley a frame takes 13.7 to
   16.6 ms against the 11.1 ms of 90 frames a second
4. The eyes show gray for 54 s at the app's start

## The valley from within, where a frame goes, 2026-11-29

Why a frame within the valley takes 12 to 17 ms, and what the draw's order
and four other exact changes do to it.

- Device, model, detail, and method: as in The valley's own voxels in the
  gallery, in one sitting
- The stands: that section's stands 300 m and 25 m over the forest. 300 m
  B is the first turned to face the other way. The far stand sees the
  whole valley from 8.4 km out
- Counts: a model on this Mac that is not checked in. It casts a ray
  through every 8th pixel of a Quest eye and replays the draw's order under
  its depth test
- Bench scenes: from where the headset lay

**What a pixel pays.** The model's counts a pixel of an eye, with the solid
boxes drawn first:

| | 300 m | 25 m |
| --- | ---: | ---: |
| Solid boxes' fragments | 0.82 | 0.79 |
| Of them, pixels a solid box shows in | 0.02 | 0.00 |
| Marched boxes' fragments | 1.51 | 1.92 |
| Cells they read | 13.9 | 20.2 |
| Marched hits | 0.85 | 0.87 |
| Marched boxes a ray crosses | 3.1 | 5.1 |

The view draws 28,560 marched boxes and 17,517 solid ones from the 300 m
stand. The driver's counters there hold the compositor's work too. They
reject 55% of the triangles outside the eyes. A triangle covers 97 pixels
on average. Fragments take 96% of the shading time and vertices 4%. The
GPU stalls on system memory for 0.25% of its time.

**The order.** A march meets the solid cells of its tile, and a nearer
tile's march hides a far slab. A slab drawn first shaded under a hit that
then took its pixel. The slabs now draw after the marched boxes. A box of
stray cells still draws ahead of them, because it stands before its tile's
marched box and hides that box's fragments. GPU ms at p50:

| View | Solid boxes first | Every solid box last | Strays first, slabs last |
| --- | ---: | ---: | ---: |
| The valley, 300 m | 16.6 | 15.35 | 15.46 |
| The valley, 25 m | 13.68 | 13.08 | 13.2 |
| The valley, 300 m B | 12.40 | 11.46 | 11.51 |
| The valley, the far stand | 1.45 | 1.38 | 1.39 |
| S1 | 1.955 | 1.905 | 1.874 |
| S5 | 3.38 | 3.53 | 3.39 |
| S2 | 5.17 | 5.06 | 5.10 |
| S4 | 3.08 | 2.72 | 2.735 |
| S3 | 7.83 | 7.85 | 7.83 |

S5's solid boxes are all strays. The valley's hidden ones are slabs.
`view` draws the same pixels under each order for the five bench scenes,
Inside a bush, the 35 trial models, and the valley.

**Changes that lost.** GPU ms at p50 with every solid box last:

| Change | 300 m | 25 m | 300 m B | Far |
| --- | ---: | ---: | ---: | ---: |
| None | 15.35 | 13.08 | 11.46 | 1.38 |
| Up to two marched boxes a tile | 16.03 | 12.33 | 11.04 | 1.73 |
| Up to four marched boxes a tile | 18.07 | 11.78 | 11.64 | 2.12 |
| A march that keeps a row's cells while it stays in the row | 17.9 | 14.5 | 13.1 | 1.6 |
| A loop that holds a cell's bit and the next faces alone | 15.6 | 13.3 | 11.5 | 1.45 |

The last two rows ran with the strays first, where no change gives 15.46,
13.2, 11.51, and 1.39.

A tile's marched cells split at the plane that freed the most empty cells,
while a plane freed 64 or more. From the 300 m stand the model counts:

| Boxes a tile | Marched boxes | Fragments a pixel | Cells read a pixel |
| --- | ---: | ---: | ---: |
| One | 28,560 | 1.51 | 13.9 |
| Up to two | 51,940 | 1.41 | 8.3 |
| Up to four | 88,629 | 1.33 | 5.9 |

A scratch build whose marched fragments discard at once, and whose solid
ones write one color, draws the 300 m stand in 6.8 ms and the 25 m stand in
10.4. No hit writes a depth there, so each box a ray crosses runs a
fragment.

One load of the valley in about 20 ended with `waiting on the GPU failed`
over a submission index that no submission had returned. The cause is not
yet traced.

**Outcomes.**

1. The slabs draw last and the strays first. The valley's frame from
   within falls by 0.5 to 1.1 ms, S4's by 0.35, S1's by 0.08, and S2's by
   0.07. S5 and S3 hold
2. The cells a march reads do not set the frame's time. Four boxes a tile
   read 57% fewer cells from the 300 m stand and take 2.7 ms more. A box
   past 1.08 km spans 11 to 22 pixels. The frame's time follows the boxes
   and the fragments it starts
3. More boxes win where a box is large in the eyes: the 25 m stand gains
   1.3 ms from four a tile
4. The march's loop stays. A value more to hold costs the 300 m stand
   2.5 ms, and two fewer gain nothing
5. A frame within the valley still takes 11.5 to 15.5 ms against the
   11.1 ms of 90 frames a second

## The history's read, 2026-11-29

The lead looked at the valley in the headset with the history on and
called far voxels blurry for the second time that day. A head never rests,
so each frame reads the history between texels. One bilinear read a frame
softens every voxel that keeps its history.

- Device and method: as in The valley's own voxels in the gallery, with
  the bench scenes' set views
- The reads: one bilinear read, a Catmull-Rom filter by nine bilinear
  reads, and the same filter by five with its four corner texels unread

**The frame.** App GPU ms at p50 over windows of 600 frames, two runs
each:

| Scene | No history | Bilinear | Nine reads | Five reads |
| --- | ---: | ---: | ---: | ---: |
| S1 | 1.91 | 3.55 to 3.57 | 4.47 | 4.32 to 4.33 |
| S5 | 3.39 | 5.02 to 5.03 | 6.41 | 6.12 to 6.13 |

**The image.** On the Mac a head walked 3 m over the valley's forest while
it turned. A Quest's eyes drew each frame at 840 by 880. The mean
difference of a channel between two reads' frames, of 255:

| Reads | Difference |
| --- | ---: |
| Nine and five | 0.02 |
| Nine and bilinear | 0.39 |
| Nine and no history | 1.05 to 1.30 |

The lead compared three looks in the headset through held buttons on a
build that is not checked in: no history, the bilinear read, and the nine
reads. Their words on the nine: "It is MUCH better. The current version is
better than both". They still saw blur nearer than they liked and shimmer
only far back.

**Outcomes.**

1. The history reads under the filter by five reads. Five reads differ
   from nine by a 17th of what nine differ from the bilinear read. They
   take 0.15 to 0.3 ms less
2. The history takes 2.4 to 2.7 ms of a Quest frame, from 1.65
3. An option sets the pixels a voxel spans up to which a moving view keeps
   its whole history. The count was 6 and stays 6 where none is set. The
   lead has yet to pick a count

## A near face under a history, 2026-11-29

The lead grew the valley far past life size in the headset to walk in and
under its trees, with the history on. Near a tree the water behind it
showed through the tree.

A hit's depth code stopped a quarter of a cell from the eye, which is
0.5 m of the valley. A nearer hit took the code of 0.5 m. The pass then
moved a near face as little as a face 0.5 m off. Under a slow head the
pass kept the history where the face had just come, and that history held
what stood behind the face.

- Device: the Mac, through a Quest's two eyes at 420 by 440 and a tenth of
  life size, with detail at 1.4 pixels and the history's count at 6
- The view: an eye 3 cm from a tree's face slides 0.4 mm a frame past the
  face's edge, which a river lies behind. The headset would move 4 mm a
  frame
- The count: the pixels of one frame with a channel over 5% from the same
  frame with no history

| History | Pixels |
| --- | ---: |
| Codes from a quarter of a cell | 524 |
| Codes from a 4096th of a cell, and none at the nearest code | 95 |

Before, the face's edge faded into the river over 25 pixels. After, the
edge draws as it does with no history. The 95 pixels lie on far edges that
the history smooths.

A probe that is not checked in drew the frames. The Mac drew the same
spots with no history at headset scales from 1 to 4096, with stale sorts,
and with the Quest's page size, and showed nothing through a tree. The
headset's own frames at two of the spots matched the Mac's.

**Outcomes.**

1. The codes reach from a 4096th of the scene's finest cell. In the valley
   a code now steps 7.3% of a depth, from 4.4%
2. A hit at the nearest code keeps no history
3. A walk over the far forest changes by 0.01 of 255 in a channel's mean

## The valley from within at coarser far voxels, 2026-11-29

The lead asked what else could still the far shimmer before a history, and
for the history's cost on Quest to fall. A higher count of pixels merges
far voxels sooner, which shimmers less and draws fewer boxes.

- Device, model, stands, and method: as in The valley from within, where a
  frame goes
- The build: d33ee224 with a switch that is not checked in, which sets the
  count with no reload. `debug.voxrenderbench.detail` sets the same count
  at a start

**The frame.** App GPU ms at p50 over windows of 600 frames:

| Stand | Count | No history | History |
| --- | ---: | ---: | ---: |
| 300 m over the forest | 1.4 | 15.35 | 18.28 |
| | 2 | 12.82 | 15.61 |
| | 2.8 | 11.57 | 14.45 |
| | 4 | 10.71 | 13.54 |
| 25 m over the forest | 1.4 | 13.19 | 15.57 |
| | 2 | 11.51 | 13.87 |
| | 2.8 | 10.86 | 13.20 |
| | 4 | 9.70 | 12.65 |

**Outcomes.**

1. A count of 2 takes 1.7 to 2.5 ms off a frame within the valley, and a
   count of 2.8 takes 2.3 to 3.8. At 2.8 with no history a frame takes
   10.9 to 11.6 ms against the 11.1 ms of 90 frames a second
2. The history takes 2.4 to 2.9 ms at every count
3. On the Mac a count of 2.8 cut a turning table view's change a frame from
   4.26 to 1.95, where the history cut it to 0.71. The lead has yet to
   judge a higher count in the headset

## Where the history's pass goes, 2026-12-03

The lead judged the history in the headset on 2026-12-02 through buttons
on a trial build: "the history looks obviously better when turned on for
everything. The coarsness does not look good at all. Can we try to optimize
the history?" The pass took 2.4 to 2.9 ms of a frame.

- Device and method: as in The valley's own voxels in the gallery, at GPU
  level 4, three windows a start
- The build: 923b7375 with switches that are not checked in. A switch
  fixes one read at the pipeline's build. A read switched through a
  uniform while the app ran saved a part of what the same read saves fixed
- The valley's stands: 300 m and 25 m over the forest, each set through a
  probe that is not checked in

**S1.** App GPU ms at p50:

| Pass | Time |
| --- | ---: |
| No history | 1.91 |
| The history: one load, the codes' gather, five reads, two targets | 4.33 to 4.42 |
| A sky pixel over a sky history reads no color | 4.17 |
| That, with the codes from the middle read's alpha | 4.09 |
| That, with one bilinear read in place of the five | 3.55 |
| That, with five reads within 30 degrees of each lens's axis and one outside, by a branch a pixel | 4.07 |
| A pass that copies the scene to both targets | 2.97 |
| A copy to one 8-bit target | 2.41 |
| The history in 8 bits | 4.22 |
| The history in 8 bits through one target | 4.16 |

**The valley with no history,** by the part of their size the eyes draw
at. The detail counts the eyes' pixels, which coarsens the far voxels with
the eyes:

| Stand | 1 | 0.8 | 0.7 |
| --- | ---: | ---: | ---: |
| 300 m | 15.14 | 10.21 | 8.24 |
| 25 m | 11.53 | 8.20 | 7.32 |

The history at the eyes' whole size took 17.9 and 13.8 ms there.

**Outcomes.**

1. The pass pays by the read. A pass that copies the scene costs 1.06 ms.
   The gather and one read cost 0.58 more. The filter's four outer reads
   cost 0.62
2. A cheaper pass keeps about 2 ms. One read saves the most and draws the
   blur the lead turned down twice. A float history and its second target
   cost 0.26 ms. A skipped sky saves 0.25 ms in S1 and 0.1 from within the
   valley
3. A branch a pixel between one read and five saves a sixth of what one
   read everywhere does. The driver seems to run both arms
4. The codes read through the middle read's alpha differ from the
   gather's by 0.04 of 255 on a strafe's near edges and save 0.08 ms. The
   gather stays
5. wgpu's Vulkan backend has no cubic filter, which rules out one read
   under the driver's bicubic
6. The boxes pay by the pixel, so fewer pixels save more than a cheaper
   pass can

## A history over fewer pixels, 2026-12-04

The lead said yes on 2026-12-03 to boxes that draw fewer pixels with the
history filling the rest. The boxes draw to a scene a part of the target's
width and height, and each of the target's pixels takes the scene's nearest
sample.

- Quest: device and method as in the section before, on the build of this
  section's commit
- Mac: `view` on the valley at 766 by 478, whose pixels span a Quest
  eye's angle, with the detail at 1.4 pixels. A probe that is not checked
  in moves the eyes for 40 frames and writes the last two
- Error: the root mean square difference of a frame from a reference of
  16 samples a pixel, of 255
- Step: how far a pixel's change from one frame to the next lies from the
  reference's, as a mean of 255. A view that shimmers steps where the
  reference holds
- Paths: a turn of 0.1 degrees a frame, which moves a point 1.3 pixels. A
  turn of 0.33 degrees, or 4.4 pixels. A strafe of 5.5 cm a frame, or 5 m
  a second. A drift of 0.02 degrees and 0.5 mm a frame

**The frame on Quest.** App GPU ms at p50, by the part of each side the
boxes draw at:

| View | No history | 1 | 0.8 | 0.7071 | 0.6 |
| --- | ---: | ---: | ---: | ---: | ---: |
| The valley from 300 m | 15.13 to 15.23 | 18.06 to 18.07 | 14.66 to 14.76 | 13.42 to 13.48 | 11.94 to 11.99 |
| The valley from 25 m | 11.56 to 11.58 | 13.98 to 14.07 | 11.17 to 11.22 | 10.15 to 10.21 | 9.01 to 9.06 |
| S1 | 1.73 to 1.93 | 4.23 to 4.52 | 3.94 to 4.04 | 3.56 to 3.75 | |

**The image from 300 m,** as error and then step:

| Draw | Turn of 1.3 | Turn of 4.4 | Strafe | Drift |
| --- | ---: | ---: | ---: | ---: |
| No history | 7.81, 6.07 | 7.92, 6.45 | 7.73, 1.53 | 7.69, 3.79 |
| The history before, 9 frames at any speed | 6.74, 5.80 | 7.01, 6.20 | 4.74, 1.09 | 6.22, 2.43 |
| The history | 5.75, 5.06 | 5.91, 5.28 | 4.74, 1.09 | 6.22, 2.43 |
| At 0.8 | 6.46, 5.32 | 6.86, 5.81 | 5.42, 1.15 | 6.70, 2.18 |
| At 0.7071 | 6.78, 5.60 | 7.27, 6.22 | 5.73, 1.13 | 6.96, 2.21 |
| At 0.6 | 7.33, 6.03 | 7.92, 6.77 | 6.15, 1.09 | 7.51, 2.27 |
| At 0.5 | 8.14, 6.67 | 8.60, 7.38 | 6.64, 1.07 | 8.29, 2.38 |

**The image from 25 m,** where the near trees' cells span 50 pixels and
more:

| Draw | Turn of 1.3 | Turn of 4.4 | Strafe | Drift |
| --- | ---: | ---: | ---: | ---: |
| No history | 2.26, 0.55 | 1.96, 0.53 | 2.01, 0.42 | 2.11, 0.35 |
| The history | 1.95, 0.68 | 1.66, 0.61 | 2.28, 0.56 | 1.89, 0.33 |
| At 0.8 | 2.11, 0.72 | 1.87, 0.66 | 2.64, 0.62 | 2.07, 0.31 |
| At 0.7071 | 2.21, 0.75 | 1.96, 0.70 | 2.78, 0.66 | 2.17, 0.32 |
| At 0.6 | 2.38, 0.82 | 2.08, 0.76 | 3.19, 0.73 | 2.33, 0.33 |

**How many frames a history weighs.** The whole pixels from 300 m, with one
count of frames at every speed:

| Frames | Turn of 1.3 | Strafe |
| ---: | ---: | ---: |
| 12 | 7.28, 6.18 | 5.09, 1.00 |
| 9 | 6.74, 5.80 | 4.74, 1.09 |
| 6 | 6.08, 5.30 | 4.39, 1.32 |
| 4 | 5.55, 4.91 | 4.26, 1.69 |

Each frame a point moves, its pixel reads the history between texels, and
more frames soften it further. Under a slow strafe 4 frames step more than
no history does. A point now keeps the frames it takes to cross 6 pixels,
at least 4 and at most the 9 of before.

**A still view,** as the error of `view --history` after its 32 frames:

| No history | 1 | 0.8 | 0.7071 | 0.5 |
| ---: | ---: | ---: | ---: | ---: |
| 7.76 | 2.82 | 3.67 | 4.08 | 5.57 |

**What lost,** at 0.7071 of each side from 300 m:

| Trial | Path | Before | With it |
| --- | --- | ---: | ---: |
| Up to 63 frames for a slow point, at the whole pixels | Strafe | 4.74, 1.09 | 7.55, 0.94 |
| Twice a sample's share, for the frames a pixel waits on one | Strafe | 5.73, 1.13 | 5.31, 1.62 |
| A sample counts to 0.7 pixels from a pixel's center, from 0.85 | Turn of 1.3 | 6.78, 5.60 | 6.87, 5.69 |
| A sample counts to 1.5 pixels | Strafe | 5.73, 1.13 | 5.78, 1.19 |

**Checks.** `view` over the five bench scenes and the valley writes the
same bytes as 923b7375 with no history, and with a still history at every
pixel: 12 files, none changed.

**Outcomes.**

1. At 0.8 of each side the valley's frame with the history takes 0.4 ms
   less than with none, and at 0.7071 it takes 1.4 to 1.7 ms less. At the
   whole pixels it takes 2.4 to 2.9 ms more
2. The boxes save less than their pixels. Half the pixels take 4.6 ms off
   the 300 m stand's 18.1. The eyes at 0.7 of their size took 6.9 ms off
   15.1 because their far voxels coarsened with them. Here the detail
   counts the target's pixels, and a frame starts as many boxes as before
3. A view at fewer pixels holds as still as the whole pixels' history. Its
   step under slow motion is 1.07 to 1.15 at every part against 1.53 with
   no history
4. Fewer pixels soften a moving view. At 0.7071 a turn draws about as
   near the reference as the history did before this section, and at 0.6
   about as near as no history does
5. A fast point keeps fewer frames. A turn at the whole pixels then draws
   15% nearer the reference
6. Every pixel keeps its history, and the option for the pixels a voxel
   spans is gone. The near trees from 25 m draw 0.3 of 255 farther from
   the reference in a strafe than with no history, and their edges draw
   smooth
7. About one load of the valley in ten still fails with `waiting on the
   GPU failed`. It is not traced
8. The lead has yet to judge a part in the headset

## The valley from within, exact trims, 2026-12-06

The lead called the history at 0.7 of each side great in the headset, was
sad that the valley still misses 90 frames a second, and asked for a
little more speed.

- Device, stands, and method: as in A history over fewer pixels, with the
  history at 0.7
- Trials: switches that are not checked in, read from a property at a
  start
- Counts: the Mac's `view` of the same model, which deals the same boxes

**Trials,** 2026-12-04. App GPU ms at p50:

| Trial | 300 m | 25 m |
| --- | ---: | ---: |
| None | 13.31 to 13.38 | 10.02 to 10.14 |
| The boxes outside both eyes left out | 13.23 to 13.44 | 9.90 to 9.96 |
| No slab | 12.83 to 12.92 | 9.56 to 9.61 |
| No slab, no box of stray cells, and no box outside the eyes | 12.63 to 12.66 | 9.37 to 9.40 |
| Every run of glass in one pass | 13.37 to 13.43 | 9.91 to 9.97 |
| The glass dealt a page at a time | 12.91 to 12.95 | 9.60 to 9.63 |
| No glass | 12.05 to 12.09 | 9.34 to 9.35 |
| The glass a page at a time, and no tile through the mirror's module | 12.46 to 12.55 | 9.45 to 9.47 |

The rows with no slab, no stray box, or no glass draw a wrong image. The
glass dealt a page at a time draws out of order, which the valley's water
does not show.

**A run's cost.** A page's bytes halved once and twice, which splits the
frame into more runs:

| Pages | Runs | 300 m | 25 m |
| ---: | ---: | ---: | ---: |
| 4 | 77 | 13.31 | 10.09 |
| 7 | 350 to 369 | 17.15 | 12.86 |
| 13 | 540 to 562 | 19.81 | 15.07 |
| 13, with the glass in one pass | 540 to 562 | 15.52 | 11.58 |

**Where the runs come from.** The Mac's counts, from 300 m and from 25 m:

| | Boxes | Runs | Runs of glass | Boxes of glass |
| --- | ---: | ---: | ---: | ---: |
| Before | 48,365 and 48,409 | 83 and 77 | 69 and 63 | 956 and 959 |
| The objects that hold glass first in the pages | the same | 21 and 17 | 10 and 6 | the same |

The valley's water lay on all four pages, and its order from far to near
changed page every 14 boxes.

**The mirror's module.** 6,841 of the valley's 88,245 finest tiles held a
material with a mirror ray's reach: snow and ice of roughness 0.4 to 0.6,
and water of roughness 0.08, which passes light. A tile's materials list
its glass cells' too. On the Mac, five views of the valley with no tile
through the module differ from the same views with it by one step of 255
in a few pixels.

**After,** in one sitting on 2026-12-06:

| Build | 300 m | 25 m |
| --- | ---: | ---: |
| d08491de | 13.27 to 13.33 | 10.10 to 10.15 |
| The objects that hold glass first in the pages | 12.80 to 12.82 | 9.55 to 9.66 |
| And no mirror mark from a material that passes light | 12.60 to 12.65 | 9.50 to 9.62 |
| That build with no history | 14.48 to 14.50 | 10.39 to 11.03 |
| That build at every pixel | 17.29 to 17.31 | 13.40 to 13.46 |

**By the part of each side** the history's boxes draw at, on the build
with both trims:

| Part | Pixels | 300 m | 25 m |
| ---: | ---: | ---: | ---: |
| 1 | 100% | 17.29 to 17.31 | 13.40 to 13.46 |
| 0.8 | 64% | 13.92 to 13.95 | 10.61 to 10.64 |
| 0.7 | 49% | 12.60 to 12.65 | 9.50 to 9.62 |
| 0.6 | 36% | 11.25 to 11.27 | 8.36 to 8.40 |
| 0.5 | 25% | 10.08 to 10.10 | 7.91 to 7.93 |
| 0.4 | 16% | 8.84 to 8.85 | 7.50 to 7.53 |
| 0.25 | 6% | 7.78 to 7.80 | 6.57 to 6.71 |
| 0.1 | 1% | 6.45 to 6.47 | 6.01 to 6.10 |

One window in three at 0.8 from 300 m read 14.97.

**A box's triangles.** One face of each box's three, which draws a wrong
image with a third of the triangles and about a third of the fragments:

| Part | 300 m | 25 m |
| ---: | ---: | ---: |
| 0.7 | 7.36 to 7.37 | 6.93 to 6.99 |
| 0.25 | 5.70 to 6.02 | 5.28 to 5.37 |

**The GPU's level.** The valley from 300 m with no
`debug.oculus.gpuLevel`, by the level the app asks for through
XR_EXT_performance_settings:

| Asked | VrApi's level and clock | Frame |
| --- | --- | ---: |
| Nothing | 4, 640 MHz | 12.79 to 12.82 |
| Sustained high | 4, 640 MHz | 12.81 to 12.87 |
| Boost | 4, 640 MHz | 12.82 to 12.87 |

**The gallery's table.** The view the gallery opens with, off the face:

| | Frame | Frames a second |
| --- | ---: | ---: |
| No history | 5.19 to 5.40 | 90 of 90 |
| The history at 0.7 | 6.51 to 6.61 | 90 of 90 |

**The headset worn.** VrApi's lines from the lead's own session on
2026-12-04, somewhere inside the valley with the history at 0.7: 43 frames
a second of 90, 51 of them stale, 16.2 to 17.0 ms of app GPU time, and
2.07 ms for the compositor, which takes 0.8 off the face. The system's
shell drew at 91 frames a second beside the app. Where the lead stood and
what the shell drew are not known.

**Checks.** `view` writes the same bytes as d08491de for 18 images: the
five bench scenes and the glass chart with and without a history, and six
views of the valley.

**Outcomes.**

1. The objects that hold glass pack into pages first, and a material that
   passes light marks no tile for the mirror's module. Together they take
   0.6 to 0.7 ms off the valley's frame from within, to 12.6 and 9.6 ms,
   and change no pixel
2. A run costs 7 to 13 microseconds. The valley's opaque boxes draw in 11
   runs
3. The boxes outside the eyes cost the GPU nothing to speak of, though
   they are half of the boxes a frame sends
4. The valley's slabs and stray boxes cost 0.65 ms together. 55% of its
   solid boxes show only their top and bottom faces to open cells and
   none is closed in, so no exact rule leaves one out
5. One pass for the glass pays only over hundreds of runs
6. The runtime holds the GPU at level 4 and 640 MHz under the valley's
   load with no override, and no request raises it
7. The history at 0.7 costs the gallery's table view 1.3 ms and saves the
   valley 1.9 and about 1.4 ms against no history
8. From 300 m the frame takes about 7 ms with no pixel to draw and 10.5
   ms more for an eye's whole pixels. The 7 ms hold the history's pass at
   2.5 to 2.8, the boxes' triangles at about 2.2, and 2 ms not yet
   accounted for. A box's faces need their six triangles, because the
   depth test orders the boxes by their faces' depth
9. The valley from 300 m still takes 12.6 ms against the 11.1 ms of 90
   frames a second, and 11.3 at 0.6 of each side. The lead's worn session
   ran slower than any stand measured off the face, for a reason not yet
   found

## The gallery's time on the CPU, 2026-12-06

The lead asked whether the CPU has room for a game engine over the view,
and how many milliseconds a frame takes of how many.

- Device and stands: as in The valley from within, exact trims, with the
  history at 0.7 and the headset off the face
- The CPU: six cores, two that reach 2.05 GHz and four that reach 2.36
- Timers: `Instant`s around the parts of the app's frame, which are not
  checked in. A frame's whole runs from `xrBeginFrame`'s return to
  `xrEndFrame`'s. The app draws on one thread
- Counters: XR_META_performance_metrics' app CPU frame time and the
  device's CPU use, as a mean over its cores and as its busiest core
- Moving: a probe that is not checked in slides the stand along x and
  back. A view sorts its boxes again each 25 cm the head moves

**At rest.** Milliseconds a frame over windows of 600 frames:

| View | Prepare | Encode | Submit | Whole, mean | Whole, p99 | Runtime's app CPU, p50 | Cores' mean | Busiest core |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| The gallery's table | 0.69 | 0.06 | 0.84 | 1.90 | 2.87 | 2.00 | 9% | 15% |
| The valley from 300 m | 0.55 | 0.09 | 1.65 | 2.64 | 3.72 | 2.76 | 10% | 15% |
| The valley from 25 m | 0.53 | 0.08 | 1.35 | 2.25 | 3.13 | 2.57 | 12% | 18% |

**Moving:**

| View | Prepare, mean | Prepare, p99 | Whole, mean | Whole, p99 | Whole, most | Runtime's app CPU, p50 | Cores' mean | Busiest core |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 25 m, 1.5 m a second | 0.89 | 6.69 | 2.90 | 8.90 | 12.13 | 2.35 | 11% | 15% |
| 25 m, 20 m a second | 3.39 | 6.97 | 5.09 | 10.75 | 12.17 | 6.95 | 15% | 21% |
| 300 m, 60 m a second | 4.79 | 6.04 | 6.81 | 8.37 | 10.56 | 7.30 | 20% | 29% |

VrApi held the CPU at level 2 and 1,382 MHz at rest, and at 1,651 to 1,920
MHz under the flights.

**Outcomes.**

1. At rest the app takes 1.9 to 2.6 ms of a frame's 11.1 on one core, at
   a clock well under the cores' top. Five cores stand idle
2. A frame that sorts takes 6 to 7 ms in `prepare`. At a walk a sort
   comes every few frames and one frame in a hundred takes 8.9 ms or
   more. One took 12.1 ms, over the frame's 11.1
3. A fast flight sorts nearly every frame and the app takes 5 to 7 ms a
   frame
4. Submit takes 0.8 to 1.7 ms, which follows the passes a frame encodes

## A thread for the sort, 2026-12-06

The lead agreed to take the sort off the frame. A `BoxSorter` makes each
sort on a thread. It asks for the next sort four frames of the head's pace
ahead of need. A frame that takes a new order copies the order's boxes,
less the hidden ones, and uploads them.

- Device, stands, timers, counters, and probe: as in The gallery's time
  on the CPU, on the build with the sorter
- Counts of the thread's sorts and of the frames that wait on one: scratch
  counters, which are not checked in

**Moving.** Milliseconds a frame over windows of 600 frames. Before is
the section above:

| View | Build | Prepare, mean | Prepare, p99 | Prepare, most | Whole, mean | Whole, p99 | Whole, most | Cores' mean | Busiest core |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 25 m, 1.5 m a second | Before | 0.89 | 6.69 | 7.14 | 2.90 | 8.90 | 12.13 | 11% | 15% |
| 25 m, 1.5 m a second | Sorter | 0.65 | 2.20 | 2.68 | 2.52 | 4.24 | 4.86 | 12% | 18% |
| 25 m, 20 m a second | Before | 3.39 | 6.97 | 7.45 | 5.09 | 10.75 | 12.17 | 15% | 21% |
| 25 m, 20 m a second | Sorter | 1.19 | 2.40 | 2.72 | 3.03 | 4.62 | 4.87 | 20% | 23% |
| 300 m, 60 m a second | Before | 4.79 | 6.04 | 6.45 | 6.81 | 8.37 | 10.56 | 20% | 29% |
| 300 m, 60 m a second | Sorter | 1.83 | 2.87 | 3.22 | 4.28 | 5.83 | 6.53 | 24% | 32% |

**The thread's sorts** in those windows:

| View | Sorts | Mean ms | Most ms | Frames that waited |
| --- | ---: | ---: | ---: | ---: |
| 25 m, 1.5 m a second | 36 | 4.79 | 5.72 | 0 |
| 25 m, 20 m a second | 299 | 4.51 | 5.40 | 0 |
| 300 m, 60 m a second | 599 | 4.87 | 6.33 | 0 |

At rest the frame is as before: `prepare` takes 0.56 to 0.57 ms and the
whole frame 2.3 to 2.7.

**Outcomes.**

1. No frame under these paths takes over 6.5 ms on the CPU, against 10.6
   to 12.2 before. At a walk the worst frame falls from 12.1 ms to 4.9
2. A frame that takes a new order spends 2.2 to 2.9 ms in `prepare`: the
   copy of the order's boxes and their 2.3 MB upload
3. A sort takes 4.5 to 4.9 ms on its thread and lands within a frame. No
   frame waited on one. A flight at 60 m a second sorts once a frame
4. The app's GPU time under the three paths reads 9.5, 10.6, and 11.5
   ms, against 9.6, 9.7, and 12.1 before. One run of each does not
   resolve a difference under 1 ms
5. The 18 check images of views at rest hold the same bytes. On the Mac
   the worst `prepare` under a moving view falls from 1.99 ms to 0.92

## The valley worn, 2026-12-06

The lead read 43 of 90 frames a second in the worn headset on 2026-12-04,
where the stands off the face gave 68 to 89. A recorded session looks for
the difference.

- Device and model: as in The valley from within, exact trims
- The build: 121297ea with the timers of The gallery's time on the CPU and
  a log of each second's stand and eyes, neither checked in
- The record: VrApi's lines, the app's lines, the power state each 5 s,
  and the processes by CPU twice
- The replay: a probe that is not checked in puts a logged stand and its
  eyes back with the headset off the face and nothing loading

**The session.** The lead wore the headset for 230 s and flew from the
table into the valley. VrApi's line each second:

| Where | Seconds | Frames a second | App GPU ms | Compositor ms |
| --- | ---: | --- | --- | --- |
| The gallery's table | 14 | 89 to 91 | 2.8 to 3.6 | 0.66 to 1.16 |
| Within the valley | 209 | 54 to 88, 70 at p50 | 8.8 to 23.5, 12.3 at p50 | 0.65 to 0.86 |

The system's shell drew for the session's first 7 s and no second after.
The compositor took 1.16 ms while the shell drew and 0.70 or less at the
table after.

**The replay.** 27 of the valley's seconds, each put back off the face:

| | App GPU ms, mean | Frames a second, mean |
| --- | ---: | ---: |
| Worn | 12.60 | 70.6 |
| Put back | 10.87 | 78.8 |

The replays ran from 8.1 to 13.6 ms.

**A second load behind the session.** The gallery logged the bridge model
9 s into the session: a step to the next model and a step back. The
gallery then loaded the valley again behind its frames, which took 236 s
against 52. The view put back at one worn second, with and without such a
load behind it:

| | Frames a second | App GPU ms |
| --- | --- | --- |
| Worn, 12:35:09 | 71 | 14.6 |
| Put back, nothing loading | 77 | 11.3 to 12.0 |
| Put back, the tiles building | 72 to 74 | 10.9 to 12.8 |
| Put back, the shadows baking | 62 to 74, 70 at p50 | 10.7 to 14.2 |

With both copies held the app took 3.5 to 4.0 GB of memory and 2.5 to 2.9
GB of the GPU's. 322 s into the second load the GPU stopped finishing the
app's frames, and the kernel logged a possible deadlock of its syncpoints.

**The CPU while flying.** `prepare` took about 6 ms on nearly every frame
of 90 s of flight, as The gallery's time on the CPU has a fast flight. A
thread for the sort answers that.

**Outcomes.**

1. The worn headset costs the app nothing by itself. The compositor took
   the 0.7 ms it takes off the face, and no other app drew
2. The lead's views cost what the test stands cost: 8.1 to 13.6 ms put
   back, against 9.6 and 12.6 at the stands
3. The second load took 5 to 8 frames a second from the session. The
   frames a second worn match the view put back with a load behind it. The
   gallery now keeps the model in view when a step returns to it
4. About 1 ms of the worn GPU time stays unexplained. A moving head and
   the load's two threads are the candidates
5. The 43 frames a second of 2026-12-04 did not come back. That day's
   record has the shell at 91 frames a second and the compositor at 2.07
   ms, which this session shows only while the shell drew

## The valley's frame by its detail, 2026-12-06

The lead asked for coarser voxels in the distance on scenes too large to
draw whole, with the count set to fit the frame.

- Device, model, and stands: as in The valley from within, exact trims, on
  eadcbacc with the history at 0.7
- `debug.voxrenderbench.detail` sets the count of pixels at a start

App GPU ms at p50 over windows of 600 frames:

| Count | 300 m over the forest | 25 m over the forest |
| ---: | ---: | ---: |
| 1.4 | 12.64 | 9.59 |
| 2 | 10.92 | 8.73 |
| 3 | 9.63 | 8.40 |
| 4 | 8.89 | 7.90 |
| 6 | 8.38 | 8.15 |

**Outcomes.**

1. From 300 m a count of 2 takes 1.7 ms off the frame and a count of 3
   takes 3.0. From 25 m they take 0.9 and 1.2
2. A count over 4 gains little from 300 m and loses from 25 m
3. A history at 0.5 of each side takes 2.5 ms off the frame from 300 m,
   as The valley from within, exact trims has it. A count of 3 takes more

## A budget for the valley's frame, 2026-12-06

The lead asked for a history scale that follows the frame's time, for
coarser far voxels that do the same, and for limits to set on both.

- Device, model, and stands: as in The valley from within, exact trims
- The build: the budget's commit with a probe that sets the stand and
  walks it, not checked in
- A row is a start of the app under the properties that set its limits
- App GPU ms are p50 over windows of 600 frames. Frames a second are
  VrApi's

**At rest.** A gallery with no budget draws at a part of 0.7 and a detail
of 1.4. Each budget starts there and aims at 9.4 ms:

| The budget's limits | 300 m: ms | Frames a second | Rests at | 25 m: ms | Frames a second | Rests at |
| --- | ---: | --- | --- | ---: | --- | --- |
| No budget | 12.65 | 68 | | 9.50 to 9.60 | 88 to 91 | |
| Part to 0.5 | 10.15 | 83 to 84 | 0.5 | 8.86 | 90 to 91 | 0.6375 |
| Detail to 3 | 9.59 to 9.65 | 87 to 89 | 3 | 8.87 to 8.94 | 90 to 91 | 1.9 |
| Part to 0.5, detail to 3 | 9.04 | 90 | 0.5875, 2.3 | 8.72 | 90 to 91 | 0.6625, 1.7 |

A part of 0.5 drawn in the corner of a scene built at 0.7 takes 10.15 to
10.17 ms from 300 m and 7.94 to 7.98 from 25 m. A scene built at 0.5 takes
10.11 and 7.91 to 7.92.

**Straight down by height.** The head looks straight down from over the
model's middle. A budget has both limits:

| Height | No budget: ms | Frames a second | Budget: ms | Frames a second | Rests at |
| ---: | ---: | --- | ---: | --- | --- |
| 150 m | 8.21 to 8.23 | 90 to 91 | 8.21 | 90 to 91 | 0.7, 1.4 |
| 300 m | 8.33 | 90 to 91 | 8.31 | 90 to 91 | 0.7, 1.4 |
| 600 m | 11.29 to 11.31 | 76 | 9.28 | 90 to 91 | 0.575 to 0.5875, 2.3 to 2.4 |
| 1200 m | 15.11 to 15.21 | 56 to 57 | 8.75 to 8.77 | 90 to 91 | 0.5625, 2.5 |
| 2000 m | 15.42 to 15.43 | 55 | 8.85 to 8.87 | 90 to 91 | 0.6, 2.2 |

The ground in view grows 64 times over from 150 m to 1200 m. From 2000 m
the eyes reach about as wide as the valley.

**Under a moving head.** The probe walks the stand out and back along x
over 20 s. A budget has both limits. VrApi's line each second:

| Walk | Frames a second | App GPU ms | Part | Detail |
| --- | --- | --- | --- | --- |
| 1.5 m a second from the 25 m stand | 89 to 91 | 7.7 to 9.0 | 0.675 | 1.6 |
| 20 m a second from the 25 m stand | 87 to 91 | 8.2 to 10.3 | 0.6375 to 0.6625 | 1.7 to 1.9 |
| 60 m a second from the 300 m stand | 88 to 91 | 8.6 to 9.6 | 0.575 to 0.6375 | 1.9 to 2.4 |

A step from the gallery's table to the 300 m stand counted 10.85, 9.48,
and 10.00 ms over its first three seconds and 8.8 after. One of those
seconds ran at 82 frames a second and the rest at 89 to 91.

The second a model landed counted 169 ms a frame. The cut went to its
whole and took 7 s to give back to where it rests.

**Worn.** The lead flew the valley in the headset on the budget's commit
with no property set. logcat kept the flight's last two minutes and lost
about half a minute before them. Over the two minutes:

1. VrApi counted 90 frames a second at p50 and 85 at p10. Ten of 123
   seconds ran under 85
2. The slowest second ran at 66 with 7.32 ms on the GPU. Its cause lies
   off the GPU and is untraced
3. The app's GPU time was 8.71 ms at p50 and 10.08 at p90
4. The cut reached a part of 0.5375 and a detail of 2.7. Its means over
   600 frames ran from 0.5859 to 0.6965 and from 1.43 to 2.31

The lead said of the picture: "This looks pretty good". The valley worn
with no budget ran at 54 to 88 frames a second, 70 at p50, through other
views.

**Outcomes.**

1. At rest and through the walks the budget holds 87 to 91 frames a
   second. With no budget the same views at rest run at 55 to 91
2. From 300 m neither limit reaches 90 frames a second alone. The part
   stops at 83 to 84 and the detail at 87 to 89
3. A part drawn in a corner costs what a scene built at that part costs,
   within 0.05 ms
4. With no budget the frame grows with the ground in view and then
   stops. From 1200 m to 2000 m the eyes reach 2.8 times the ground, less
   what lies past the valley's edges, and the frame grows 0.2 ms. It
   stops near 15.4 ms at a part of 0.7 and a detail of 1.4
5. A step to a costly view settles in 3 s
6. One start died 37 s into its load. The load's thread polled the
   device, and wgpu freed a finished encoder whose texture tracker held a
   wild pointer. Before a model lands, a cut sets two numbers in the
   gallery and reaches no view. A load failed without a trace once
   before, on 923b7375
7. Worn, the valley ran at 90 frames a second at p50 under the budget.
   The lead judged the picture pretty good. The cut logged went as deep
   as a part of 0.5375 and a detail of 2.7, short of both limits


## A stride over the bake's empty tiles, 2026-12-06

The lead asked for a shorter load. A shadow ray of the bake stepped a cell
at a time through a tile with no live cell. It now crosses such a tile in
one stride.

- Device and model: as in The valley from within, exact trims
- The builds: the stride's commit and its parent, each with a report of
  every page's fill, not checked in. The report times a fill and hashes
  the words it wrote
- On Quest each build started twice, off the face

| | Before | After |
| --- | ---: | ---: |
| Quest: the fills of the valley's four pages | 14.4 to 15.2 s | 10.2 s |
| Quest: the valley's load | 53.5 to 54.9 s | 49.1 to 49.6 s |
| This Mac: the fills, with coarser copies | 762 to 788 ms | 589 to 604 ms |
| This Mac: the fills, with none | 630 ms | 450 to 459 ms |

The fills on Quest by page, in seconds:

| Page | Record cells | Before | After |
| ---: | ---: | ---: | ---: |
| 1 | 10,778,129 | 6.6 to 7.3 | 3.8 |
| 2 | 10,236,604 | 4.9 to 5.0 | 3.6 to 3.7 |
| 3 | 11,567,340 | 2.9 | 2.7 to 2.8 |
| 4 | 52,981 | 0.01 | 0.01 |

**Outcomes.**

1. The valley's bake takes 4.2 to 5.0 s less on Quest, and its load 49 s
   in place of 54. The headset holds 85 to 91 frames a second through
   the load
2. The fill writes the same words. Each page's hash matches its parent's
   on Quest and on this Mac. On this Mac that covers the valley, the five
   bench scenes, the glass chart, and seven trial models. Their images
   match byte for byte, and `lit-check` prints the same lines
3. Of the 49 s, the tiles take 32 and the bake 10

## The valley's load by stage, and a baked file, 2026-12-06

The lead asked what the valley's load and its memory can come down to. A
profile timed each stage of the load and sized what it builds. A trial
then wrote what a load builds to a file. A later start read that file in
place of the build.

- Device and model: as in The valley from within, exact trims
- The builds, none checked in: the stride's commit with a report of each
  stage's time and of the sizes of what it builds. A second build over it
  writes a baked file after a load and reads one where the model has one.
  A third builds the mirror rays' structures in batches and compacts them
- On Quest each build started off the face. A megabyte here holds 2^20
  bytes
- The GPU's memory is the driver's count for the app, the file `kernel`
  under `/sys/class/kgsl/kgsl/proc/<pid>`, read twice a second

The built load on Quest, 48.8 s:

| Stage | Seconds |
| --- | ---: |
| Reads and parses the document | 0.4 |
| Builds each object's tiles, on two threads | 31.2 |
| Uploads the tiles' words | 1.0 |
| Bakes the shadows | 11.2 |
| Builds the mirror rays' quads | 2.5 |
| Builds the quads' structures | 0.35 |
| Compiles the shaders and the pipelines | 1.2 |
| Lists the view's boxes, and the rest | 0.7 |

The two threads' 62 s on the tiles:

| Step | Seconds | Share |
| --- | ---: | ---: |
| Converts the document's cells to a render scene | 21.8 | 35% |
| Fills a grid of cells from the scene | 4.6 | 7% |
| Bounds the object | 2.0 | 3% |
| Mask tiles, the objects | 14.3 | 23% |
| Mask tiles, the coarser copies | 3.9 | 6% |
| Halves a grid for a copy | 2.0 | 3% |
| Glass tiles | 4.5 | 7% |
| Solid slabs | 5.3 | 9% |
| Caster tiles | 3.2 | 5% |

Each step after the first walks every cell of a grid. The valley's 130
grids hold 1.34 billion cells around 23 million voxels.

What the load builds, in megabytes, and what two compressors leave of
each:

| | Bytes | lz4 | zstd -3 |
| --- | ---: | ---: | ---: |
| Mask words, 130 objects | 276.8 | 77.2 | 48.5 |
| Mask words, 507 coarser copies | 99.5 | 29.7 | 19.2 |
| Glass words | 6.4 | 1.2 | 0.8 |
| Lit words, four pages | 301.0 | 63.7 | 34.7 |
| The quads' corners | 137.9 | 46.8 | 20.6 |
| The quads' indices | 69.0 | 60.2 | 20.7 |
| The quads' faces and materials | 23.0 | 3.6 | 1.7 |
| Each tile's corner, offset, and boxes | 5.5 | 2.4 | 1.2 |
| Caster words, which only the bake reads | 72.7 | 12.8 | 8.6 |
| Record lists, which the bake and the quads read | 93.1 | 53.9 | 31.4 |

The trial's file holds the rows above the caster words and 3 megabytes
of tile places. It takes 922 megabytes with nothing compressed. The baked
load on Quest took 3.5 to 3.8 s over five starts. One start, 3.48 s:

| Stage | Seconds |
| --- | ---: |
| Reads the scene's tables and mask words | 0.35 |
| Uploads the tiles' words | 0.23 |
| Reads the lit pages to the GPU | 0.24 |
| Reads the quads | 0.18 |
| Builds the quads' structures | 0.36 |
| Compiles the shaders and the pipelines | 1.26 |
| Lists the view's boxes, and the rest | 0.73 |

Memory on Quest, in megabytes. The headset had about 4,700 available
before the app started:

| | Built | Baked | Baked, batches | Baked, batches, compacted |
| --- | ---: | ---: | ---: | ---: |
| The load, in seconds | 48.8 | 3.5 to 3.8 | 4.8 | 4.8 |
| GPU, the most | 2,793 | 2,793 | 1,877 | 1,868 |
| GPU, once loaded | 1,879 | 1,881 | 1,877 | 1,621 |
| The app's resident memory, the most | 1,313 | 1,029 | 1,025 | 1,002 |

The GPU held 194 megabytes before the view, 1,027 after the bake, and
1,879 once loaded. Its most came while the mirror rays' structures built.

**Outcomes.**

1. A load from a baked file lands the valley on Quest in 3.5 to 3.8 s
   where a built load takes 49. The shaders and pipelines take 1.3 s of
   that
2. A file this Mac wrote loads on Quest. Quest's file and this Mac's
   differ in 33 of 966,886,349 bytes. On this Mac the baked view's image
   matches the built one's byte for byte
3. One baked start asked the kernel to drop the file's pages first and
   took 3.58 s. Whether the pages dropped is unverified. `dd` then read
   the file in 0.64 s, and in 0.17 s a second time
4. A baked load runs no fill. A fill's wait is where one start died, as
   the checklist's item 11 says
5. The mirror rays' structures hold about 850 megabytes once built. Their
   build takes about 900 more because wgpu sums the scratch space of
   every structure one call builds. A build of eight structures at a
   time that waits on each batch lowers the GPU's most by 915 megabytes.
   The load then takes 1.0 s longer. Compacted, the structures give back
   260 megabytes. The low-memory flag changes nothing on Quest. On this
   Mac each of the three draws the same image
6. The GPU's memory and the app's together reach about 4,000 megabytes
   in a built load. They reach about 2,900 in the baked load in batches.
   The trial reads 376 megabytes of mask words to memory on their way to
   the GPU, which a load that reads them straight to the GPU would not
   hold
7. A copy for each object uploads the tiles' words on Quest in 0.2 s. The
   per-word write takes 1.0 s
8. `dumpsys meminfo` asked for each 0.85 s stalls a built load in its
   bake. The headset fell to 10 frames a second. The load had not ended
   after 200 s. Reads of the driver's files stall nothing

## A model's baked file, 2026-12-07

The lead ruled for a baked file. The desktop app's `bake` writes what a
model's load builds to a file beside the model. A load reads a current
file in place of the build.

- Device and model: as in The valley from within, exact trims
- The build: this section's commit. On Quest each start ran off the face
- Megabytes and the GPU's memory: as in The valley's load by stage, and
  a baked file
- The files: `bake` wrote each on this Mac. The valley's went to the
  headset beside the valley's document

The files, in megabytes:

| Model | Document | Baked file | `bake` on this Mac |
| --- | ---: | ---: | ---: |
| Lantern | 0.02 | 2.0 | 0.8 s |
| Fish tank | 0.04 | 3.7 | 1.1 s |
| City | 0.25 | 15.1 | 1.4 s |
| Valley | 14.8 | 960.0 | 4.3 s |

The valley's file by part:

| Part | Megabytes |
| --- | ---: |
| The scene: mask and glass words, record lists, and tables | 481.5 |
| Lit words, by placement | 248.6 |
| Quads | 229.9 |

The valley's load on Quest. The built column covers five starts that
landed and the baked column four:

| | Built | Baked |
| --- | ---: | ---: |
| The load, in seconds | 47.4 to 48.9 | 3.7 to 4.5 |
| The tiles' part of the load, in seconds | 31.1 to 32.4 | 0.6 |
| GPU, the most | 2,793 | 2,793 |
| GPU, once loaded | 1,879 | 1,879 |
| The app's resident memory, the most | 1,246 to 1,273 | 1,034 to 1,050 |

On this Mac `view` draws the valley in 0.5 to 0.6 s from its file. The
build takes 4.0 to 4.2 s.

**Outcomes.**

1. The valley lands on Quest in 3.7 to 4.5 s from a file this Mac wrote
2. No image changes. Fifteen images on this Mac match the ones the
   build before the file drew, byte for byte, with the models' files
   present and with none. The fifteen cover four bench scenes, three
   trial models, and the valley from outside, from within, and under a
   history. The city and the valley also match from their files at
   pages of 6,000,000 and 33,554,432 bytes
3. A file holds its lit words by placement because a page's size
   differs from device to device. They take 52 megabytes less than the
   trial's four pages
4. The file keeps the record lists, which the trial's left out. A baked
   scene can then build the quads its file lacks. The lists add 93
   megabytes, and the tiles read in 0.6 s where the trial's read in 0.35
5. A file goes stale with its document, the format's version, the
   coarser copies or the glass a view draws, or the rig's sun. A load
   then builds and says why. A file cut short and a file that starts
   with other bytes fail the load
6. One built start of six failed 37 s in, during the shadows' fill. The
   wait on a fill's submit reported that the submit never went through.
   wgpu raises no error for such a submit only where the device is lost,
   and each frame after took 0.00 ms on the GPU. One start died in the
   same wait on 2026-12-06, as the checklist's item 11 says. A baked load
   runs no fill
7. The GPU's most is unchanged because the mirror rays' structures
   still build in one call

## The mirror rays' structures in batches, 2026-12-07

A submit's scratch space lives until the submit ends. `quad_tlas` built
every object's structure in one submit. It now builds 250,000 quads a
submit and waits on each. The Quest app's device also takes its memory
in smaller blocks.

- Device and model: as in The valley from within, exact trims
- The build: this section's commits. Each start ran off the face
- Megabytes and the GPU's memory: as in The valley's load by stage, and
  a baked file
- The allocator's figures: wgpu's allocator report, read once the valley
  had loaded

Quads a batch, on a trial build with a switch. Each row covers two baked
starts. The first row is the build before, over nine:

| Quads a batch | The load, in seconds | GPU, the most | GPU, once loaded |
| --- | ---: | ---: | ---: |
| Every quad, no wait | 3.44 to 3.91 | 2,793 | 1,879 |
| Every quad, with a wait | 4.43, 4.95 | 2,535 | 1,877 |
| 1,000,000 | 4.62, 4.78 | 1,916 | 1,875 |
| 500,000 | 4.55, 4.76 | 1,874 | 1,874 |
| 250,000 | 4.54, 4.64 | 1,618 | 1,618 |
| 125,000 | 4.45, 4.67 | 1,618 | 1,618 |

The allocator's blocks at 250,000 quads a batch, one baked start each:

| Memory hint | GPU, once loaded | Allocated | In blocks | Blocks | Largest block |
| --- | ---: | ---: | ---: | ---: | ---: |
| `Performance` | 1,617 | 1,358 | 1,536 | 7 | 256 |
| Blocks of 32 to 128 megabytes | 1,617 | 1,358 | 1,534 | 15 | 128 |
| `MemoryUsage` | 1,564 | 1,358 | 1,482 | 23 | 127 |

The valley on Quest with both commits. The After column covers three
built starts that landed and nine baked:

| | Before | After |
| --- | ---: | ---: |
| A built load, in seconds | 47.4 to 48.9 | 48.9 to 49.1 |
| A baked load, in seconds | 3.44 to 3.91 | 4.25 to 4.80 |
| GPU, the most | 2,793 | 1,556 to 1,565 |
| GPU, once loaded | 1,879 | 1,556 to 1,565 |
| The app's resident memory, the most, built | 1,246 to 1,273 | 1,213 to 1,219 |
| The app's resident memory, the most, baked | 1,034 to 1,050 | 998 to 1,019 |
| A frame on the GPU, in milliseconds | 6.35 to 6.82 | 6.40 to 6.95 |

**Outcomes.**

1. The GPU holds 1,565 megabytes at its most, from 2,793. Once loaded it
   holds the same 1,565, from 1,879
2. The waits cost a baked load about 1.0 s. One batch with a wait costs
   as much as the valley's fifteen. The load's thread waits on builds
   that ran beside the pipelines' compile
3. The GPU's figure moves in the allocator's blocks. Batches of 250,000
   quads and fewer end one 256-megabyte block under batches of 500,000.
   With every quad in one batch the blocks hold 1,792 megabytes around
   the same 1,358 of allocations
4. `MemoryUsage` blocks hold 54 megabytes less than `Performance`
   blocks. No start showed a cost in the load or the frame
5. Compaction gives back one more block. One start at 125,000 quads a
   batch held 1,362 megabytes. It did not land for two reasons:
   1. wgpu-core 30.0.1's `Queue::compact_blas` takes two locks in the
      order opposite to `Queue::submit`. A start at 250,000 quads a
      batch hung against a frame's submit. wgpu's issue 9981 has it.
      wgpu 31.0.0 holds the fix
   2. On this Mac a TLAS built behind a compaction's copy traced wrong
      faces in 13 of 24 runs. A submit and a wait before the TLAS's
      build fixed all 16 runs after. wgpu's issue 9215 has it and is
      open
6. A thread for the structures wins the second back and did not land.
   The thread ran the batches while the view made its pipelines. The
   view joined it last. Of three baked starts two took 3.42 and 3.44 s
   at 1,564 megabytes and one died. A thread the view joined before its
   bind groups won nothing back: 4.34 to 4.58 s over three starts
7. No image changes. The fifteen oracle images match byte for byte with
   the models' files present and with none. Two captures of the PBR
   chart on Quest, one from each build, show the same mirrors
8. Starts failed more often than on 2026-12-06. Of eleven built starts
   three failed: one of six on the build before and two of five on
   these commits. One baked start of the thread trial died as well.
   All 25 baked starts with batches on the load's thread and no
   compaction landed, as did all 13 on the build before
9. The failures took three forms:
   1. Twice the device was lost in the shadows' fill, 35 and 37 s in.
      The second time the driver warned first that a submit's timestamp
      did not pass the one before: `next client ts 6326 must be greater
      than current ts 6326`
   2. Once a frame's submit read a wild pointer, 47.5 s into a built
      load while the batches ran. It was freeing a finished encoder's
      texture tracker. The crash of 2026-12-06 read the same address
      there
   3. The thread trial's start died in the driver's
      `vkDestroyFramebuffer` as a frame's submit freed a finished
      encoder
10. Each failure came while a thread other than the frame's submitted
    and waited. The batches give the valley's load fifteen such
    submits, each with a wait, where the build before made one with
    none. The valley's fill makes one about every 3 ms for 10 s

## wgpu 31.0.1, 2026-12-09

The crates build on wgpu 31.0.1, from 30.0.1.

- Device: Meta Quest 3, Horizon OS build 53145330033300520 on Android 14,
  OpenXR runtime Oculus 210.164.0. GPU and driver as in B0
- Model and method: as in The mirror rays' structures in batches. Each
  start ran off the face
- The builds: 05f303bc on wgpu 30.0.1 and this section's commit on wgpu
  31.0.1. The baked starts took turns between the two

The valley on Quest. The wgpu 30.0.1 column covers three baked starts.
The wgpu 31.0.1 column covers five baked starts and the four built
starts that landed:

| | wgpu 30.0.1 | wgpu 31.0.1 |
| --- | ---: | ---: |
| A baked load, in seconds | 4.61 to 4.68 | 4.59 to 4.97 |
| GPU, the most | 1,564 | 1,564 to 1,573 |
| The app's resident memory, the most, baked | 995 to 1,010 | 1,000 to 1,011 |
| A frame on the GPU, in milliseconds | 6.18 to 6.82 | 6.19 to 6.88 |

The four built starts took 49.0 to 49.4 s with 1,194 to 1,212 megabytes
resident at the most. On 2026-12-07 they took 48.9 to 49.1 s with 1,213
to 1,219.

**Outcomes.**

1. No image changes. The fifteen oracle images on this Mac match wgpu
   30.0.1's byte for byte, with the models' files present and with none
2. The valley's load, its memory, and its frame hold within their
   spread. Three of the nine starts that landed held 8 or 9 megabytes
   more on the GPU
3. wgpu 31.0.1 does not end the load's failures. Two of six built
   starts died, 46.5 and 47.7 s after the app started. Both died within
   a second of the first batch of the mirror rays' structures. All five
   baked starts landed
4. Both deaths share one stack. The driver's `vkDestroyFramebuffer`
   read a wild pointer while a frame's submit freed a finished encoder.
   The thread trial's start of 2026-12-07 died on the same stack
5. A submit that does not reach the GPU fails its wait with
   `Error::Submit`. Under wgpu 30.0.1 the wait refused the index such a
   submit returned
6. wgpu 31.0.1 holds the fix for the hang that kept compaction out.
   Compaction has no trial on it yet

## A gate on the queue, 2026-12-09

The load's failures came from two threads on one Vulkan queue. The
OpenXR runtime submits to the app's queue inside the frame loop's
calls, where a load's submits met it. Each submit now holds a
`GatedQueue`'s gate. The Quest app's frame holds the gate around the
runtime's calls.

- Device and model: as in wgpu 31.0.1. Each start ran off the face. A
  built start loads the valley with its baked file moved away
- The build before: the wgpu 31.0.1 section's commit
- The trial build: the build before with a gate that a property turns
  on. Its gated and ungated starts took turns
- Polled: a start beside the poll of the GPU's memory, as in The mirror
  rays' structures in batches. The build before and this section's
  commit took turns under it for 21 starts. The commit ran nine more
  after
- A sign: a line in a start's log that two submits met on the queue.
  The lines are the runtime's warning below, the driver's timestamp
  warning, a wgpu error, and a fatal signal. The trial's first 17
  starts kept the whole log only of the one that failed

Built starts of the valley on Quest. The first row counts the six
starts of the wgpu 31.0.1 section among its 15:

| | Starts | Failed | Whole logs | With a sign |
| --- | ---: | ---: | ---: | ---: |
| The build before, polled | 15 | 3 | 15 | 11 |
| The trial build, no gate | 13 | 1 | 9 | 8 |
| The trial build, gated | 20 | 0 | 8 | 0 |
| This section's commit | 2 | 0 | 2 | 0 |
| This section's commit, polled | 21 | 0 | 21 | 0 |

The valley on Quest under this section's commit, over four baked starts
and one built. The wgpu 31.0.1 column repeats that section:

| | wgpu 31.0.1 | This section's commit |
| --- | ---: | ---: |
| A baked load, in seconds | 4.59 to 4.97 | 4.56 to 4.72 |
| GPU, the most | 1,564 to 1,573 | 1,565 to 1,573 |
| The app's resident memory, the most, baked | 1,000 to 1,011 | 982 to 1,011 |
| A frame on the GPU, in milliseconds | 6.19 to 6.88 | 6.28 to 6.71 |

**Outcomes.**

1. The runtime submits to the app's queue from the frame's thread. Its
   warning holds the call:

       Vulkan error: vulkanLoader.vkQueueSubmit(s_->vulkanContext.queue, 0, nullptr, fenceUsed): 'VK_ERROR_INITIALIZATION_FAILED'(-3) at arvr/projects/xrruntime/mobile/VrRuntime/Client/VrRuntimeClient/VrRuntimeClient.cpp:3897

   OpenXR's Vulkan binding lets a runtime use the queue inside
   `xrBeginFrame`, `xrEndFrame`, `xrAcquireSwapchainImage`, and
   `xrReleaseSwapchainImage`. It has the app keep other threads off
   the queue through those calls
2. With no gate, 19 of 24 whole logs hold a sign. The runtime's submit
   failed 25 times over 17 of them. Each fell 34 to 45 s after the app
   started, while the shadows' fill submitted about every 3 ms
3. With a gate, none of 31 whole logs holds a sign. All 43 gated starts
   landed
4. The trial lost the device once with no gate. The runtime's submit
   failed 41 s in. Seven seconds later the driver warned on the frame's
   thread, `next client ts 14856 must be greater than current ts
   14856`, and refused the frame's submit while the structures' eighth
   batch built. A device lost on 2026-12-07 came with the same
   warning
5. The build before died in one of its nine polled starts that took
   turns, 48.9 s in while the batches ran. Its stack matches the wgpu
   31.0.1 section's two deaths frame for frame
6. No gated start died. The counts tie the deaths on a wild pointer to
   the queue less tightly than the signs tie the lost device. All
   three of today's came beside the poll, at three of the build
   before's 15 polled starts against none of this commit's 21. The
   poll read no memory in three of the 21 starts that took turns, two
   of them this commit's
7. The gate costs a load nothing a start shows. The trial's built loads
   took 48.5 to 49.6 s gated and 48.7 to 49.7 s with no gate. Their
   frames held about 89 a second through the load either way. Polled,
   this commit's took 49.1 to 50.4 s and the build before's 49.0 to
   50.2
8. No image changes. The fifteen oracle images on this Mac match the
   build before's byte for byte, with the models' files present and
   with none
9. The Quest app's guards `XrFrame` and `EyeImage` came a commit later
   and hold the gate at the same four calls. Six polled built starts
   with them landed in 49.5 to 50.4 s with no sign. Their frames held
   about 87 a second through the load, as this section's commit's did


## A budget that rises, 2026-12-10

The lead asked for frames that give way gracefully and show their best
where a view leaves time.

- Device, model, and the valley's stands: as in The valley from within,
  exact trims
- The build: this section's commit with the probe that sets the stand and
  a log of each count the budget takes, neither checked in
- The budget's rungs with no property set: parts of 1, 0.7, and 0.5,
  details of 1, 1.4, and 3, and an aim of 9.4 ms
- A table stand is the gallery's, under a head that looks down 13 degrees
  at the model's middle. A near stand shows the model four times as large
  about the same point
- App GPU ms are the runtime's counts, one a second. Frames a second are
  VrApi's

**At rest.** Each view starts at a part of 0.7 and a detail of 1.4. A
rest holds its part and then its detail:

| Model | Stand | Rests at | App GPU ms | Frames a second |
| --- | --- | --- | ---: | --- |
| Valley | Table | 1, 1 | 7.76 to 8.02 | 90 to 91 |
| Valley | 300 m | 0.5875, 2.3 | 9.08 to 9.19 | 90 to 91 |
| Valley | 25 m | 0.6625, 1.7 | 8.74 to 8.98 | 90 to 91 |
| Chess set | Table | 1, 1 | 3.96 to 4.20 | 90 to 91 |
| Chess set | Near | 0.9625, 1.05 | 8.96 to 9.25 | 90 to 91 |
| City | Table | 1, 1 | 4.50 to 4.75 | 90 to 91 |
| City | Near | 0.8875, 1.15 | 9.11 to 9.21 | 90 to 91 |
| Fish tank | Table | 1, 1 | 6.35 to 6.89 | 90 to 91 |
| Fish tank | Near | 0.5, 3 | 9.39 to 9.46 | 87 to 91 |

The valley's table counted 5.75 to 5.93 ms at the start. Its rise to the
best rung took five counts, and each small model's took three. No count of
a rise ran over the aim.

**A jump into a costly view.** The probe sets the 300 m stand at once
while the valley's table draws at its best:

| Jump | App GPU ms, a count a second | Frames a second | Seconds under 85 |
| --- | --- | --- | ---: |
| First | 22.72, 8.90 | 58, 90 | 1 |
| Second | 17.90, 11.52, 11.42, 9.41, 9.19 | 83, 54, 73, 84, 90 | 4 |
| The first budget's, from a part of 0.7 | 10.85, 9.48, 10.00, 8.8 | one at 82, the rest 89 to 91 | 1 |

A jump from a small model's table to its near stand ran one second at 86
to 87 for the chess set and the city. The fish tank's ran one at 47, on a
count of 25.30 ms.

**Under a moving head.** The probe walks the stand out and back along x
over 20 s, for 45 s a walk. The second row of each walk sets the best rung
to the start, which leaves the budget nothing to rise to:

| Walk | Best rung | Counts over 9.4 ms | Most ms | Frames a second |
| --- | --- | ---: | ---: | --- |
| 1.5 m a second from the 25 m stand | 1, 1 | 3 of 45 | 10.52 | 86 to 91 |
| | 0.7, 1.4 | 4 of 45 | 9.61 | 85 to 91 |
| 20 m a second from the 25 m stand | 1, 1 | 7 of 45 | 10.23 | 86 to 91 |
| | 0.7, 1.4 | 10 of 45 | 10.21 | 88 to 91 |
| 60 m a second from the 300 m stand | 1, 1 | 6 of 46 | 10.01 | 87 to 91 |
| | 0.7, 1.4 | 9 of 45 | 10.04 | 86 to 91 |

The first walk of each start began as the model landed. That second ran
at 68 in the second row's start and is left out of its range.

**The scene's texture at the best rung's size.** Each start pins the
budget at a part of 0.7 and a detail of 1.4. App GPU ms are p50 over
windows of 600 frames:

| Model and stand | Scene built at 0.7 | Scene built at 1 |
| --- | ---: | ---: |
| Valley, table | 5.72 to 6.37 | 5.74 to 6.43 |
| Valley, 300 m | 12.63 to 12.88 | 12.75 to 13.03 |
| Valley, 25 m | 9.49 to 9.63 | 9.59 to 10.12 |
| Lantern, table | 3.90 to 4.12 | 4.40 to 4.45 |
| Candelabra, table | 3.39 to 3.51 | 3.47 to 3.66 |
| Candelabra, near | 6.47 | 6.70 |
| The GPU's memory, valley | 1,598 to 1,600 MB | 1,656 to 1,660 MB |
| The GPU's memory, lantern | 307 MB | 371 MB |

Two starts of each took turns for the valley. From 300 m the first pair
counted 12.63 to 12.67 against 12.75 to 12.76, and the second 12.87 to
12.88 against 13.01 to 13.03.

**A detail of 0 on the best rung.** `detail_least 0` has the best rung
draw every voxel:

| Model and stand | Rests at | App GPU ms | Counts over 9.4 ms | Frames a second |
| --- | --- | ---: | ---: | --- |
| Valley, table | 0.8125 to 0.8313, 0.79 to 0.88 | 7.92 to 10.28 | 3 of 30 | 85 to 91 |
| Chess set, table | 1, 0 | 3.72 to 4.15 | 0 of 20 | 90 to 91 |
| Chess set, near | 0.9437 to 0.9625, 0.17 to 0.26 | 8.71 to 9.53 | 2 of 20 | 88 to 91 |

**Late frames, two trials not kept.** The runtime says when each frame
shows. A frame that shows two or more of the display's frames after the
last one was late. Each trial made the jump to the 300 m stand three
times:

| What three late frames in a row do | Seconds under 85 | Least frames a second |
| --- | --- | --- |
| Nothing | 1, 4 | 58, 54 |
| Return a budget above its start to the start | 3, 2, 3 | 62, 72, 63 |
| Cut as a count of the least time the lateness proves | 2, 1, 1 | 65, 78, 78 |

A frame that shows n display frames on took n - 1 of them at least. In
the second trial's two better jumps a frame showed three on. One cut of 23
steps then landed within two steps of where the budget rests. In its
first jump the frames showed two on. Four cuts of 4 steps reached the
start, where the frame takes 12.65 ms and no three frames in a row show
late.

**Outcomes.**

1. A view that leaves time draws at its best. The valley's table draws
   every pixel at a detail of 1 in 7.8 to 8.0 ms, from 5.8 to 5.9 ms at
   the start. Three small models' tables do the same in 4.0 to 6.9 ms
2. A costly view rests where the first budget left it. The 300 m stand
   rests at 0.5875 and 2.3 and the 25 m stand at 0.6625 and 1.7, as on
   2026-12-06
3. Under a moving head the frames hold 86 to 91 a second with either
   best rung
4. A jump from a view at its best into a costly one runs 1 to 4 s under
   85 frames a second. The first budget's jump from a part of 0.7 ran one
   second at 82. A count comes once a second, which is why no budget on
   counts cuts sooner
5. A scene's texture at the best rung's size costs the valley about 0.1
   ms at the same drawn part and 58 to 60 MB. A model that glows pays 0.1
   to 0.5 ms and 64 MB, since its bloom keeps the texture's size
6. A detail of 0 on the best rung makes the valley's steps steep. A step
   near its rest costs about 1 ms, and three counts of 30 ran over the
   aim. The default stays 1
7. Late frames that only return the budget to its start gain nothing.
   From the start the counts still take two to four seconds to fit the
   300 m stand
8. Late frames that cut by the time their lateness proves reached the
   rest in one second at 78 frames a second in two of three jumps. The
   trial counts frames in a row, which stalls where every second or
   third frame is late

## A foveated inset, 2026-12-10

The lead asked for B9's fixed foveation. The runtime offers a foveated
inset to an OpenXR 1.1 instance whose manifest asks for quad views. Its
four views each recommend 840 by 880 pixels. The two eyes span their
whole fields of view at half the pixels an angle of the eyes alone. An
inset view in each eye spans 58 degrees across and 61 down to up at the
eyes' whole pixels, and the runtime lays it over the eye.

- Device and model: as in A budget that rises. The build: this section's
  commit. The inset alone was timed on a build whose property narrowed
  the eyes' fields of view, not checked in
- Stands: the pins `1340 355 1310 0 30 1` (high), `1340 80 1310 0 21 1`
  (low), and `table`, set by `tyt vxl dev quest time`. A walk pin runs
  the river at 30 m a second, `2400 120 2600 45 20 1 30`
- App GPU ms are p50s over windows of 600 frames

**Where an eye's frame goes.** Each start pins the budget at a part of 0.7
and a detail of 1.4, which counts each view's own pixels:

| Views | High | Low | Table |
| --- | ---: | ---: | ---: |
| The eyes alone, 1680 by 1760 | 12.69 | 9.48 | 3.52 |
| The eyes at 840 by 880 | 5.32 | 3.81 | 1.08 |
| The eyes at 840 by 880, at the voxels of 1680 by 1760 | 7.66 | 5.50 | 1.45 |
| The middle of the eyes at 840 by 880, at the eyes' pixels | 5.31 | 4.03 | 1.67 |
| Quad views, one pass of four views, by the rows above | 12.97 | 9.53 | 3.12 |
| Quad views, a pass for each pair | 8.93 | 7.87 | 2.71 |
| Quad views, the eyes draw nothing under an inset's middle | 8.78 | 7.62 | 2.31 |
| As above, the eyes at the inset's voxels | 11.12 | 7.83 | 2.52 |

One pass over all four views would draw the inset's voxels in the eyes'
larger pixels and gain nothing. Each pair of views now keeps its own
order of boxes at the detail its pixels take, its own history, and its own
draw. The eyes leave a hole under the middle 80% of each inset's width
and height. The hole draws at the nearest depth, which keeps the boxes
behind it from drawing, under the depth code a history drops.

In the headset the lead saw the inset's edge where an object's voxels
change size. With the eyes at the inset's copies the lead judged it
excellent. `debug.voxrenderbench.eyes_detail` now counts in multiples
of the inset's detail. Its default of 1 picks the inset's copies.

**Under the budget.** The budget runs at its defaults. Each cell holds
the part and the detail a view rests at:

| Stand | The eyes alone | Quad views | Quad views, the eyes at the inset's voxels |
| --- | --- | --- | --- |
| High | 0.5625, 2.5 | 0.7188, 1.38 | 0.6375, 1.9 |
| Low | 0.675, 1.6 | 0.925, 1.1 | 0.7937, 1.27 |
| Table | 1, 1 in 4.37 ms | 1, 1 in 3.32 ms | 1, 1 in 3.42 ms |
| Walk | 0.81, 1.25 | 0.90, 1.13 | 0.775, 1.30 |

The rests at the high, low, and walk stands take 8.8 to 9.0 ms. Two more
walks of 30 s each ended at 0.8196 and 1.24 and at 0.8159 and 1.25 with
the eyes alone. With the eyes at the inset's voxels they ended at 0.8141
and 1.25 and at 0.8108 and 1.25.

Every run held 90 to 91 frames a second but two walks, which dipped to 86
and 87.

**At the best rung.** Each start pins the budget at a part of 1 and a
detail of 1:

| Stand | The eyes alone | Quad views, the eyes at the inset's voxels |
| --- | ---: | ---: |
| High | 19.27 | 15.95 |
| Low | 14.39 | 11.32 |
| Walk | 12.16 | 11.94 |

The valley's baked load took 5.7 to 5.9 s with quad views against 4.5 to
4.7 s. Each pair builds its own
pipelines and draw. The GPU held 1,522 to 1,537 MB against 1,643 to 1,646
MB.

**Outcomes.**

1. Quad views cut the valley's frame by 20 to 34% at a pinned part and
   detail. Under the budget the middle of each eye draws more pixels and
   finer voxels in the same time: from 0.5625 and 2.5 to 0.7188 and 1.38
   at the high stand, from 0.675 and 1.6 to 0.925 and 1.1 at the low one
2. The eyes at the inset's voxels hide the inset's edge. They cost 2.3 ms
   more at the high stand and 0.2 ms at the low stand and the table
3. Under the budget at the inset's voxels, the middle still draws more
   pixels and finer voxels than the eyes alone at the high and low
   stands. The walk rests where the eyes alone do, with softer edges
4. The hole under the insets saves 0.15 to 0.4 ms. A capture of the high
   stand shows no hard seam and no hole, and the eyes' edges draw softer
5. Neither draws the high, low, or walk stand at the best rung inside the
   aim of 9.4 ms. At the budget's start of 0.7 and 1.4, quad views bring
   the low stand inside it, and the high stand still takes 11.12 ms
6. The gallery draws quad views with the eyes at the inset's copies
   unless `debug.voxrenderbench.insets false` turns them off
7. A load takes 1.1 to 1.2 s longer. The pairs could share their
   pipelines

## Room for a game, and the inset's hole, 2026-12-11

The lead set the goal: the gallery holds 90 frames a second with room
left for a game's draws. The budget now aims at 7 ms of GPU time where it
aimed at 9.4. The lead also asked for the boxes under the inset's hole to
leave the eyes' draw.

- Device, model, stands, and method: as in A foveated inset. A high stand
  turned 90 degrees joins them, `1340 355 1310 90 30 1`
- The build: this section's commit
- The trial of the hole: a build not checked in. Each deal of the eyes'
  boxes left out every opaque front box that lies a pixel inside the hole
  in both eyes. A deal waits for a new order, so the trial holds only
  while the view stands still. A view that moves would deal each frame

**Under a budget that aims at 7 ms.** Each cell holds the part and the
detail a view rests at, then its app GPU ms. Every view held 90 to 91
frames a second:

| Stand | Rests at | App GPU ms |
| --- | --- | ---: |
| High | 0.5, 3 | 7.07 to 7.09 |
| High, turned | 0.5, 3 | 7.23 |
| Low | 0.5875, 2.3 | 6.75 to 6.94 |
| Table | 1, 1 | 3.47 to 3.49 |
| Walk | 0.6319, 1.95 | 6.50 to 6.88 |

**The boxes under the hole.** Each start pins the budget at a part of 0.7
and a detail of 1.4:

| Stand | The eyes draw every box | The eyes leave out the boxes in the hole | The eyes draw no opaque front box |
| --- | ---: | ---: | ---: |
| High | 10.88 to 11.01 | 10.62 | 6.79 |
| High, turned | 11.22 | 11.22 | |
| Low | 7.87 to 8.28 | 8.17 | 5.70 |
| Table | 2.52 to 2.53 | 2.39 | |

**Outcomes.**

1. At the aim of 7 ms the high stands rest at the budget's least rung and
   still take 7.1 to 7.2 ms. The low stand and the walk rest at coarser
   rungs than the eyes alone did under the aim of 9.4. A place set the
   lead at the high stand in the headset, and the lead said it looks
   incredible. Its GPU took 6.7 to 7.2 ms a window at the least rung
2. The boxes in the hole cost the eyes 0.3 ms at the high stand and
   nothing measurable at the others. The eyes' opaque front boxes cost
   4.1 ms at the high stand and 2.4 ms at the low one, nearly all of it
   outside the hole. A box that fails the hole's depth costs little. The
   trial stays out of the code
3. The eyes' boxes cost by what they show. Coarser voxels past the
   inset's edge would cut that cost

## The eyes' detail past the inset, and the boxes out of view, 2026-12-11

The lead asked for the eyes' voxels to coarsen gradually past the inset's
edge, with no step to see. A view's boxes then showed a cost of their own.

- Device, model, stands, and method: as in Room for a game, and the
  inset's hole. Each start pins the budget at a part of 0.7 and a detail
  of 1.4
- The builds: 68349d4b with trials not checked in. The gaze trial grew
  the eyes' detail with how far a tile lies past the inset's edge, in the
  inset's clip units: from 1 at 0.35 past the edge to the most at 2 from
  the middle. Its bound grew the detail to 2 at the edge itself. A tile
  that reached behind an inset kept the inset's detail. The view trial
  left out of each pair's deal every opaque front box outside both of the
  pair's frusta
- Both trials took the eyes as they stood at a sort or a deal, which
  holds only for a view that stands still. A pin that turned the view in
  place kept the last deal's boxes. Each stand's times here follow a
  move

**The eyes' detail past the inset.** App GPU ms:

| Stand | The inset's detail | Grown to 2 | Grown to 4 | Grown to 2 at the edge |
| --- | ---: | ---: | ---: | ---: |
| High | 11.10 to 11.13 | | | 11.06 |
| High, turned | 11.21 to 11.37 | 11.20 | 11.06 | 11.33 to 11.34 |
| Low | 7.94 to 8.23 | 8.37 | 8.57 | 8.12 to 8.20 |
| Table | 2.51 to 2.53 | 2.48 | 2.55 | 2.48 to 2.54 |

Two high stands settled no window.

**The boxes out of view.** App GPU ms:

| Stand | Every box | The boxes out of view left out |
| --- | ---: | ---: |
| High | 11.10 to 11.13 | 10.24 |
| High, turned | 11.21 to 11.37 | 10.60 |
| Low | 7.94 to 8.23 | 7.89 to 7.90 |
| Table | 2.51 to 2.53 | 2.52 to 2.53 |

A capture of the high stand turned showed the same image with and
without the trial.

**Outcomes.**

1. The eyes' detail past the inset saved nothing measurable at any stand,
   grown even to 2 at the edge. The trial stays out of the code
2. Each pair draws every box around the head, the inset's pair too.
   Leaving out the boxes out of view saved 0.6 to 0.9 ms at the high
   stands and nothing measurable at the low stand and the table, with the
   same image
3. A view that turns would need each pair's boxes dealt again past a
   margin of turn. A sort takes about 5 ms on its thread, and a new
   order's upload 2.2 to 2.9 ms of a frame

## The boxes outside the eyes' fields, 2026-12-11

Each pair's sort now leaves out the boxes outside its eyes' fields, each
side turned out by a turn slack. A sort asked for ahead of need also
covers four frames of the eyes' swing. A frame waits on a sort only where
a turn leaves the last order's sight before the next lands. A sort whose
sides would turn past a half turn keeps every box.

- Device, model, stands, and method: as in Room for a game, and the
  inset's hole, except where a row says otherwise
- The build: 68349d4b with the cut, not yet checked in. `turn_slack` sets
  the slack. A slack of 180 keeps every box, as before the cut
- A pin's eighth number spins the stand that many degrees a second
- GPU: the mean of the runtime's count of the app's GPU ms a second,
  past a pin's first 3 s. CPU: the gallery's prepare a frame, from its
  log each 600 frames, past a pin's first window
- Each start pins the budget at a part of 0.7 and a detail of 1.4, except
  in the last table

**Still stands.** App GPU ms:

| Stand | Every box | Slack 40 | Slack 20 | Slack 10 |
| --- | ---: | ---: | ---: | ---: |
| High | 11.00 | 10.59 | 10.40 | 10.26 |
| High, turned | 11.26 | 10.77 | 10.65 | 10.59 |
| Low | 8.03 | 7.73 | 7.67 | 7.73 |
| Table | 2.53 | | 2.52 | 2.53 |

**Spinning stands.** App GPU ms. The 360 rows hold three runs each:

| Stand, degrees a second | Every box | Slack 40 | Slack 20 | Slack 10 |
| --- | ---: | ---: | ---: | ---: |
| High, 45 | 9.63 | | 9.00 | 8.88 |
| High, 90 | 9.85 | 9.56 | 9.09 | 9.00 |
| High, 180 | 9.75 | 9.60 | 9.35 | 8.97 |
| High, 360 | 9.74 to 9.97 | | 8.64 to 9.56 | |
| High, 720 | 10.05 | | 9.70 | |
| Low, 90 | 8.01 | 7.60 | 7.01 | 6.96 |
| Low, 180 | 7.72 | 7.79 | 6.67 | 6.96 |
| Low, 360 | 7.02 to 8.36 | | 5.75 to 8.48 | |
| Low, 720 | 8.11 | | 7.17 | |

**The CPU.** The gallery's prepare in ms a frame: the mean, the worst
window's p99, and the most of any frame:

| Stands | Every box | Slack 20 |
| --- | --- | --- |
| Still | 0.70 to 1.06, 1.76, 2.18 | 0.70 to 1.05, 1.81, 2.17 |
| High, 45 to 180 | 0.71, 1.44, 1.75 | 0.76 to 0.85, 2.05, 2.93 |
| High, 360 and 720 | 0.72 to 0.74, 1.51, 2.40 | 0.93 to 0.99, 2.34, 3.76 |
| Low, 90 and 180 | 0.77 to 0.80, 3.09, 4.89 | 0.82 to 0.87, 2.12, 2.64 |
| Low, 360 and 720 | 0.85 to 0.88, 3.72, 4.86 | 0.99 to 1.08, 2.57, 3.26 |

At a slack of 10 one frame at the low stand spinning 180 degrees a
second took 10.29 ms, a wait on a sort.

**The default budget.** No property set, rung and app GPU ms:

| Stand | Every box | Slack 20 |
| --- | --- | --- |
| High | 0.5, 3: 7.07 | 0.5, 3: 6.72 to 6.93 |
| High, turned | 0.5, 3: 7.20 to 7.25 | 0.5, 3: 6.84 to 6.86 |
| Low | 0.5875, 2.3: 6.84 to 6.89 | 0.625, 2.0: 6.77 to 6.82 |

**Outcomes.**

1. A slack of 20 saves 0.6 ms at the high stands, 0.36 ms at the low
   one, and nothing at the table. A stand spinning 45 to 180 degrees a
   second saves 0.3 to 1.0 ms. At 360 and 720 the cut ran faster in 7
   of 8 pairs of runs, and runs at the low stand varied by up to 2.7 ms
2. Still frames cost the CPU what they did. Turning adds 0.05 to 0.3 ms
   a frame. Its worst frame took 3.8 ms, under the 4.9 ms that every
   box's worst frame took at the low stand
3. No frame waited on a sort at a slack of 20, up to 720 degrees a
   second. At 10 one frame did. A slack of 10 saves about 0.1 ms more,
   and 40 saves less. The slack stays at 20
4. Under the default budget the high stands rest at the least rung 0.1
   to 0.3 ms under the aim. The low stand rests at a finer rung
5. The desktop's 18 check images match the build before the cut byte for
   byte
6. A place set the lead at the high stand in the headset. The lead
   turned fast every way, saw no block show late at the edges, and said
   it looks great

## A jump into a costly view, again, 2026-12-12

On 2026-12-10 a jump from a view at its best into a costly one ran 1 to 4
s under 85 frames a second. The inset, the 7 ms aim, and the boxes left
out of view have cut the costly views since.

- Device, model, stands, and method: as in The boxes outside the eyes'
  fields
- The build: e57f7963, with no property set
- Each pin holds 27 s. The budget at each table pin rises to the best
  rung, a part of 1 and a detail of 1, before the next pin jumps
- A pin that jumps returns the budget to its start, a part of 0.7 and a
  detail of 1.4, as a jump of the controls does. The probe of 2026-12-10
  kept the best rung
- Frames a second and app GPU ms are VrApi's, one count a second, from
  the second the jump lands in

| Jump | Frames a second | App GPU ms | Seconds under 85 |
| --- | --- | --- | ---: |
| Table to high, first | 90, 83, 82, 90 | 4.5, 10.5, 7.6, 7.7 | 2 |
| Table to high, second | 90, 83, 84, 90 | 3.5, 10.4, 7.6, 7.6 | 2 |
| Table to high, third | 91, 82, 80, 86, 90 | 3.2, 10.5, 10.4, 7.7, 7.7 | 2 |
| Table to low, first | 91, 89, 90 | 3.3, 7.6, 7.5 | 0 |
| Table to low, second | 90, 91, 90 | 3.4, 8.2, 8.1 | 0 |

At rest the table takes 3.1 to 3.6 ms at the best rung. The high stand
takes 6.6 to 7.1 at the least rung and the low stand 6.6 to 7.1 at a part
of 0.625 and a detail of 2.

**Outcomes.**

1. A jump from the table to the high stand runs 2 s at 80 to 84 frames a
   second. The high stand takes 10.4 to 10.5 ms at the start, where the
   jump lands
2. A jump from the table to the low stand holds 89 to 91 frames a second

## A cut on late frames, 2026-12-12

The budget watches when the runtime shows each frame. A frame shows late
where it shows two or more display periods after the one before. Once 3
of the last 45 frames show late, the budget deepens its cut as for a
reading of the least time the late frames took. A frame that shows n
periods on took n - 1 of them at least. The next reading moves nothing.
`late_frames` and `late_window` set the 3 and the 45.

- Device, model, stands, and method: as in A jump into a costly view,
  again
- The builds: e57f7963 with the cut, not yet checked in, against
  e57f7963
- From the start: no property set. A jump lands at a part of 0.7 and a
  detail of 1.4
- From the best rung: `history_scale` 1 and `detail` 1 put the start on
  the best rung. A jump lands at a part of 1 and a detail of 1, as a turn
  from a cheap view into a costly one does

Frames a second, a count a second from the second the jump lands in, and
the seconds under 85:

| Jump | With the cut | Under 85 | Without | Under 85 |
| --- | --- | ---: | --- | ---: |
| From the start, table to high | 90, 84, 90 | 1 | 91, 84, 80, 89 | 2 |
| | 91, 85, 90 | 0 | 90, 91, 84, 80, 90 | 2 |
| | 90, 91, 85, 90 | 0 | 90, 91, 83, 82, 90 | 2 |
| From the start, table to low | 90, 90, 89, 90 | 0 | 91, 89, 90 | 0 |
| From the start, low to high spinning 90 degrees a second | 91, 90, 85, 90 | 0 | 91, 77, 77, 89 | 2 |
| From the best rung, table to high | 91, 82, 89 | 1 | 90, 91, 69, 56, 90 | 2 |
| | 91, 81, 89 | 1 | 90, 90, 66, 64, 90 | 2 |
| | 90, 81, 89 | 1 | 90, 90, 62, 71, 90 | 2 |
| From the best rung, table to low | 91, 85, 90 | 0 | 90, 81, 87, 90 | 1 |

Each jump's first cut on late frames came 0.10 to 0.14 s after it. From
the best rung a second cut followed 0.06 to 0.48 s later and took the
high stand to the least rung. The rests at both stands, a spin at each,
and a walk of 20 m a second made no cut past the one their jump made.
While the valley loaded, late frames cut the budget ten times in each
start. The budget returns to its start when the model lands.

**Outcomes.**

1. A jump into the high stand runs one second at 81 to 85 frames a
   second at most, from two seconds at 56 to 84. It drops about 5 to 9
   frames, from about 15 to 55
2. No rest, spin, or walk cut on late frames. The cut stays on by
   default at 3 of 45
3. A place set the lead at the high stand in the headset. The lead
   looked up at the sky and snapped down to the valley again and again,
   and said it felt great

## The inset's pipelines, 2026-12-13

Each pair of a view's eyes built its own pipelines for its boxes, its
glow, its bloom, and its history. The inset's pair now draws through the
eyes' pipelines and keeps its own buffers, textures, and bindings.

- Device and model: as in A budget that rises. The builds: this
  section's commit against bbdb5126
- Method: `tyt vxl dev quest starts` loads the valley from its baked
  file five times a batch. Batches alternate the inset, which the gallery
  draws by default, with `--insets false`

Baked loads in ms:

| Build | Inset | Loads | Median |
| --- | --- | --- | ---: |
| bbdb5126 | On | 5621 to 5879 | 5681 |
| bbdb5126 | Off | 4552 to 4722 | 4639 |
| bbdb5126 | On | 5586 to 5957 | 5672 |
| bbdb5126 | Off | 4561 to 4672 | 4581 |
| Shared | On | 4589 to 4711 | 4624 |
| Shared | Off | 4462 to 4613 | 4509 |
| Shared | On | 4410 to 4641 | 4516 |

The GPU held 1,489 to 1,500 MB at its most with the inset in both builds
and 1,628 to 1,636 MB without it. The desktop's check images stay the
same byte for byte, 18 of 18.

**Outcomes.**

1. A load with the inset takes what one without it takes. The inset's
   second is gone

## The structures' thread, 2026-12-13

The mirror rays' structures build on a thread of their own while the
view makes its pipelines and its bind groups. The thread submits
through the queue's gate. The view joins the thread before it returns.
Before the queue had a gate, the same thread died in one of three starts
in The mirror rays' structures in batches.

- Device and model: as in A budget that rises. The builds: this
  section's commit against 5b28cb46
- Method: `tyt vxl dev quest starts` loads the valley five times a
  baked batch and four times a built batch, with the inset. Batches
  alternate the builds. Each start keeps its whole log

Loads in ms:

| Build | Load | Loads | Median |
| --- | --- | --- | ---: |
| 5b28cb46 | Baked | 4469 to 4744 | 4614 |
| Thread | Baked | 3524 to 3638 | 3530 |
| 5b28cb46 | Baked | 4573 to 4696 | 4659 |
| Thread | Baked | 3339 to 3532 | 3400 |
| Thread | Built | 49645 to 50049 | 49672 |
| 5b28cb46 | Built | 50203 to 50822 | 50390 |
| Thread | Built | 49697 to 50125 | 49883 |

The GPU held 1,488 to 1,508 MB at its most in every batch. The app's
resident memory peaked at 1,013 to 1,048 MB baked in both builds and at
1,210 to 1,236 MB built with the thread, from 1,239 to 1,261. No log
holds the race's signs: the runtime's failed submit, the GPU's
timestamp error, a lost device, or a fatal signal. The desktop's check
images stay the same byte for byte, 18 of 18. Off the face, captures of
the high stand differ from the build before's by 29 to 31 of 9.1 million
pixels past 2%. Two runs of the build before differ by up to 1,000.

**Outcomes.**

1. A baked load takes 1.2 s less, and a built load about 0.6 s less
2. All 32 starts land, 12 of them built

## Compacted structures and a pipeline cache, 2026-12-13

The structures' thread builds each batch of BLASes, waits on it, then
compacts the batch and waits on the copies. The view fills the TLAS's
instances with the compacted BLASes and builds the TLAS once it joins
the thread. A trial on wgpu 30.0.1 hung a load in The mirror rays'
structures in batches. The crates build on wgpu 31.0.1, which holds the
fix.

- Device and model: as in A budget that rises. The builds: this
  section's commit against 74f6ffd7
- Method: `tyt vxl dev quest starts` loads the valley five times a
  baked batch and four times a built batch, with the inset. `tyt vxl
  dev quest time` holds each of three stands for 20 s under
  `--profile quest-ab-timing`. Batches and frame runs alternate the
  builds

Loads in ms:

| Build | Load | Loads | Median |
| --- | --- | --- | ---: |
| 74f6ffd7 | Baked | 3543 to 3696 | 3558 |
| Compacted | Baked | 3587 to 3687 | 3665 |
| 74f6ffd7 | Baked | 3603 to 3651 | 3632 |
| Compacted | Baked | 3615 to 3736 | 3688 |
| Compacted | Built | 55387 to 55654 | 55462 |
| 74f6ffd7 | Built | 55113 to 55531 | 55312 |
| Compacted | Built | 55174 to 55779 | 55232 |

The GPU's memory in MB:

| Build | At most, baked | At most, built | Once loaded |
| --- | ---: | ---: | ---: |
| 74f6ffd7 | 1,492 to 1,523 | 1,500 to 1,503 | 1,516 to 1,532 |
| Compacted | 1,037 to 1,109 | 1,049 to 1,078 | 1,008 to 1,016 |

A frame on the GPU, p50 in ms, two runs a build:

| Stand | 74f6ffd7 | Compacted |
| --- | --- | --- |
| High | 11.80 to 11.85 | 11.73 to 11.86 |
| Inside, 1340 80 1310 | 8.13 to 8.23 | 8.11 to 8.22 |
| Table | 2.53 to 2.57 | 2.55 to 2.62 |

No log of the 26 starts holds the queue race's signs. The desktop's
check images stay the same byte for byte, 18 of 18, in six runs of six.

A pipeline cache came next as a throwaway build. It read and wrote the
driver's cache in the app's files on Quest, 312 KB for the valley. A
baked load took the same time with a warm cache: 3.42 to 4.06 s without
it and 3.58 to 3.79 with it. Timings logged inside the view's build
show why, in s:

| Cache | Before the TLAS | TLAS's start | Pairs | Wait on thread | Thread |
| --- | ---: | ---: | ---: | ---: | ---: |
| Cold, 2 starts | 1.11 to 1.20 | 0.36 to 0.41 | 1.33 to 1.37 | 0.07 to 0.11 | 1.45 to 1.53 |
| Warm, 4 starts | 1.05 to 1.24 | 0.36 to 0.44 | 0.03 to 0.04 | 1.36 to 1.44 | 1.44 to 1.53 |

**Outcomes.**

1. Compaction gives back about 500 MB of the GPU's memory once loaded.
   A baked load takes about 0.1 s longer, and frames take the same
2. A warm cache cuts the pairs' pipelines from 1.35 s to 0.04 s. The
   view then waits on the structures' thread for the same time, so the
   load ends no sooner. The cache did not land
3. The thread starts 1.5 s into the view's build. A thread that starts
   before the view's first steps would leave the pipelines on the
   load's longest path, where a cache shortens it

## A pipeline cache and an early structures' thread, 2026-12-13

The structures' thread now starts once the view lists its boxes, ahead of
the pages, the lit words, and the box lists. The pairs' pipelines then
end the load's longest path. The Quest app saves the driver's pipeline
cache in its files after each load, and the next start builds its
pipelines through it. A baked file holds its quads ahead of its lit words
because the view asks for them first.

- Device and model: as in A budget that rises. The builds: this
  section's commit against 39829b12
- Method: `tyt vxl dev quest starts` loads the valley from its baked
  file with the inset, three times with 39829b12 and then four times
  with the pair. The pair's first start finds no cache

Loads in ms:

| Build | Cache | Loads | Median |
| --- | --- | --- | ---: |
| 39829b12 | None | 3484 to 4032 | 3535 |
| The pair | Cold, 1 start | 3426 | 3426 |
| The pair | Warm, 3 starts | 2653 to 2812 | 2712 |

The most memory a start held, in MB:

| Build | GPU | Resident |
| --- | ---: | ---: |
| 39829b12 | 1,069 to 1,076 | 999 to 1,004 |
| The pair | 1,073 to 1,096 | 1,088 to 1,187 |

The desktop's check images stay the same byte for byte, 18 of 18, from a
build and from a baked file the pair wrote.

**Outcomes.**

1. A warm cache cuts a baked load by about 0.8 s. The cache's file takes
   312 KB
2. A start with no cache loads in about the time it took before
3. A load holds 90 to 180 MB more resident memory at its most

## B3, the box raster at p99, 2026-12-13

The box raster against B3's line: 3.5 ms or less at p99 on S1 and S5 at
the default size and level 4, with no stale frames the app causes.

- Device: as in wgpu 31.0.1. GPU level 4 at 90 Hz, with the headset off
  the face
- The build: 5f864788. A bench scene draws as the `quest-scene` profile
  has it: every voxel at every pixel, with no history and no foveated
  inset. The default size is the runtime's recommended 1680 by 1760 an
  eye, and `--scale 0.8` gives 1344 by 1408
- Method: each run starts the app on one scene and skips its first
  window. A window holds about 7 s of frames. A range spans a run's five
  windows of the app's GPU frame time in ms
- CPU: the app's time to ready a view's frame, as a mean and a p99
- Stale: the stale frames VrApi logs for the app after the first window,
  about 34 s of them

| Run | GPU p50 | GPU p99 | CPU mean | CPU p99 | Stale |
| --- | ---: | ---: | ---: | ---: | ---: |
| S1 | 1.89 to 2.02 | 1.92 to 2.07 | 0.11 | 0.20 to 0.22 | 0 |
| S5, first run | 3.35 to 3.38 | 3.39 to 3.57 | 0.14 | 0.63 to 0.64 | 0 |
| S5, second run | 3.22 to 3.64 | 3.62 to 3.68 | 0.15 | 0.64 to 0.66 | 0 |
| S5, third run | 3.38 to 3.39 | 3.41 to 3.55 | 0.15 | 0.65 to 0.66 | 0 |
| S1 at 0.8 | 1.33 to 1.35 | 1.36 to 1.37 | 0.11 | 0.19 to 0.22 | 0 |
| S5 at 0.8 | 2.66 to 2.70 | 2.69 to 2.80 | 0.13 | 0.62 to 0.66 | 0 |
| S1 with the inset | 1.24 to 1.26 | 1.26 to 1.30 | 0.15 | 0.25 to 0.28 | 0 |
| S5 with the inset | 3.63 to 3.67 | 3.69 to 3.74 | 0.18 | 0.69 to 0.71 | 0 |
| S5 under a walk | 2.50 to 3.18 | 3.10 to 3.30 | 0.14 | 0.68 to 0.69 | 0 |
| S2 | 5.06 to 5.08 | 5.11 to 5.19 | 1.31 to 1.42 | 2.21 to 2.25 | 0 |
| S3 | 7.84 to 7.86 | 7.88 to 7.92 | 0.13 | 0.20 to 0.21 | 2 |
| S4 | 2.69 to 2.73 | 2.74 to 2.83 | 0.12 | 0.20 to 0.22 | 0 |
| S6 | 3.24 to 3.46 | 3.69 to 4.24 | 0.65 to 0.69 | 1.21 to 1.23 | 0 |

The walk, `--walk 0.1`, steps 0.1 m a second out from the scene's view
with a step's bob and a look of 60 degrees to each side. S1 leaves its
room within the run, so its walk is left out. A run's p50 moves with the
GPU's clock, which level 4 lets range from 545 to 640 MHz.

**Outcomes.**

1. S1 passes with room: 2.07 ms at p99 at the most
2. S5 sits on the line. Its p99 tops 3.5 ms in 9 of 15 windows, by up to
   0.18 ms, and its p50 runs 3.22 to 3.64. At 0.8 it takes 2.80 at most
3. No run of S1 or S5 logs a stale frame
4. The inset takes S1 0.65 ms and costs S5 0.3 because S5's cost goes
   with its boxes, which the inset draws in four views
5. S2 runs with LOD off as the stress test. S3 and S4 stay provisional
   until B6 and B7 set their rules. S3's glass takes 7.85 ms. S6 takes
   its refill and its moving runs each frame
6. Left out: level 5 with dynamic resolution, which a bench scene does
   not have, the rerun at 456 MHz, which waits on a goal for mixed
   reality, and the driver's counters

### S5's shading trims, 2026-12-14

The trims cut instructions from the surface shader and leave every check
image the same byte for byte:

1. The half vector's dot products come from the view's and the sun's
2. Schlick's fifth power takes three multiplies
3. GGX's distribution and Smith's visibility share one division
4. Selects pick the face and the hit's place across it

The floor's fragment drops from 515 to 483 instructions as the driver
counts them, and the pebbles' from 418 to 398. Three rounds on Quest as
in B3, with four windows a run, give these ranges in ms. The B3 build's
first S5 run on 2026-12-14 broke off in its last window and is left out.

| Run | B3 build p50 | B3 build p99 | Trims p50 | Trims p99 |
| --- | ---: | ---: | ---: | ---: |
| S5 | 3.36 to 3.42 | 3.42 to 3.66 | 3.23 to 3.33 | 3.28 to 3.61 |
| S1 | 1.89 to 1.96 | 1.92 to 2.08 | 1.87 to 1.93 | 1.88 to 2.04 |
| S2 | 4.97 to 5.12 | 5.01 to 5.18 | 4.90 to 5.05 | 4.94 to 5.12 |
| S4 | 2.70 to 2.75 | 2.72 to 2.85 | 2.62 to 2.67 | 2.64 to 2.74 |

**Outcomes.**

1. The trims take about 0.1 ms off S5, 0.08 off S4, and 0.06 off S2. S1
   holds
2. With the trims, S5's p99 tops 3.5 ms in 1 of 12 windows and runs 3.28
   to 3.48 in the rest. The B3 build tops it in 1 of 8 windows in these
   rounds
3. Lost: drawing the boxes without instancing, which tied, and drawing
   each pebble as its outline with a ray cast, which took 0.03 ms off S5
   on average but moved about 2 pixels of its image

## What shadows cost, for B5, 2026-12-15

B5 starts with a study of what the sun's shadows cost the box view and
what other lights would. The gallery's load line now reports the seconds
the view spent on its lit words and how many cells they hold.

- Device: Quest 3 at GPU level 4, off the face
- Build: main at 003fb48f with the load line
- The trial models load built, one after another, while the gallery draws
  the model before. Each fill paces its dispatches to leave the frames
  their time, so its wall time is what a refill would take at runtime
- The headset's trial models predated voxj's node `kind` and failed to
  parse. They were pushed again from voxel-creations before the run

**Fills while the headset draws.**

| Model | Cells | ms |
| --- | ---: | ---: |
| Knight | 3,184 | 12 |
| Cart | 35,542 | 16 |
| Chair | 135,896 | 28 |
| Well, the median of 35 | 174,576 | 49 |
| Dollhouse | 591,947 | 158 |
| Bridge, twice | 753,651 | 146, 369 |
| Chess set | 1,382,732 | 169 |
| The valley, built | 32,635,054 | 11,912 |
| The valley, read from its baked file | 32,635,054 | 465, 599 |

**Outcomes.**

1. A view that holds still, turns, or jumps costs the shadows nothing on
   Quest. The box view fills every record cell's corners as it builds, so
   B5's lines for steady views, turns, and teleports hold as it stands
2. The trial models over 100,000 cells fill at about 270 ns a cell while
   the headset draws, from 122 to 795. Before a session draws, the bench
   scenes filled at 14 to 68 (Shadow fill as casters move)
3. A sun that moves refills every cell. B5's line commits a step within
   30 frames. The median trial model's fill takes about 4 frames, the
   largest 15 to 33, and the valley's about 1,000
4. S6's movers take 1.1 to 1.2 ms a frame against the 1.0 ms line, as
   step 14 left them
5. Each shadowed light holds a word for each cell, 131 MB for the valley's
   sun
6. The box view shades a scene's first directional light and its
   hemispheres. It drops point and spot lights and a second directional
   light without an error, and casts the sun's shadow per corner whatever
   the light's granularity

## The sky at the sky stand, for the voxel sky, 2026-12-15

The [voxel sky plan](../../../closed/voxel-sky/README.md)'s Quest step times the sky
over the valley from the `sky` stand, which looks up the river with the
sky over most of each eye. The project lead fixed the line at 0.3 ms for
both eyes over the same view without a sky.

- Device: Quest 3 at GPU level 4, off the face
- Build: main at 65994e7e with uncommitted lamp work that leaves the sky's
  path as it is
- Line: `gallery --profile quest-ab-timing` at the pinned `sky` stand,
  which holds the history at 0.7 of the eyes' size and the detail at 1.4.
  The sky draws at the eyes' whole size
- The sky files on the headset were version 1 and failed to parse. They
  were pushed again from voxel-creations before the run

**The app's GPU time a frame, p50.**

| Sky | ms | Over no sky |
| --- | ---: | ---: |
| None, twice | 5.18, 5.17 | |
| The valley's noon cube and its sun, twice | 6.37, 6.36 | 1.19 |
| The same sky as an equirectangular image | 6.76 | 1.58 |
| One color, `#9EC6EA`, with no sprite | 6.14 | 0.96 |

**Outcomes.**

1. The valley's sky costs 1.19 ms, four times the 0.3 ms line
2. The pass costs most of it. A sky of one color reads a single pixel and
   still costs 0.96 ms, so the cube's texture and the sun add 0.23
3. The equirectangular image costs 0.39 ms more than the cube
4. Every run held 90 fps

## Still point and spot lights, 2026-12-15

The box view now draws still point and spot lights with their corner
shadows. The torch hall holds 12 torches in a stone hall of 5 cm voxels,
each reaching 3 m. A tile it lights takes 3.8 torches on average and 6 at
most.

- Device: Quest 3 at GPU level 4, off the face
- Build: main at eb86cc23, and its parents for the rows before it
- The bench's `scene` profile: full size, every voxel at every pixel, no
  history. GPU p50 in ms

| Version | Shadowed | Unshadowed | Dark |
| --- | ---: | ---: | ---: |
| First cut | 11.1 | 10.4 | 3.0 |
| Lights skipped past their range, behind a face, or outside a cone | 8.7 | 8.7 | 3.0 |

Probes on the second row's shadowed hall, each dropped after its run:

| Probe | ms |
| --- | ---: |
| The light code compiled in and never run | 3.4 |
| The tile's list found, its loop skipped | 4.0 |
| A loop of the position's loads and the window alone | 7.3 |
| Diffuse light alone, no GGX | 8.4 |
| The light and cone terms as constants | 8.7 |
| Each light's terms copied into its tile's list | 8.7 |
| The loop bounded at 8 | 8.7 |
| Shading after the march's loop | 9.2 |

**Outcomes.**

1. A light that reaches every pixel costs about 1.5 ms at full size.
   Shadows add 0.1 ms
2. The GPU's counters show the same 15.2 million fragments a frame with
   and without the lights. The lights add about 145 instructions a
   fragment with no spills and 94% L1 hits. The cost follows the
   instructions: fewer loads or load hops leave it in place
3. Shading after the march's loop slows the dark hall, S1, and S5 too, so
   the march keeps shading inside its loop

## The sky's cost cut at the sky stand, 2026-12-15

Three lossless changes to the box view cut what
[the sky at the sky stand](#the-sky-at-the-sky-stand-for-the-voxel-sky-2026-12-15)
costs:

1. The shader reads a cube background through WebGPU's cube lookup and a
   nearest sampler in place of its face and pixel math
2. Under a history, the scene draws the sky's backdrop behind glass alone,
   because the settle draws the sky wherever no box drew
3. The settle of a scene that doesn't glow leaves the halo out

- Device: Quest 3 at GPU level 4, off the face
- Build: main at 64756aab with each change on the one before
- Line: `gallery --profile quest-ab-timing` at the pinned `sky` stand,
  with and without the sky
- Each build alternated with main in a sitting of its own

**The app's GPU time a frame over the same view without a sky, p50.**
Means of 9 windows.

| Build | ms | main's in the same sitting |
| --- | ---: | ---: |
| The cube through WebGPU's lookup | 0.73 | 1.20 |
| And the backdrop behind glass alone | 0.55 | 1.11 |
| And no halo where nothing glows | 0.42 | 1.22 |
| The same, two more sittings | 0.33, 0.36 | |

Probes on the last build, each dropped after its run:

| Probe | ms | The build's |
| --- | ---: | ---: |
| No backdrop behind glass | 5.64 | 5.65 |
| The backdrop drawn in the first glass pass | 6.04 | 5.65 |
| The sprite loop compiled out | 5.56 | 5.65 |

**Outcomes.**

1. The sky costs 0.33 to 0.42 ms, down from 1.11 to 1.22. The sky still
   misses the 0.3 ms line. Every sky view on the Mac matches main's byte
   for byte
2. The backdrop behind glass shades no fragment at the stand. Its pass
   costs about 0.03 ms a pair. As a second draw in the first glass pass,
   the backdrop cost 0.4 ms more
3. The build with the sprite loop compiled out puts the sprites' cost at
   0.09 ms at most. On the build before, turning the sun's sprite off at
   run time saved nothing
4. In a trace of the last build, the settles of the two pairs of eyes
   carry 0.11 ms of the sky's cost, and the glass passes carry 0.06
5. Headset captures differ from main's along the edges of the sky's
   pixels, the sun's sprite among them. Two captures of one build differ
   about as much, because the compositor's warp moves between captures

## Baked point and spot lights, 2026-12-16

Each point or spot light now takes a shading in the box view's options:
per pixel as before, or baked. A GPU pass at load bakes a baked light's
diffuse part at each face corner. A fragment mixes its face's four
corners. A tile keeps baked words only for the faces its baked lights can
light: the faces onto a cell that is not opaque, in front of a light and
within its range.

- Device: Quest 3 at GPU level 4, off the face
- Build: main at 9f4300d1, the torch hall of
  [Still point and spot lights](#still-point-and-spot-lights-2026-12-15)
- The bench's `scene` profile. GPU p50 in ms over 8 windows in 2 rounds

| Torches | GPU ms |
| --- | ---: |
| Dark | 2.97 to 3.01 |
| Per pixel | 8.65 to 8.75 |
| Baked | 4.22 to 4.31 |

On the Mac, `view-check` at 512 by 512 puts these shares of pixels past 8
levels from the reference:

| Scene | Per pixel | Baked |
| --- | ---: | ---: |
| Torch hall | 0.009% | 0.311% |
| Torch hall, unshadowed | 0.010% | 0.554% |
| Room | 0.003% | 0.196% |
| Spot room | 0.045% | 2.657% |

**Outcomes.**

1. Baked, the torch hall's 12 torches cost 1.25 ms over the dark hall in
   place of 5.7. The probe of 2026-12-15 that found the tile's list and
   skipped its loop took 4.0 ms, so the corners' reads add about 0.25 ms
   past the lookup
2. Lights shaded per pixel draw the room, the spot room, and both torch
   halls byte for byte as before. The 13 check images match too
3. The baked torch hall matches the per-pixel one by eye. The spot room's
   coarse cells show its cone's edge as diamonds where a face mixes its
   corners
4. The torch hall's lamp words grow from 3.2 MB to 5.5 MB. Words for all
   24 corners of every record cell took 25.8 MB
5. The corners' fill takes 26 to 30 ms on the Mac with the bake and
   without it

## Lamp lists from tile heads, 2026-12-16

A tile now finds its lamps from two head words just before its lit words:
the first of its baked words, then its list's first word. The vertex stage
reads the heads and hands them to the fragments with the tile's other
words. The fragments no longer probe a hash table.

- Device: Quest 3 at GPU level 4, off the face
- Build: main at 115aff4c against d3e4f4dd's hash table, installed in turn
  within each round
- The bench's `scene` profile. GPU p50 in ms

| Line | Rounds | Hash table | Tile heads |
| --- | ---: | ---: | ---: |
| Torch hall, baked | 2 | 4.29 to 4.53 | 3.88 to 4.04 |
| Torch hall, per pixel | 1 | 8.72 to 8.74 | 8.16 to 8.19 |
| Torch hall, dark | 1 | 3.00 to 3.05 | 2.81 |
| S5 | 2 | 3.31 to 3.40 | 3.33 to 3.39 |

Each variant below lost and was dropped after its runs. Main's hash table
ran 4.14 to 4.66 ms baked across the same sittings:

| Variant | Baked | Per pixel |
| --- | ---: | ---: |
| The fragment reads one head word, the list's | 4.82 to 5.13 | 8.25 to 8.34 |
| That read before the sun's light | 5.12 to 5.28 | 8.43 to 8.45 |
| That read after the reflection | 4.70 to 4.84 | 8.18 to 8.22 |
| That read inside a loop of one trip | 4.49 to 4.65 | |
| That read, the table's words still laid out | 4.77 to 4.92 | |
| The table's probe, the heads laid out | 4.16 to 4.63 | 8.72 to 8.75 |
| The fragment reads two head words | 4.53 to 4.86 | |
| The vertex stage reads one head word | 4.12 to 4.40 | 8.29 to 8.30 |

**Outcomes.**

1. Heads that the vertex stage reads take 0.4 ms off the baked torch hall
   and 0.55 ms off the per-pixel one. Every lamp scene draws byte for byte
   as before under both shadings and a mix of them. The 13 check images
   match too
2. A head read in the fragment slowed the baked hall by about 0.5 ms. The
   driver counts 718 instructions in that shader against the table's 781,
   with the same 9 registers. The GPU's shaders stalled 13.7% of the time
   against 3.3%. Because the same read inside a loop of one trip ran near
   the table's time, the cost lies in how the driver schedules the read
3. S5 and the dark hall hold no lamp and lose nothing
4. The torch hall gains 628 cell words, two for each placed tile. It
   loses about 2,500 lamp words as the table goes
5. A baked file keeps its format. A baked load writes the heads


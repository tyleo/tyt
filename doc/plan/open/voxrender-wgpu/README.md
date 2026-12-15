# voxrender-wgpu plan

Status: **open.** Opened 2026-10-04 after the
[research](reference/research.md). The steps live in
[checklist.md](checklist.md). Code-level choices are logged in
[implementation-decisions.md](implementation-decisions.md). Measurements go in
[benchmarks.md](reference/benchmarks.md). The
[contract](../../../ref/render/contract.md) holds the render rules. The
[follow-ups plan](../voxel-rendering-followups/README.md) points here.

## Goal

Draw the render scene in realtime in VR, on phones, and on desktop, at a cost
that grows with pixels and never with voxels. A giant scene then needs no
tuning once it holds the frame rate. Meta Quest 3 is the hard target. It must
draw both eyes at 90 Hz with voxels fine enough to read up close. Looking good
in the headset is the bar.

`voxrender-wgpu` draws into a texture the caller owns and has no window. An
engine above it owns OpenXR.

## Priority

The VR experience comes first. The research's
[Priority](reference/research.md#priority) section ranks the goals and says
what an over-budget frame gives up. Every decision below follows that ranking.

## Measure first

The research found that a full-density march on Quest 3 likely falls about 3x
short of the frame budget. The finding rests on estimates. Nobody has measured
our walk on the device, so this plan measures before it builds. The research's
section 7 lays out benchmarks B0 to B12, each with its setup, a pass or fail
threshold, and the action for each outcome. B3 was to pick the Quest front end
from five candidates. S9's runs picked it early. The box raster, B3's fragment
march over proxies, is the one arm under the 3.5 ms line on S1 and S5. The
project lead confirmed it on 2026-11-13. The steps that build the renderer
join this plan as they come up.

A benchmark that needs a contract rule gets the rule in the reference first. A
GPU tier is then judged against goldens the reference renders under that rule.

## Moving scenes

A game changes its scene every frame. Between two frames a caller can change
any placement's transform, which placements show, and any material's values.
The renderer takes each frame's scene as given and has no view of what drives
it. The [voxel animation plan](../voxel-animation/README.md)'s clips, physics,
and gameplay all arrive the same way. The work a change costs scales with what
changed and the light-space tiles under it, never with the scene. A material
change can move a placement between the opaque and transparent paths
(research 3.9).

B3 and B5 pick the design with motion in view. Both run the research's S6, a
moving scene the bench scripts without a clip format. The animation plan is
open and may still change when they run. S6 depends on none of its decisions.

## Crates

1. `voxrender` takes the contract changes, each in the step whose benchmark
   needs the change. It also holds the quantization code the reference and
   every GPU tier share. A consumer draws through its `Render` trait
2. `voxrender-cpu` holds the reference renderer
3. `voxrender-wgpu` is the GPU renderer. It holds B1's walk and the box
   raster's view, the models it loads, and their baked files, on a GPU
   device its caller opens. Its `fixtures` feature holds the bench scenes,
   and its `checks` feature holds the checks against `voxrender-cpu`. The
   name was free on crates.io as of 2026-09-27
4. `voxrender-bench` is new and unpublished. It holds the model gallery
   and the command line the bench apps share. The arms that lost were
   deleted after
   [their last commit](reference/benchmarks.md#the-arms-that-lost-2026-11-13)
5. `voxrender-bench-desktop` is new and unpublished. It draws and checks a
   view with no window on desktop and shows the gallery in one
6. `voxrender-bench-quest` is new and unpublished. It shows a view or the
   gallery as an OpenXR app on Quest

A tier turns off the contract features it cannot afford, and the reference
renders that tier's goldens with the same features off. `voxsurface`'s cull
knows transparency, so a raster arm can show the glass the reference renders.

## Decisions

1. The reference walks rays in integers. It runs the integer DDA of the
   research's
   [section 3.3](reference/research.md#33-exact-traversal-and-precision) on
   inputs that shared code quantizes once, so cell and face choices agree
   across GPUs. The GPU tiers run it in i32 alone, grid entry included.
   The goldens regenerate. Quest runs the integer walk too, because B1
   found its step under 1.25x a float step there
2. A tier matches the reference within reason. An input the GPU derives in
   f32, such as a shadow's start in another placement's grid, can flip a
   few samples. B1's line bounds the share. No tier takes 64-bit paths or
   special-case math to remove the last flips
3. Nothing enters `voxrender-wgpu` until a benchmark has picked it
4. A threshold is fixed before its benchmark runs. A changed threshold is
   logged as a decision before the run, never fitted to a result
5. The Quest benchmarks run on a retail Quest 3 in developer mode
6. The headset harness builds wgpu from the OpenXR session's Vulkan instance
   and device through wgpu-hal. bevy_mod_openxr runs the same pattern on Quest
7. The repo README's Development section lists the Android tools and the steps
   to install them by hand. No build script fetches or configures them.
   `voxrender-bench-quest`'s README holds the build and run commands
8. Phones come last. B12 and the phone half of B1 run when a device is at
   hand
9. One renderer serves desktop, Quest, and phones. A phone runs the box
   raster first. A second renderer needs a measured failure on a phone. This
   replaces the two phone tiers of the research's
   [section 3.14](reference/research.md#314-phones)
10. A fix that keeps the image exact comes before a lossy cut. A lossy cut is
    a property that is off by default. The render scale is one. Glass at half
    size would be another
11. `voxrender`'s perspective projection holds one set of values, the slopes
    of its four edges. The layers above map a field of view or a headset's
    eye into those slopes. The renderer never branches on how a view was
    given
12. A light's shadow granularity is the one setting for what its shadow
    costs. The contract takes no rule for lights that move every frame. A
    caller picks each light's granularity, such as `none` for a light that
    follows the head

## Out of scope

1. visionOS, until Metal ray queries are fixed
2. Async compute, mesh shaders, f16, and 64-bit atomics on Quest. Stock wgpu
   cannot reach them there

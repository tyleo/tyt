# Implementation decisions

Code-level choices a reviewer of the Rust would want explained, recorded as
they land.

## S1. Integer traversal

- `RenderRayWalk::new` takes one `RenderGridRay` per placement, in
  placement order. Primary rays come from `RenderGridViewRays` and shadow
  rays from fixed points on the face. `from_ray` quantizes a world ray for
  callers that hold one, such as `cast_ray`.
- The walk mirrors each axis the ray moves down, so it only steps up. A ray
  from outside starts one cell short of the face it enters through, which
  makes the entry an ordinary first step.
- Entry products and end cells use `i128`, so the walk is total over any
  `RenderGridRay`, whose fields are public. `GRID_RANGE_BITS` keeps the
  same values within `i64` for the GPU tiers.
- The error terms also give a hit's place across its face: `ONE * d` plus
  or minus a term before the step. `along` divides that once in `f64`.
  `point` rounds it, and a per-pixel shadow ray starts there.
- A point or spot light's ray comes from `toward`: the offset shifted right
  to 16 bits, ending where it reaches the light's coordinate on its major
  axis. A shift needs only a leading-bit count on the GPU, where a 64-bit
  division would not fit WGSL. The end replaces the `f64` distance cap, so
  `RenderRayWalk` lost `max_distance` and `cast_ray` filters by distance.
- A shadow ray's origin enters the other placements' grids through world
  space in `f64`. Only the hit's own placement starts from the exact fixed
  point. Exact origins across placements would need an integer map per
  placement pair, and no scene needs that yet.
- `ShadowTarget` stays in world space, and each sample quantizes the light
  into every placement's grid. That gives the same rays as a per-render
  table, which a GPU tier would upload instead.
- The largest corner component of a view's direction lands under 2^16 by
  `1 + (width + height) >> 12`, the most the steps' rounding can add. No
  pixel's direction exceeds 2^16.
- Halves round away from zero, so mirrored inputs quantize mirrored.
- A point out of range errors as `GridRange` where it is quantized, so
  `shade_ray`, `shade_hit`, and `shadow_factor` return `Result`.
- The goldens regenerated. 15 of 28 moved, each on at most 10 pixels and
  by at most 1/255 per channel:
  1. glass per-pixel, per-face, and per-corner
  2. l-shape per-pixel, per-face, and per-corner
  3. room, all four
  4. spot-room, all four
  5. two-placements per-corner

## S2. Desktop harness and primary ids

- The scene builders live in `voxrender::fixtures`, compiled under
  `any(test, feature = "fixtures")`. `bar_scene` and `check_goldens` stay
  test-only because they need `RenderRay` under `cpu` and the `png`
  dev-dependency. `precision_view_scene` holds the precision-sim's ten
  views as the scene's views.
- `GRID_RANGE_BITS` also bounds a grid's sides, so a hit point anywhere in
  its grid fits i32. That replaces S1's `i128` entry: grid rays and hit
  points hold i32, the walk computes in i64, and
  `RenderGridRay::in_range` states what the walk asserts on each ray.
- `RenderViewRays::to_grid_rays` and `RenderGridRay::from_ray` take the
  grid's bounds for the mirror check. `to_grid_rays` rejects far corners in
  f64 before their steps could overflow, and the integer corners settle the
  range's edge.
- A view's steps round their guard bits off halves up rather than away from
  zero. The bench then splits each step into whole units and a fraction
  under 2^12. The GPU sums the units with wrapping i32 and rounds only the
  fractions, whose sum stays under 2^27, which matches the reference
  exactly. No golden moved.
- `RenderGridViewRays`' fields are public so a GPU tier can upload them.
- `voxrender-bench` is binary-only. `first_hit.wgsl` writes each pixel's
  placement index, voxel id, and face. Placements merge by f32 distance,
  with ties going to the earlier placement as in the reference. A cell
  holds its material id plus one, so the shader finds the first hit by
  material change alone and needs no opacity.
- naga's Metal backend casts signed adds and multiplies through unsigned
  types, so the wrapping the entry relies on holds there.

## S3. The CPU renderer gets its own crate

- `voxrender` keeps every quantization type and function public and
  ungated because `voxrender-cpu` and every GPU tier share them.
  It no longer depends on `voxsurface`.
- `Render`'s default implementation cannot live beside the trait because
  `voxrender-cpu` depends on `voxrender`. voxsmith's `DependenciesImpl`
  implements it over `voxrender-cpu`, as it does `EncodePng` over `png`.
- voxsmith's `impl` feature pulls in `voxrender-cpu` even without `render`.
  Cargo cannot enable a dependency only when two features are both on. The
  default features hold both.
- The goldens and `test_utilities` moved with the renderer. The
  `VOXRENDER_UPDATE_GOLDENS` variable kept its name.

## S4. Shadow bits and B1 on this Mac

- A shadow bit records whether a corner's shadow ray meets any surface or
  starts inside a live cell. Glass clears the bit, so B1 checks which cells
  the ray visits and leaves the throughput to shading.
- Every light but the hemisphere casts the bits, at every corner, whatever
  its granularity. Bit 1 of a corner picks the face's far edge on `u` and
  bit 2 on `v`, the same on every face.
- `voxrender-cpu` exports `shadow_rays` and `ShadowTarget`, so the bench
  builds the reference's shadow rays from the reference's code.
- The shader carries a start into another grid through the placements'
  positions, rotations, and scales in f32, as the reference does in f64.
- The GPU's `toward` wraps an offset past 2^31, about 1.3 km at 1 cm
  voxels. Its end cell takes the entry's f32 guess and wrapping remainder.
  No B1 scene needs the correction there: disabling it changes nothing.
- The float walk runs over the integer walk's quantized inputs, which a
  Quest fallback would share. Only the traversal differs, so its flips are
  what Quest's goldens would tolerate.
- `precision_lights` holds the simulation's eight suns and two point
  lights. The S1 corner test and `precision_shadow_scene` share them. The
  scene's floor is a second placement, so its shadow rays also walk the
  cells' grid.

## S5. Quest harness and B0

- Gradle and cargo-ndk build the APK. cargo-apk last released in 2023 and
  xbuild in 2022. Gradle is Android's official build. It takes the Khronos
  loader as a Maven dependency.
- The SDK installs through Google's Android CLI because Google deprecated
  `sdkmanager`. The build never runs `cmdline-tools`, so no step installs
  it.
- Each tool installs by its maintainer's recommended route. Gradle comes
  from the checked-in wrapper.
- The Gradle task that runs cargo-ndk sets `ANDROID_NDK_HOME` from the
  build's `ndkVersion`. A shell profile never pins a repo's NDK.
- The Quest app lives in its own crate, `voxrender-bench-quest`, a
  `cdylib` that exports `android_main`. The desktop bench then never links
  openxr, ash, or android-activity. The crate compiles only for Android,
  so the pre-commit hook lints it with `--target aarch64-linux-android`
  when a commit touches it.
- The runtime creates the Vulkan instance and device through
  `XR_KHR_vulkan_enable2` from wgpu-hal's instance extensions, device
  extensions, and features. wgpu takes ownership of both. The app asks for
  Vulkan 1.1, the version that made multiview core.
- wgpu wraps each swapchain image with a no-op drop callback, so the
  runtime keeps the image. The wrap starts it as a color target because
  OpenXR hands out color images in `COLOR_ATTACHMENT_OPTIMAL` and takes them
  back in that layout.
- The swapchain takes the runtime's first sRGB format among
  `R8G8B8A8_SRGB` and `B8G8R8A8_SRGB`.
- A frame submits no layer until the views' orientations are valid. The
  runtime rejects a projection layer with untracked poses.
- The manifest sets `hasCode="false"`, and `android.builtInKotlin=false`
  keeps AGP 9 from adding the Kotlin standard library. The Khronos loader's
  AAR holds no Java.
- The manifest declares hand tracking as optional, so the headset launches
  the app without controllers. The bench takes no input.
- B0's probe logs one `b0` line per result. The startup results come before
  the session runs. The visibility mask and the frame times need a running
  session.
- The app asks for 90 Hz through `XR_FB_display_refresh_rate`, the rate the
  frame budget assumes. The runtime starts at 72 Hz.
- The compositor and app GPU times come from `XR_META_performance_metrics`,
  sampled after each rendered frame. Sampling skips 300 frames and reports
  p50 and p99 over each window of 600 after them. For about six seconds
  after launch the compositor draws extra layers. The first window can
  overlap them.
- Each indirect draw runs beside a direct draw of the same triangle, so a
  blank target points at the indirect call instead of the harness.
- Each swapchain format is tried three ways: attachment usage alone,
  OpenXR's storage and mutable-format usage, and Vulkan's flags through
  `XR_META_vulkan_swapchain_create_info`.
- The visibility mask is probed once the session gains focus and again
  whenever the runtime says it changed.
- A Vulkan feature struct joins the query chain only when the device lists
  its extension.
- Timed runs pin the GPU with `adb shell setprop debug.oculus.gpuLevel 4`.
  VrApi held level 4 at 545 MHz through B0's measured frames.
  `XR_EXT_performance_settings` offers only hints that the runtime's clock
  throttling treats as a baseline. The app logs the property's value with
  its frame times.

## S6. B1 on Quest

- `voxrender-bench` is a library. A benchmark takes a `Gpu` holding the
  caller's adapter info, device, and queue, and returns its report.
  `voxrender-bench-desktop` holds the CLI and opens a headless device.
  `voxrender-bench-quest` passes the OpenXR session's device. One desktop
  binary serves macOS, Windows, and Linux because wgpu picks each one's
  backend.
- `voxrender-wgpu` starts at S6 with B1's walk in `first_hit.wgsl`.
  `trace_hits` uploads a scene, traces a view, and reads back each pixel's
  `PixelHit`. B1's desktop half picked the integer walk. The float
  walk comes along because decision 1 can still make it Quest's walk.
  B1 judges both from `voxrender-bench`, so the benchmark crate holds only
  the reference side and the report.
- `ShadowTarget` moved from `voxrender-cpu` to `voxrender` because the GPU
  tier must not depend on the reference. `RenderLight::shadow_target` and
  `RenderViewRays::to_scene_grid_rays` hold the setup the reference, the
  GPU tier, and the bench each repeated. The reference's `render` now uses
  `to_scene_grid_rays`. No golden moved.
- B1's report lists the first mismatching pixels of each scene and walk.
  They went to stderr before, which Android drops.
- The Quest app runs B1 before it opens the session, at the desktop run's
  256 by 256 pixels. The reference renders on the headset, so the app reads
  no files. The app logs the report one line at a time because logcat cuts
  long messages.
- The Adreno 740's shader compiler, version E031.50.14.00, segfaults in
  `vkCreateComputePipelines` on a dynamic index into a bool vector. A
  bisect on the headset traced it to `entering[a]` and `flip[axis]`, and
  naga's runtime checks played no part. `first_hit.wgsl` tests the integer
  components instead. The output on this Mac did not change.
- android-activity catches a panic in `android_main` and finishes the
  activity. The default hook's message reaches no log, so the app sets a
  hook that logs it.
- Gradle's `cargoNdk` task always runs and leaves change tracking to cargo.
  Its inputs had covered only the app crate, so a change in
  `voxrender-bench` or `voxrender-wgpu` left the APK stale.
- `HitTrace` replaced `trace_hits`. It uploads a scene and a view's rays
  once. `dispatch` records the walk into the caller's pass, and `trace`
  walks once and reads back the hits.
- `B1Timer` in `voxrender-bench` times B1's kernels. The Quest frame loop
  and the desktop's `b1-times` drive it. Each pass times one kernel over
  both eyes at the eye resolution, and the passes cycle through six
  kernels:
  1. the integer and float walks over the far wall scene 8 cells deep
  2. the same walks 16 cells deep
  3. the i32 and f32 dependent chains
- The first 300 passes warm up. A window holds 600 passes per kernel and
  reports each kernel's p50 and p99.
- The far wall scene views an empty grid from inside, so no ray enters
  from outside. It has no lights, so the walks trace primary rays alone.
  The step ratio divides the walks' growth from 8 to 16 cells deep, which
  cancels each pixel's setup and output. On this Mac a walk's time grows
  linearly with depth.
- The chain runs 64 links of an add, a compare, and a select per
  invocation, one invocation per pixel. It stores only on an end that never
  comes, so it stays ALU-bound.
- Metal shows a pass's timestamps to a resolve only once the pass's command
  buffer completes. A resolve in the same command buffer read the slot's
  previous pass. A slot now resolves in its own submit after
  `on_submitted_work_done` reports its pass.
- Metal overlapped consecutive passes that wrote separate buffers, which
  inflated each pass's time. The timer records nothing while its last pass
  runs. An unpaced desktop loop still inflated times by about 20% and
  doubled p99, so `b1-times` waits for each submit to finish.
- The Quest device requires `TIMESTAMP_QUERY`, which B0 listed.
- The first Quest timing put the integer step at 2.75x the float step,
  while the i32 chain ran at 1.03x the f32 chain. The step's cost came from
  its code. Both walks now pick the axis, step the cell, and update the
  error terms or `t_max` with vector selects, with no dynamic index. Each
  steps its cell's voxel id by a per-axis stride. Only a hit computes its
  position and distance. B1's report on this Mac did not change.
- With decision 1 settled, the float walk left `voxrender-wgpu` for
  `voxrender-bench`, which traces it for B1's record. `integer_walk.wgsl`
  holds the integer walk. `HitTrace::with_walk` appends another walk's
  WGSL to `first_hit.wgsl` in its place. `GpuWalk` is gone. B1's report on
  this Mac did not change.

## S7. Bench scenes and the per-object structure

- The research's five scenes live in `voxrender-bench`, built from
  `voxrender`'s fixtures and generators seeded by a cell hash. Each has
  90-degree eye views at head height:
  1. S1 art room: a 3 m room of 2 cm voxels open on two sides, with 1 cm
     props, seen at arm's length over its table and from a fitted
     orthographic view
  2. S2 city: 16 by 16 blocks in 1025 placements, buildings of 25 cm voxels
     scaled by up to a fifth, trees of 10 cm, and cars of 5 cm. Every fifth
     building and ninth car turns freely. Seen from a street and from the
     air
  3. S3 greenhouse: a 6 m frame of 2 cm voxels glazed with 84 overlapping
     panes, alternate panes a voxel further out and the roof's tilted 3
     degrees, with 1 cm plants inside
  4. S4 foliage: picket fences one voxel wide on one-voxel gaps, one of them
     at 33 degrees, sparse bushes, and sparse tree crowns
  5. S5 grazing floor: 20.48 m of 2 cm tiles four voxels deep. Its second
     view is orthographic, 4 m across, 10 degrees above the floor, because
     a view fitted to the whole floor at that angle covers a tenth of its
     pixels
- The scenes join B1's ids run, which takes 28 s at 256 by 256 pixels on
  this Mac. Each scene's tests check that every view hits on at least a
  tenth of its pixels
- `voxrender-bench`'s `Tree64` builds one object's 64-tree into one word
  array. Its doc gives the layout. Choices beyond the checklist:
  1. A slot word tags its kind in its top 3 bits. An empty tile is word 0
  2. A node's child slots follow its two mask words, so a node holds no
     child pointer and takes 8 B plus 4 B per non-empty child
  3. A leaf's palette holds only the values its cells use
  4. The build errors when a material id or a word offset is past a slot's
     29 bits. The cell cap does not bound the offsets, since a thin object
     can take more words than cells
- The trees against the harness's dense u32 cells:

  | Scene | Cells | Live | Dense KiB | Tree KiB | 1, 2-bit leaves | Uniform children |
  | --- | ---: | ---: | ---: | ---: | ---: | ---: |
  | S1 art room | 3358318 | 187806 | 13118 | 126 | 4984, 650 | 496 |
  | S2 city | 673024 | 341997 | 2629 | 337 | 7394, 5702 | 1308 |
  | S3 greenhouse | 9727072 | 291502 | 37996 | 203 | 8821, 326 | 744 |
  | S4 foliage | 1729600 | 358049 | 6756 | 773 | 969, 23629 | 32 |
  | S5 grazing floor | 4194304 | 2952989 | 16384 | 2162 | 0, 65536 | 0 |

  None of the five has a uniform 16^3 tile or a 4 or 8-bit leaf
- The tree walk is `voxrender-bench`'s `tree_walk.wgsl`.
  `HitTrace::with_walk` takes the words a walk reads per object, and
  `dense_cells` gives the integer walk's. The integer walk's entry and error
  terms moved into `first_hit.wgsl`'s `enter` and `error_at`, which the tree
  walk shares
- A cell in a leaf takes one integer step. A cell in an empty or uniform
  region jumps to the first cell past the region's cube, cut to the grid:
  1. An f32 guess picks the face the ray leaves across and the cell on each
     other axis
  2. Each cell's remainder corrects it under the entry's tie rules
  3. A cell past the cube moves the exit to its axis
  4. `error_at` gives the landing cell's error terms directly. They are exact
     because a cell on the ray keeps them within i32
- The bench builds each object's tree twice per trace: once to report a
  build error, and once inside `with_walk`, whose `cells` cannot fail

## S8. B2 on Quest

- The ray-query BLAS holds one AABB per 4^3 brick or per 16^3 tile. The run
  times both, and the faster and steadier one wins
- `B1Timer` became `PassTimer`, which times B1's or B2's kernels. The desktop
  runs B2 through `b2-times`. The Quest app now times B2. It still runs B1's
  ids before the session opens
- B2's step loop reads a 256^3 grid in one of four layouts:
  1. A storage buffer of u32 cells in raster order
  2. A 3D texture and a 2D array of R32Uint, the array with one layer per x
  3. u32-pair masks, one pair per 4^3 brick. A step reads the mask word and
     its bit's rank as `tree_walk.wgsl` does
- Each step adds the last read, masked by a zero the compiler cannot see, to
  its address. A read of a value no cell holds would end the loop, as a hit
  ends a walk
- Hashed cell values keep the data from compressing. The steps run along
  the diagonal a DDA takes, one axis per step. The image's x runs along the
  buffer's contiguous axis
- The loops run 8, 16, and 32 steps. The report fits a least-squares line of
  p50 against the count per layout and gives its slope as ms per step and
  Gsteps/s. On Quest, B1's walk took about 0.8 ms per step over both eyes,
  so 32 steps keep a pass near 25 ms
- B2's tree walk traces S1 and S5 without their lights, because B2 asks for
  the primary ray rate. Each pixel walks every placement, as in B1
- A counted variant of the tree walk gives the iterations per ray. Each call
  returns a hit nearer than the last, with the running sum of loop
  iterations as its voxel id. The pixel's hit then carries the total over
  every placement. The bench reads the counts once before timing. The timed
  walk keeps the unread increment
- The report gives each scene's Grays/s, iterations per ray, and
  Giterations/s. Giterations/s compares with the step loops' Gsteps/s
- A ray-query candidate marches its brick two ways, and the run times both:
  1. The integer march runs the tree walk, cut to the brick, along the
     placement's integer pixel ray
  2. The float march runs an f32 DDA along the world ray in the grid.
     It crosses a region of one value in a single jump, as the tree walk does
- The faster march that keeps B1's line wins. Both stay in the bench, so the
  choice can rerun. B1 judges the integer marches and counts the float
  marches' flips for the record, as with the float walk. A float march over
  the line can win only through a logged change to the line
- A brick's first cell is a hit only when its value differs from the cell
  before the entry face, as on a walk over the whole grid. Each AABB reaches
  1/64 cell past its brick, so a brick that the f32 world ray only grazes
  still reaches the integer march
- The ray-query trace casts primary rays only. Shadow rays through it wait
  for B5 or B3
- `voxrender-wgpu` exports `GRID_WALK_WGSL`, the walks' shared WGSL, and
  `placement_bytes`, so the ray-query shader walks the same placements.
  `RenderViewRays` exposes its pixel steps for the world ray
- The desktop and Quest devices request `EXPERIMENTAL_RAY_QUERY` through
  wgpu's experimental token
- Naga 30 places a `rayQueryGenerateIntersection` argument's evaluation
  after the call. The shader evaluates the distance before its `if`
- The float march carries the world ray into the grid through the
  placement's transform. On Quest, the grid ray from the candidate's
  `world_to_object` missed 15 to 84% of each scene's pixels
- B2's window holds 120 passes per kernel, where B1's holds 600, to keep a
  worn run short. Most of B2's 22 kernels take longer than a frame

## S9. A faster march on Quest

- `HitTrace::with_walk` is an unsafe fn that takes the module's
  `ShaderRuntimeChecks`. `HitTrace::new` stays safe and builds the integer
  walk unchecked. Every bench kernel builds unchecked. B2 also times the tree
  walk with the checks to show their cost
- B2's four layout loops keep their per-step divides, as S8 timed them. The
  variants read the storage buffer from a start computed once:
  1. Start hoisted alone
  2. Two independent chains, each read counted as a step
  3. vec4 loads from the cache lines the u32 loop reads
  4. One start per workgroup, so a subgroup reads one address
- The compute launch runs the hoisted loop at 0, 1, 2, 4, and 8 steps. The
  counts below the step loops' show where a launch's cost ends. The
  fragment launch draws one triangle per eye into a 2-layer Rgba8Unorm
  target with two passes. Its time runs from the first pass's start to the
  second's end. Multiview waits for a frame that needs it
- The subgroup probe reports the least and greatest `subgroup_size` of an
  8x8 dispatch over one eye. It is its own pipeline, so a register-heavy
  walk can still compile to another size. Naga 30 rejects `enable
  subgroups;`. The device feature alone enables the builtin
- The Quest app creates an OpenXR 1.1 instance and declares
  `com.oculus.feature.QUAD_VIEWS` as optional, so B0's view configurations
  list quad views if the runtime offers them. A focal-length probe logs each
  eye's field of view and its f at the recommended size
- `b2-times --ray-queries false` leaves the ray queries out because Xcode's
  Metal capture wraps the device and hides ray queries from wgpu.
  `--capture` then captures one pass of each kernel through wgpu's graphics
  debugger capture
- B2 splits the tree walk's iterations by the side of the region each one
  leaves: a cell, a 4^3 child, or a 16^3 tile. The counted walk runs once
  per side with the side as a prepended const. `tree_walk.wgsl` calls a
  `count` hook that its includer defines. The plain walk and the ray query's
  integer march define it empty
- `KernelProfile` runs six of B2's kernels alone for 10 seconds each, in
  turn, because `ovrgpuprofiler` samples its counters once a second over all
  GPU work. A frame records a batch sized to about 10 ms on Quest. Up to two
  batches in flight keep the GPU busy through short kernels and bound the
  queue behind long ones. The Quest app runs the profile in place of B1 and
  B2's timer when `debug.voxrenderbench.profile` is `true`
- The Quest app reads the GPU clock from kgsl's `devfreq/cur_freq` each frame
  and logs each clock's share of a B2 window's time. Level 4 moves between
  545, 599, and 640 MHz every few seconds, so every window blends the three
  clocks. Pinning one clock needs root. B2 keeps blended windows because
  repeat windows' trace medians agree within 2% and an app at level 4 sees
  the same blend
- S9.3's raster meshes each object once through voxsurface's greedy mesher
  over a grid that reads every live cell as opaque, so quads merge across
  materials. Each placement draws its object's index range, and the draw's
  instance picks the placement's grid-to-clip matrix. Repeating each
  placement's quads in one buffer gave S2's 1025 placements 1.2 GB of
  vertices
- The raster's matrix inverts `RenderViewRays`' pixel steps, so each pixel
  center samples the march's ray without a second home for the projection.
  Depth runs reversed: infinite for a perspective, with its near plane at
  2^-20, and linear to past the deepest corner for an orthographic view
- Each raster fragment packs its hit into 32 bits, the voxel id low, then
  the face, then the placement, and writes it through `unpack4x8unorm` to an
  `Rgba8Unorm` texel. One format serves every arm, and the MSAA arm resolves
  as a shaded target would. A scene whose hits need more bits errors, and
  B1 leaves its raster column out
- The multiview arm's depth and samples are plain attachments that each pass
  clears and discards. wgpu's transient textures hold one layer
- The two-pass arm's module leaves out `view_index`, so B1 can draw it on a
  device without multiview. Its instance picks the eye's matrix
- The tree walk steps over a single cell with the integer error terms and
  crosses a larger region in one f32 jump. Each axis's exit time takes the
  exact integer distance to its face times the ray's reciprocal. The jump
  sets up these terms inside its branch. An f32 step on every cell lost 9%
  on S5. Exit times from per-ray offsets flipped up to 0.24% of the
  precision scenes' shadow samples
- The trace walks the last placement first and ends each walk one cell past
  the nearest hit so far. The counted walk returns its real hits until the
  last placement's call, so its walks end where the trace's would
- The tree walk's wrappers test the ray against the grid, padded by a cell,
  in f32 before the walk's integer entry
- Each empty tile of the 64-tree's root stores the box of empty tiles
  around it under tag 6. The builder grows the box a layer at a time on
  each side in turn, up to 15 tiles a side, against a prefix count of
  filled tiles. The walk's f32 jump widens the tile's cube by the box. A
  box covers both sides of its tile because a slot serves every ray
- Child boxes grown in the walk from a node's mask cut S1's iterations but
  lost 10% to 16% on the Mac, so the walk keeps tile boxes alone
- The box raster draws each box as one instance with three `vec4<u32>`s. A
  view's boxes share one buffer in draw order, and each run of them has its
  pipeline. A draw of 1024 boxes or more counts its cost by the box: each
  run takes a pass of its own, and a run of front faces draws the three
  faces toward the view. A smaller draw counts by the pixel: one pass, and
  each box's 8 corners and 36 indices
- The tree-march arms rebuild the pixel's quantized ray from the fragment's
  position and call the ray query's `march`. Their boxes sit 1/64 cell past
  their cells because the rasterizer covers the exact projection while the
  march walks the quantized ray
- The mask march keeps a bit per cell in 128 words a tile. Cell `(x, y, z)`
  of a tile is bit `(x * 16 + y) * 16 + z`, so the loop tracks one bit index
  and adds a stride a step. The vertex stage gives each fragment its point
  in the tile's cells and the eye from the tile's corner, both under 2^-20
  of a cell in f32. The loop ends on the ray's distance to the box's far
  faces, cut by 10^-5 against the drift of its sums
- A mask march's fragment that writes its hit's depth writes zero for a
  miss. Depth runs reversed, so zero fails the test, and the fragment needs
  no discard
- Under face depth two boxes that share no space order their hits as they
  order their faces, because a ray crosses one before the other. Two boxes
  cross where no axis parts them. The test stops 0.1 mm short so boxes that
  touch stay apart. A tile's solid boxes and its marched box can share
  space because the march reads every live cell of the tile
- A marched box that crosses others draws through `crossed`, which finds
  the first hit of any placement inside the box. It reads `boxes`, every
  box's two words in a storage buffer, and `crossers`, each crossing
  pair's shared space and the other box's index. It carries the ray into
  the other grid through each placement's axes and scale. A solid box
  needs no such fragment because nothing inside it lies before its face
- Three cases keep hit depth: every marched box under the hit-depth arm, a
  crossing box that holds the eye, and a crossing or eye-holding box under
  an orthographic view
- `front` holds its march in a loop of its own in place of a call to
  `first_hit`. The boxes that cross no other draw in their own run. Both
  keep the fragment that most pixels run small
- A tile gives up stray cells as boxes of live cells before its slabs: a
  face layer of at most 16 cells that fill an eighth of it or less, before
  a layer at least half full
- A tile gives a solid box only as a slab across a face of the box around
  its cells that are left, so a wall, a floor, and a table top each come off
  whole. The slab must hold 32 cells. A tile gives up to four
- `PassTimer` gives each kernel turns of 20 passes and drops the first 4 of
  a turn. On Quest the compositor interrupts some passes for about 0.75 ms,
  and which ones follows the kernels around them. A window reports least
  and p10 times because the p50 of one kernel moved by 24%
- `debug.voxrenderbench.kernels` and `b2-times --kernels` keep the kernels
  whose labels hold a text. A filtered window drops its closing lines, which
  index every kernel. The Quest profile takes the same text
- B2 traces S2 with the rasters alone
- `BoxView` shades in `box_view.wgsl` over the march the ids share. Each
  tile's words hold its cells' materials after its bits, as entries of 0 to
  8 bits into the tile's list of material ids. The benchmarks' tiles hold
  bits alone
- The Quest app's view passes each eye's pose and frustum tangents to
  `HeadsetView` as plain numbers, which keeps the stereo math in the bench
  library and under its tests. The tracking space's origin stands at the
  scene's first view, turned level to face the way it does
- A view's sort treats a marched box as holding an eye when the world box
  around it lies within a 64th of a cell of either eye, plus the sort's
  slack. Such a box draws its back faces. The sort's order holds until
  the head has moved the slack.
  A solid box always draws its front faces because a ray that starts
  inside one sees none of it
- A `BoxSorter` makes each of a view's sorts on a thread of its own. A
  sort for a head at rest has 25 cm of the headset's slack. The sorter
  asks for the next sort once four frames at the head's pace would use up
  the slack, and that sort's slack is those four frames longer. A frame
  takes the new order once the thread has made it. A frame waits on a
  sort only where the head has used up its order's slack: on a view's
  first frame, after a jump, and as a fast flight starts
- An order whose slack is over twice what the head's pace asks is spent.
  A head that slows comes back to a rest's slack
- An order holds its boxes' words in draw order. A frame that takes an
  order, or whose hidden boxes change, copies the words of the boxes
  that draw and uploads them
- Back faces under face depth draw first and a part in 1024 nearer. A hit
  in the box that holds the eye lies before the box's back face, which can
  share its plane with the front face of the box behind. An orthographic
  view's depth has no such scale, so its boxes of this kind write their
  hits' depth
- A view's sort keys each box by the bits of its squared distance above its
  index and sorts the keys as integers
- `BoxDraw`'s index buffer starts both triangles of a face at one corner
  that no other face starts at: corner `a` for the low face on axis `a`,
  and corner `7 - a` for the high face. A flat vertex output then carries
  the face to its fragments
- The mask march's loops have no step counter. Each ends when the ray's
  distance passes the box's far faces, which a finite ray always does. The
  vertex stage tests the bits of a corner's position and ray and sends a
  corner that is not finite to the origin
- `mask_boxes` builds its module for one view and prepends the view's
  projection as `RAY_W`
- `BoxView` shades in its boxes' fragments. `surface` takes the hit's point
  in the tile's cells for the blend across the face. The view vector
  comes from the box's vertices, which turn the eye's ray to the world
- A shaded tile's words hold a record for each surface cell, a live cell
  beside a cell that is not opaque. Two words hold how open each corner
  of each of the cell's six faces is. `LitCorners` holds a word for each
  surface cell of each placement, with a bit for each corner the sun
  reaches. A fragment finds its cell's place among the tile's surface
  cells from a bit a cell and a count for each word of bits. No fragment
  reads a neighbor cell
- `LitFill` fills the view's lit corners on the GPU. A compute pass casts
  the contract's ray through voxrender-wgpu's integer walk from each corner
  of each face the sun can reach. It writes the words into the buffer the
  view reads. A ray walks only the placements whose box, seen
  along the light, covers some of its tile's and reaches as far toward
  the light. The fill submits a dispatch for each 65,536 surface cells
- A fill's ray crosses a tile with no live cell in one stride. The fill
  writes the same words because a stride takes the steps the cell walk
  takes before it leaves the tile. Its sums count the walk's error terms
  in whole cells, because a term 15 cells off the ray passes i32. The
  valley's bake on Quest fell to 10.2 s from 14.4 to 15.2
- `LitCorners` fills the same words on the CPU through the reference's
  walk, for tests and for `lit-check`. A ray from a lattice point serves
  every face that shares the point. An opaque cell beside the face shadows
  a corner whose ray leaves past it on both axes. Where a sun's
  direction lets a ray cross two lattice planes at once inside a grid,
  each corner casts its ray, because the corner's inset then decides
  which cell the ray crosses first
- A box's third `vec4<u32>` ends with its tile's materials' word and the
  first of the tile's words in `LitCorners`. The materials' word holds the
  bits of a cell's entry and the tile's first material in the view's
  materials. A tile's materials follow one another there, and tiles that
  hold the same materials in the same order share them. The fragment
  then starts both chains of reads with no read
- A cell's index in its tile takes y first: `(y * 16 + x) * 16 + z`. A
  layer across y then fills 8 words in a row, which a floor's far tiles
  read a few pixels each
- The Quest app's pipeline probe builds the view's pipelines through
  Vulkan beside wgpu's, with the flag that captures the driver's
  statistics, which wgpu does not set. It compiles each stage with naga
  as wgpu's Vulkan backend does for a module with no runtime checks

## Reflections that follow the contract's materials

- A mirror ray's share comes from the cells to what it meets, in the
  cells of the face's axis. One length then serves a scene of any scale
- The reference keeps one ray a face. Its `shade_ray` takes any hits, and
  `trace_reflection` peeks at the walk's first for the distance
- A ray that leaves the scene has no distance. It shows what it saw on
  the way under the occlusion's part of the alpha's share. That keeps a
  pane's tint on the sky behind it. A hit far off tends to the same
  light, so the box view's ray can end early with no seam
- The box view's `mirrored` returns the meters to its quad beside the
  quad's light, and negative meters where it meets none. The view's
  fragment works the share out because it holds the alpha
- A face casts a mirror ray where the ray would reach past
  `MIRROR_REACH`, two cells, before its share of the reflectance falls to
  `MIRROR_CUT`. A tile draws through the module with the ray query where
  one of its materials can. A face that casts none reflects the
  hemisphere under its whole occlusion, which stands in for what a ray
  would meet
- A material that passes light casts no mirror ray. Its cells draw as
  glass, whose surfaces cast none, and no opaque face holds it. A tile's
  materials list its glass cells' too, and smooth water once sent the
  opaque boxes of every tile it touched through the ray query's module
  for no pixel

## Emission

- `BoxBloom` holds the halo's levels and the passes between them. The
  view draws the first because it holds the boxes
- The bloom's source is a third module of `box_view.wgsl`. `surface`
  returns a hit's emission over the threshold there, where a ray query
  from the eye meets nothing before the hit. The march, the runs, and the
  sort serve the source as they serve the view. A tile joins the source's
  boxes where one of its materials blooms
- The source draws at half the eyes' size and the first pass halves it.
  The halo the fragments sample is a quarter of the eyes' size
- A level's blur takes 3 pixels of the eyes times two to its place, as the
  fit against the reference gave it. An octave falls to the level nearest it,
  and a level counts the octaves it stands in for
- The halo where no box drew is one triangle at the depth a pass clears to,
  under a depth test for that depth. It draws within the pixels the glowing
  boxes cover in either eye, grown by three of the widest blur
- A model's scene comes with the bloom vxl's review renders take, and a
  bench scene with none. `view-check` blooms the reference alike

## Glass

- A shaded `TileMasks` tile holds its opaque cells alone. What sits
  inside glass then draws and takes the sun
- `LitFill` walks every cell with a walk of its own in place of
  voxrender-wgpu's, which ends at the first cell. A ray pays each surface
  it crosses as the contract's shadow ray does: the material it starts in
  at normal incidence, each material it enters, and each it leaves for an
  empty cell, the grid's edge, or a material that passes light. An opaque
  cell ends it. With every cell opaque it lights the corners the old walk
  lit
- A corner is lit where some light reaches it. A cell's tint holds the
  mean of what reaches its lit corners, 8 bits a channel, in a second run
  of words past the lit ones. A fragment scales the sun's term by it. The
  contract blends each corner's light across a face, so a tint's edge
  steps by a cell where the contract's fades. A scene whose materials all
  block light keeps no tints, and its fragments read none
- `GlassTiles` keeps a tile's busy cells: the cells with a face where a
  ray enters or leaves a material that passes light, and the opaque cells,
  which end a walk. A body of water keeps its skin. A tile with no surface
  draws nothing. The walk loads a word a cell and a second for a
  busy one. On Quest the fish tank drew in 8.57 ms with every cell that
  passes light kept and the opaque cells read from their own tile, and in
  4.42 ms with the busy cells
- A cell's word holds a bit a face with a surface. The bit serves the ray
  that leaves the cell there and the ray that enters it because both mean a
  neighbor that is neither opaque nor of the cell's material. A surface's
  normal faces back along the ray either way, as the contract turns an
  exit's
- Glass draws in the view's `BoxDraw` as two more runs through a module
  that adds `box_glass.wgsl`: every box's front faces, then the back faces
  of the boxes an eye can stand in, as `held` draws them. A front face's
  fragment drops out for an eye its box holds. The runs blend with a
  second color a fragment and write no depth
- The target holds tonemapped light. The blend tints that by the walk's
  pass. The walk's light gives back the 0.04 the tonemap took off what lies
  behind. The contract tonemaps the sum
- The boxes sort farthest first with the view's sort, which runs when the
  head has moved 25 cm. A tint multiplies in any order. A stale order gets
  wrong the light a surface adds
- A run of glass holds a stretch of that order whose boxes one page
  holds, because a run binds one page. `ViewPages` packs the objects that
  hold glass first among the objects of one size. The valley's water then
  draws in 6 to 10 runs, from 63 to 69, and a run costs a Quest frame 7
  to 13 microseconds
- A glass box spans its tile's busy cells, the opaque ones too. The
  opaque view's depth holds a box's face where a hit lies deeper, so the
  opaque box of a glass box's tile can lie before a surface it does not
  hide. A box around the surfaces alone lost those fragments to the depth
  test. A fragment drops out where its ray misses the box around the
  surfaces, and its walk ends where the ray leaves that box. A depth bias
  draws a glass face before an opaque box's face in its plane
- A glass fragment's time follows the instructions it runs. Its surfaces'
  shade ran most of them. `sides_of` gives a ray's cosines to
  the faces on each axis once a fragment. A glass material holds 7 values
  in the order `past` reads them, and one with no diffuse color, emission,
  or hue in its reflectance reads 3. A walk keeps the shade of the
  surface it last entered by for the exit on the same axis
- `PassTerms` holds the parts of a material's pass that `LitFill` and the
  glass materials both take
- `LitFill` lights a glass cell's surfaces too: its faces along the sun's
  axes onto another material that passes light or onto none. A ray starts
  on the face and moves toward the sun, so a face that looks away from the
  sun takes what crossed its cell. The cell's word in `lit` holds the mean
  over those faces' corners, with a blocked corner as black. The words
  follow the opaque cells', a word a cell of a tile's `GlassTiles::cells`
- A glass cell's word in `bits` holds its place among those cells in 12
  bits, under where its material starts in `materials`. The glass
  materials come first there, which keeps that in 12 bits and holds a
  scene to 585 of them. A place among the glass materials times 7, past
  where they start, cost a surface more: the fish tank took 5.16 ms where
  this takes 5.01
- A ray that reuses its entry's shade at the exit takes the sun as the
  cell it entered by did
- A device without dual-source blending draws no glass


## The sky

- A scene's sky uploads once into one storage buffer: each sprite's place
  and the sprites' pixels, a word an sRGB pixel. The background goes to an
  sRGB texture with a mip for each level. A pair of eyes reads a uniform
  that carries each eye's clip points back to directions, as the boxes draw
  and as the target shows. The buffer brings the fragments' storage
  buffers to eight, WebGPU's default limit
- The shader reads a cube's background through WebGPU's cube lookup with a
  sampler that takes the nearest pixel. WebGPU's cube mirrors the
  contract's along z. To match the contract, the lookup flips a direction's
  z and the upload swaps the layers of the faces toward +Z and -Z. The
  [benchmarks](reference/benchmarks.md#the-skys-cost-cut-at-the-sky-stand-2026-12-15)
  show what the lookup saves over face and pixel math in the shader. An
  equirectangular image keeps its lookup by azimuth and elevation
- The backdrop is one triangle at the depth a pass clears to, drawn after
  the opaque runs and before the glass, which blends over it. Under a
  history the scene needs the sky only behind glass, because the settle
  draws the sky wherever no box drew. There the backdrop draws over the
  glass parts' faces. The `FARTHEST` override places those faces at the
  depth a pass clears to. Placed by a fragment's depth instead, the faces
  lost early depth tests and shaded about as many fragments as the
  triangle
- The halo over a sky lies over the backdrop by its peak, as the contract's
  halo scales a pixel's transmittance. Added on top, it washed the sky out
- With no sky the halo lies over the cleared target by its peak too, so
  every view lays it as the contract does. On Quest, adding the halo's
  change in its place saved nothing: under a sky the candelabra took 2.481
  ms at p50 that way and 2.469 laid over, within the noise of a view with no
  halo
- Glass keeps its shortcut for the tonemap's 0.04, which assumes the target
  holds tonemapped light. The backdrop holds the sky as drawn, so a
  strongly tinted pane loses its faint reflection in the channels it
  blocks: `sky glass`'s red pane falls 25 to 50 steps short in green and
  blue
- Under a history, the sky's samples hold the depth code of no hit, and
  glass over the sky takes the farthest code through a max blend on alpha.
  The settle draws the sky at each target pixel's own center, so a scene
  drawn at part of the target keeps a sharp sky. A settle whose scene does
  not glow leaves the halo out
- `view-check` compares every pixel over the backdrop under a sky. The
  sky and its sprites match the reference exactly, with a history at half
  scale too. What differs is the glass above and the one-bounce mirror
  rays: a rough face whose ray meets the mirror floor shows the floor's
  flat shade where the reference sees the sky in it

## The pass that drops the arms

- B1's id check went with the arm it drew through. `mask_boxes` drew ids
  through `mask_march.wgsl`, which the view shares, under a vertex stage
  and bindings of its own. Keeping the check meant keeping that second
  module in step with every change to the view. `view-check` and
  `lit-check` judge the view against the reference
- `reference_hits` and `corner_across` stay as test support. The scenes'
  tests and the lit corners' tests read the reference's hits through them
- `BoxDraw::DEPTH` holds the depth format, which `HitTargets` held
- `b1_scenes` became `bench_scenes`
- The apps ask a device for multiview, ray queries, and dual-source
  blending. Timestamp queries, subgroups, multisampled arrays, and early
  depth tests served the arms alone
- The Quest app's `scene` shows S1 unless its line gives another scene.
  The app ran B1 and B2 there

## A perspective view by its four edges

- `RenderProjection::Perspective` holds the slopes of its left, right, up,
  and down edges. `RenderProjection::from_fov` maps a vertical field of
  view and an image's shape into them. It raises the field of view's range
  error, and a view's check judges the edges
- A view made from a field of view yields the rays it yielded before. Half
  the span between two edges equals the old tangent bit for bit, and the
  image's center adds zero
- A view belongs to an image's shape. `voxsmith`'s `resolve_view` already
  took the image's size. The fixtures and the bench's scenes make their
  views for a square image. `shape_view` sets a scene's first view to the
  image `view` writes
- `view_image` and `view_check` take two view ids and draw both in one
  frame, so `--headset` runs the multiview passes with two eyes that
  differ
- `retain_headset_views` holds a Quest 3's edges. Its check draws a square
  image, whose pixels are not square under those edges
- `voxrender`'s version waits for the release commit that bumps the
  changed crates

## A view's history

- A cell about a pixel wide shimmers as a view moves. A pixel takes one
  sample, which lands on one of the cell's faces. A snow slope's white tops
  and gray sides then trade pixels from frame to frame. A coarser copy
  shimmers alike because it draws cells too. A view with a history gives a
  pixel the samples of the frames before
- `ViewHistory` settles a frame in one pass after the boxes'. The boxes
  draw to a scene of the history's in the target's format, against a depth
  of the history's. The pass mixes the scene with what the last frame
  settled to. It writes the mix to the target and to the next frame's
  history
- The mix takes a pass of its own because of glass. A box's fragment could
  read the history itself. Glass blends over the color the opaque
  fragments wrote and reads none of it, which would leave it out of such a
  history while the eyes' shifts moved its edges each frame
- A hit's alpha holds its depth as one of 255 codes. The codes step evenly
  through the octaves from a 4096th of the scene's finest cell to four
  times the scene's width. Glass keeps the alpha under it. A pixel no box
  drew holds zero. The history's depth still holds a box's face
- The nearest code holds every hit at its depth or nearer. Such a pixel
  keeps no history because the pass cannot tell how far its hit has moved.
  The codes first reached a quarter of a cell from the eye. A wearer who
  grows a model past life size brings faces nearer than that. The pass
  then moved such a face as little as one a quarter of a cell off, and a
  slow head left what stood behind the face showing through it
- The pass finds where the last frame showed a pixel's point from the
  pixel's place and its depth. One matrix an eye carries the pixel back.
  The view builds the matrix from points the eye sees from itself, which
  keeps it exact 5 km from the world's origin
- A view's boxes draw through eyes that a part of one of the scene's
  pixels shifts: a point of the Halton sequence over bases 2 and 3, which
  starts over after 16 frames. The view adds the shift in `prepare`. An
  app's eyes and the fields of view a headset submits stay unshifted
- The history holds a point where the last frame's eye saw it with no
  shift. The pass carries a pixel's center back at its sample's depth. A
  still eye's pixel then reads its history's texel alone, which adds no
  blur
- A moving eye's pixel reads its history between texels. The pass reads
  under a Catmull-Rom filter by five bilinear reads. One bilinear read a
  frame softened every voxel that kept its history. The lead called that
  blurry in the headset twice
- A history weighs as much as up to 9 frames while its eyes move, and up
  to 63 while they hold still. A pixel takes one part in one more than them
  from the new frame. A view's first frames then weigh alike. A still
  view's pixels change less with each frame
- A point that moves fast keeps fewer frames: those it takes to cross 6
  pixels, and no fewer than 4. Each frame a point moves, its pixel reads
  the history between texels, and each read softens it. With the rule a
  turn of 1.3 pixels a frame draws 15% nearer a 16-sample reference, and
  it changes less from frame to frame
- More frames for a slow point lost. At up to 63 frames a slow strafe drew
  as far from the reference as it does with no history
- The history holds floats. An 8-bit history drops what a 64th of a frame
  adds, and a still view would stop short of its mean
- A pixel keeps less history where the history holds a nearer surface that
  has slid across the pixel's point since the last frame. That surface hid
  the point or stood beside it. Nothing slides under a turn alone, which
  keeps an edge's samples through one. The pass judges by the nearest of
  the four depth codes under the history's color
- Every pixel keeps its history, whatever its cells span. A rule first
  dropped a moving pixel's history where its cells spanned 16 pixels or
  more, behind a count an option set. The lead raised the count as far as
  a trial build let it go and called the history better on everything
- `ViewOptions::history` holds the part of the target's width and height
  the boxes draw at. A view without one keeps no history and draws as
  before, byte for byte. The part is 1 where an app sets none.
  `--history-scale` sets it in both apps
- At a part under 1 the scene is smaller than the target, and a frame
  draws fewer pixels. Each of the target's pixels takes the scene's sample
  nearest its center. The eyes' shifts move the samples each frame, which
  lands one in every pixel within a few frames. A sample within a pixel
  adds its whole share, and a sample 0.85 pixels from the pixel's center
  adds none
- A pixel that takes its color from a sample outside it keeps its
  history's depth code, carried to this frame's depth. An edge's pixels
  then hold their surfaces' depths between the frames a sample lands in
  them
- The detail counts the target's pixels at any part, which keeps the far
  voxels as fine as the lead asked. The boxes' bloom and the hide test
  count the scene's pixels
- A larger share for a sample that lands in a pixel lost. At half the
  pixels a sample lands in a pixel every other frame. Twice the share drew
  as near the reference as the whole pixels do, and a slow strafe then
  changed more from frame to frame than it does with no history
- `view --history` draws 32 frames of one view and writes the last, which
  holds the mean of two rounds of shifts
- The history adds 2.4 to 2.9 ms to a Quest frame's GPU time at the whole
  pixels. The pass pays by the read: 1.1 ms to copy the scene, 0.6 more
  for the codes and the filter's middle read, and 0.6 for its four outer
  reads. A cheaper read then saves little, and fewer pixels for the boxes
  save more. At 0.8 of each side the valley's frame from within takes
  about what it does with no history, and at 0.7 it takes 1.4 to 1.7 ms
  less
- The Quest's gallery keeps a history at 0.7 of each side unless its line
  or a profile turns it off. The lead judged that in the headset on
  2026-12-04: "this looks great as is", and "I PREFER the shimmer to be
  fixed". From the gallery's table the history costs 1.3 ms over none,
  and the frame still holds 90 a second. A bench scene's view and the
  desktop's views keep no history unless asked

## A budget for a frame's time

- A `FrameBudget` fits a view's frames to a time on the GPU. It holds one
  cut, the steps a view draws below its best. The cut passes three rungs
  an app gives: the view at its best, as it starts, and at its least. A
  rung sets the part of the target the boxes draw at and the detail
- Sixteen steps lie between two rungs that differ. Two rungs that match
  hold no step, which keeps the budget off that side. The lead asked on
  2026-12-06 to set how far each thing gives way
- One cut moves both things. A frame's time follows the pixels it draws
  and the boxes it draws. The part cuts the first and the detail the
  second. From 300 m over the valley neither holds 90 frames a second
  within its range alone
- A view starts on the middle rung. The lead judged that picture in the
  headset, and a view the budget has timed no frame of may cost anything.
  The rungs above the start are what a view gains where it leaves time.
  The lead asked for that on 2026-12-10
- A reading over the aim deepens the cut by the share of 16 steps the
  reading lies over 0.96 of the aim, and by one step at least
- A reading under 0.96 of the aim leaves time free. The budget rises by
  the steps that fit in that time at what each step of its last rise
  cost. The reading after a rise measures the cost. A cost counts as 0.04
  of the aim at least, and a budget that knows none tries one step under
  0.92 of the aim
- A rise that took the frames over the aim is cut back. Its cost then
  holds the next rise until the frames leave that much free. A cost lasts
  32 readings because one measured while the view changed is wrong. A
  still view then tries a step it cannot take once in 32 readings
- `restart` returns a budget to its start and passes one reading, which
  frames from before share. The Quest's gallery restarts its budget when
  a load ends and when a switch or a reset moves the stand at once. The
  frame a model lands in still draws at the cut from before
- The Quest's runtime renews its count of the app's GPU time about once
  a second, with the mean of the frames since. The app steps the budget
  once a count. A first budget stepped each 8 frames, read one count many
  times over, and swung the cut from end to end
- A count a second bounds how soon a budget cuts. A view that jumps from
  its best into a costly view runs 1 to 4 s under 85 frames a second,
  against one second for a view at its start. Two trials cut on frames
  that show late. One that returned to the start gained nothing. One
  that cut by the time the lateness proves reached the rest within a
  second in two jumps of three. Neither is in the code
- A frame draws a smaller part into a corner of the scene's texture
  through a viewport. The history reads that corner. The texture keeps
  the size `ViewOptions::history` gave it, which a budget's app sets to
  the best rung's part. A part of 0.7 drawn in a texture built at 1 costs
  the valley about 0.1 ms over a texture built at 0.7, and 58 to 60 MB
- The bloom keeps the size of the scene's texture. A lamp's halo drawn
  at a smaller part differs a little from a view built at that part. A
  model that glows pays 0.1 to 0.5 ms for a texture built at 1 and drawn
  at 0.7
- An order keeps the detail it was sorted at. A frame at another detail
  spends the order, and the sorter's thread makes the next. A frame
  derives its detail from its eyes, which is why two details within a
  thousandth of one another count as one
- The Quest's gallery budgets where the runtime counts GPU time. It aims
  at 7 ms, which leaves a game's draws about 2.4 ms of the frame. The
  lead ruled for 7 ms on 2026-12-11 until a game's draws are timed. Its parts run from 1 through the history's scale to 0.5 and
  its details from 1 through the gallery's to 3. `--history-budget` and
  `--detail-budget` set them.
  The best rung's values are guesses. A detail of 0 there made the
  valley's steps cost about 1 ms each, and its frames ran over the aim in
  three readings of 30
- On 2026-12-02 the lead called a fixed coarser detail bad in the
  headset. On 2026-12-06 the lead flew the valley under the first budget,
  whose best rung was its start, and called the picture pretty good. Over
  the two minutes logged the cut reached a part of 0.5375 and a detail of
  2.7. On 2026-12-10 the lead looked at the budget that rises and said it
  looks really good. On 2026-12-11 a place set the lead at the high
  stand under the aim of 7 ms, where the budget rests at its least rung,
  and the lead said it looks incredible
- The budget's options stay once its defaults settle. The lead ruled
  on 2026-12-06 that the limits keep a setting
- The app reads the budget's options at a start. The lead ruled on
  2026-12-06 that a limit need not change while the app runs
- The desktop's gallery has no budget. Nothing there counts a frame's
  time on the GPU yet

## A model's baked file

- The lead ruled for a baked file on 2026-12-07, with three defaults.
  The desktop app's `bake` writes the file beside the model, and a
  gallery reads a current file and builds otherwise. The format lives in
  the unpublished bench crate under a version, with no promise from one
  version to the next. The file holds its bytes raw, and a codec would
  come with a later version
- A file holds what the valley's load spends its time on: the tiles'
  words, the sun's shadows, and the mirror rays' quads. It leaves out
  the caster words, which only the shadows' fill reads. An object from a
  file keeps no casters
- A file keeps the record lists. A load that wants other quads than the
  file's builds them from the lists. A view that takes the file's quads
  reads only the lists' lengths
- The lit words lie by placement. A page takes the size of the device's
  largest storage binding, which differs from device to device. A view
  lays each placement's words into its pages
- A view takes its lit words and its quads through `ViewParts`.
  `BuiltParts` builds them, a `BakeWriter` builds them and writes them,
  and a `BakeReader` reads them. `BoxView` builds one way for all three
- A stale file is no error: the load builds and says why. A file is
  stale by its head alone: the format's version, the document's length
  and key, the glass and the coarser copies its scene keeps, and the
  rig's sun. A file whose bytes do not hold together fails the load
- The document's key is 64 bits of FNV-1a over 8 bytes a step. It guards
  against an edit, not against an attack
- A sun counts as moved past 1e-9 because two devices round the rig's
  trigonometry apart
- A file fills under `.part` and takes its name once it ends, so a path
  never holds part of a file
- `BakeHead::VERSION` goes up by hand with any change to what a file
  holds or to how a view reads it

## The mirror rays' structures in batches

- `quad_tlas` builds the BLASes 250,000 quads a submit and waits on each
  submit. A submit's scratch space lives until the submit ends. The wait
  frees one batch's scratch before the next batch takes its own
- A batch holds whole objects. An object with more quads than a batch
  holds builds alone
- 250,000 is the largest size that ended the valley a block lower on
  Quest. Half that size ended at the same figure
- The TLAS builds in a submit of its own after the last batch's wait.
  It never shares a submit with a BLAS's build
- The structures are not compacted. wgpu 30.0.1 hung when a thread
  compacted while another submitted. wgpu 31.0.1 holds the fix.
  Compaction has no trial on it yet. On Metal a TLAS built behind a
  compaction's copy can trace wrong faces. The benchmarks give both
- The structures build on the load's thread. A thread of their own won
  back the second the waits cost. One of its three starts died. The
  benchmarks give the trial
- The Quest app asks wgpu for `MemoryHints::MemoryUsage`. wgpu's Vulkan
  backend hands out parts of blocks. The smaller blocks hold less spare
  memory

## wgpu 31

- The crates build on wgpu 31.0.1. A caller of voxrender-wgpu moves with
  it because its API takes wgpu's types
- wgpu returns no index for a submit that did not reach the GPU. A call
  that waits on its submit fails with `Error::Submit` there. A wait
  with no index would wait on the last submit that did reach the GPU
- The Quest app tells wgpu that each swapchain image it wraps is
  cleared. wgpu 30.0.1 assumed that of every wrapped texture. A frame's
  first pass over an image clears it
- A TLAS's instance takes intersection index 0 and no flags. wgpu
  30.0.1 set both for every instance

## A gate on the queue

- `Gpu` and the Quest app's `XrGpu` hold their queue as a `GatedQueue`
  from the moment the device opens. Each submit through it holds the
  gate. wgpu 31.0.1 offers no lock on its queue for a user outside it
- The Quest app reaches the OpenXR runtime's four calls that may use
  the queue only through `XrFrames` and `EyeSwapchain`, which keep
  their handles private. Each call holds the gate and lets go after. A
  hold across the whole frame would keep a load's submits behind the
  frame's work on the CPU
- A begun frame and an acquired image are guards. `XrFrame::end` and
  `EyeImage::release` consume them and return the call's error. A guard
  that drops unclosed ends its frame with no layer or releases its
  image. A drop returns no error, and the guard logs a failure there
- A function that only writes takes wgpu's queue, which `ungated`
  gives. A write reaches the device with a later submit
- A holder's panic leaves the gate usable. The gate guards no value
- The desktop app's queue has no user outside wgpu. Only a submit holds
  its gate

## Profiles and the command line

- Each bench app takes one clap command line. The Quest app reads its line
  from the launch's `args` extra and logs it
- A subcommand picks what runs and starts from its app's built-in profile.
  `--profile` takes further profiles over it, each over the ones before,
  and the line's own options go last
- A profile holds values by option and builds on the profiles its
  `basedOn` lists, each later one over the ones before. A profile applies
  once on a line, where the walk first reaches it, as vxl's profiles do.
  A subcommand leaves out a value for an option that only another bench
  subcommand takes. A key that no bench subcommand takes fails the line,
  so one profile serves both apps and a misspelled key still fails
- A stand reads into its numbers as its `.voxbenchconfig` loads. A stand
  that does not read fails every load, so the timing tool fails before it
  touches the headset. `stand list` and the pushed file write each number
  in its shortest form
- `.voxbenchconfig` files layer over the built-in profiles and stands as
  vxl's config does: the home directory's, then each from the git root
  down to the working directory. A later layer replaces a profile or a
  stand by name
- No option sets another. An option takes a fixed count of values
- `--history-budget` and `--detail-budget` take a value's best rung,
  start, and least rung. `--history-scale` and `--detail` exclude them and
  hold the value still. Of options that exclude each other, the higher
  layer's stays: the line's over a profile's, and a later profile's over
  an earlier one's. One layer that sets both fails. A held value cannot
  fall outside rungs that another option left behind
- `--late-frames` takes the late frames and their window together because
  the frames cannot pass the window
- `quest-ab-timing` holds the gallery's part and detail still for A/B
  timings
- The timing tool pushes the working directory's layers to the app's
  files as one file and removes it as the run ends. The app resolves a
  stand's name there
- The apps and the timing tool read the layers through
  voxrender-bench-config, which needs no GPU. Its profile set comes from
  ty-preferences, which vxl shares
- The Mac gallery starts from the gallery's shared values. `view` starts
  from `scene`, and the check set stays the same byte for byte

## The renderer's crate

- The box raster grew in `voxrender-bench` after B1's walk. It moved into
  `voxrender-wgpu` on 2026-12-13 with the loads and the baked files, so
  a game can depend on the renderer without the bench. The move changed
  no behavior
- `voxrender-wgpu`'s `fixtures` and `checks` modules build under their
  features or under the crate's tests, as `voxrender`'s fixtures do.
  `checks` pulls in `voxrender-cpu`. The renderer's tests draw the bench
  scenes, so the scenes live beside it
- `voxrender-bench` keeps the gallery, the stands, and the command line.
  Its `Error` holds a renderer failure as `Error::Renderer`. Each app's
  error does the same

## S6, the moving cubes

- S6 waits on no clip format. `fixtures::moving_cubes` builds S1's art
  room with eight cubes of 8 to 24 cells at 1 cm. A cell hash seeds them.
  `BenchMotion` moves each cube along a `CubePath` of three sine swings
  and a turn. The count and the paths live in the fixture, never in an
  app's options
- `TileScene::mover` marks a placement a view can move and returns its
  `TileMover`. `BoxView::move_to` takes the placement's transform as the
  scene gives it. A view with movers errors on coarser copies, glass,
  bloom, and mirror rays
- A mover's boxes leave the sorted lists. Each frame a sorted marched box
  that shares space with a mover's box blanks in its pair's words and
  draws in the frame's moving runs. The draw takes the moving runs, then
  the opaque runs, then the glass's. The moving runs' hit depth then
  rejects the opaque fragments behind them before they march
- The moving runs' marched boxes draw through the entries that write
  each hit's depth: `held_hit`, `inside_hit`, `front_hit`, and
  `crossed_hit`. A crossed box still searches the sorted boxes it crosses
- A still tile fills from the still placements alone. `MoverFill` refills
  the tiles of each mover and the still tiles a mover shadows before or
  after a move. A still tile's first refill copies its words aside as
  its base. Each refill casts from the corners the base leaves lit
  through the movers alone. Each encode takes the copies once
- The fill's casters ride in the tiles' buffer to keep the fill within
  the 8 storage buffers wgpu's default limits allow
- `ViewOptions::mover_shadows` and the Quest app's `--mover-shadows` turn
  the refill off. `--motion false` holds S6's cubes still
- The Quest app's `--seconds` stands S6's cubes at that time. Each frame
  still moves them there, which times the moving path at one pose
- The refill fills the faces of a record cell that an eye can see. A face
  counts as seen within a sixteenth of a cell of its plane. The corners of
  another face keep their bits. A tile filled that way fills whole once
  no move takes it in
- `StillMap` maps the still boxes across the sun at load. A texel holds
  the farthest a still cell can reach toward the sun over it, and the
  least that a solid box covering it reaches. A mover's corner past the
  first walks only the movers. A corner under the second walks none
  because its ray meets the box. A texel takes in what lies within 1 cm
  of it, which covers a ray's drift across the light and the error of a
  corner's place in `f32`. Texels span 1 cm or more, at most 512 a side
- The still map rides at the start of the refill's base words, inside
  the same 8 storage buffers

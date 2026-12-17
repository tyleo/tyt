# Checklist

The design is in the [README](README.md). The research's section 7 holds each
benchmark's setup, threshold, and outcomes. Check steps off as they land. Log
code-level choices in
[implementation-decisions.md](implementation-decisions.md) and measurements in
[benchmarks.md](reference/benchmarks.md).

## Ground rules

- Each step is staged for review before the next starts.
- The contract page changes in the step that changes the behavior it
  describes, never ahead of it.
- Every golden stays within tolerance at every step, except where a step
  changes a rule and regenerates the goldens. That step lists what moved.
- Timing follows the research's common setup in section 7.
- A benchmark records its run in benchmarks.md before applying its threshold
  as written.
- Tests are inline `#[cfg(test)] mod tests` per file.

## Steps

- [x] **S1. Integer traversal in the reference.** `voxrender`'s walk becomes
      the integer DDA.
      1. A quantization module turns each placement's object-space ray into a
         fixed-point origin with 13 fraction bits and a 16-bit integer
         direction. Each axis is mirrored as needed so every direction
         component is non-negative. Primary directions come from a per-view
         base and per-pixel steps with guard bits
      2. The walk picks each step's axis by the sign of an integer error
         term. A tie goes to x, then y, then z. Entry from far outside the
         grid runs in i64
      3. A corner shadow ray starts at its lattice point inset by 2^-10. A
         point on a cell boundary belongs to the cell the ray moves into. The
         inset and the boundary rule replace `BIAS` and `INSET` in
         `render.rs`
      4. Hit distances for shading and for merging placements are computed
         in f64 from the integer state
      5. Tests: the precision-sim scenes match an exact rational walk, ties
         break in axis order, and the goldens regenerate with a list of what
         moved
      6. The contract's Surface and Lights sections state the integer walk.
         Its Transforms section says floats stay f64 until the quantization
- [x] **S2. Desktop harness and primary ids.** `voxrender-bench` renders
      headless through wgpu.
      1. `voxrender`'s golden and precision-sim scenes move behind a
         `fixtures` feature, which its tests and the bench share
      2. `GRID_RANGE_BITS` drops to 18, and the range check keeps each
         origin and its mirror within i32. The reference's grid rays and hit
         points hold i32, and its walk computes in i64
      3. A CLI runs one benchmark per subcommand and writes its report
      4. The integer DDA runs in WGSL in i32 alone over S1's quantized
         inputs and a dense cell buffer. It enters a grid as
         the research's entry32.py simulation did. It writes a
         placement, cell, and face id per pixel
- [x] **S3. The CPU renderer gets its own crate.** A consumer injects the
      render tech through the repo's dependency pattern.
      1. `voxrender` keeps the contract types, the shared quantization, and
         the fixtures, and drops its `cpu` feature
      2. `voxrender` defines the `Render` capability trait over today's
         `render` inputs
      3. `voxrender-cpu` holds the reference renderer, the walk, and the
         goldens
      4. `voxsmith` renders through `D: Render`. Its `DependenciesImpl`
         implements `Render` with `voxrender-cpu` behind `impl`
      5. The contract and `voxrender`'s docs say where the reference lives
- [x] **S4. Shadow bits and B1 on this Mac.**
      1. The WGSL writes per-corner shadow bits. The entry's correction also
         finds a point light's end cell. A shadow's start in another
         placement's grid comes from f32
      2. B1's desktop half passes B1's line against the reference on the
         golden and precision-sim scenes. The report counts each scene's
         mismatches
      3. A float DDA on the same scenes records its flip count
- [x] **S5. Quest harness and B0.** `voxrender-bench-quest` runs as an
      OpenXR app on Quest 3 and reports what the device exposes.
      1. The repo README's Development section documents the Android setup:
         the SDK, NDK, and adb, the Rust Android target, the APK build tool,
         and the headset's developer mode
      2. The app opens an OpenXR session on Vulkan and builds wgpu from the
         session's instance and device. Swapchain images are wrapped as wgpu
         textures. One multiview pass clears both eyes
      3. B0's probe runs at startup and logs its report for adb to pull
      4. Timed runs pin the GPU at level 4, and VrApi confirms the level
      5. The report lands in benchmarks.md. B0's outcomes prune the later
         steps
- [x] **S6. B1 on Quest.** S2's and S4's kernels run in the headset. The
      run counts id mismatches and measures the int32 cost and the integer
      step against a float step. Decision 1 applies the 1.25x line.
      1. `voxrender-bench` becomes a library over a GPU device its caller
         opens. `voxrender-bench-desktop` takes the CLI and the headless
         device. `voxrender-wgpu` takes the walk. `voxrender` takes the ray
         and shadow-target setup that both renderers share
      2. The Quest app renders the reference on the headset at startup and
         logs B1's id and shadow counts
      3. Once the session runs, each pass times one kernel at the eye
         resolution: the integer and float walks at two depths, and a
         dependent chain of i32 or f32 adds and compares
      4. The report lands in benchmarks.md. Decision 1 applies the 1.25x
         line
- [x] **S7. Bench scenes and the per-object structure.**
      1. `voxrender-bench` builds the research's five scenes from fixtures
         and generators. B1's ids run over them
      2. The 64-tree of research section 3.4 is built on the CPU from a
         dense grid: a dense root of 16^3 tiles, 4^3 inner nodes with u32
         pair masks and popcount-compacted children, uniform-material
         collapse, and 4^3 leaves with 0, 1, 2, 4, or 8-bit palettes. Tests:
         the tree gives back every cell of each scene's objects
      3. A WGSL walk over the tree runs through `HitTrace::with_walk`. It
         skips an empty node by an f32 guess of its exit cell, which wrapping
         multiply-adds and an exact sign check correct. B1's ids gain the
         tree walk, which must meet B1's line on every scene
- [x] **S8. B2 on Quest.** The run measures ray rate and step cost with B2's
      setup. The rate decides which B3 arms get built.
      1. A fixed-N-step loop reads a storage buffer, a 3D texture, a 2D
         array, and u32-pair masks. Each pass times one layout at one N over
         both eyes. The report regresses ms against N per layout. The desktop
         runs the loops through `b2-times`
      2. The tree walk traces S1 and S5 at 1680x1760x2. Both eyes trace the
         scene's view. The report gives the ray rate and iterations per ray
      3. Hardware ray query traces the same scenes over a TLAS of
         placements. Each object's BLAS holds one AABB per non-empty brick,
         at 4^3 and at 16^3. A candidate marches its brick to the first hit.
         B1's ids check the hits against the reference
      4. One worn run times all three. The report lands in benchmarks.md
- [x] **S9. A faster march on Quest.** B2's first rates come from
      first-draft code. S9 raises them as far as it can before R picks the
      B3 arms.
      - [x] **S9.1. Research.** Industry research finds the levers that cut
            each ray's cost or the rays a frame needs. The research ranks
            the levers into an ordered list of experiments. The report lands
            in `reference/`
      - [x] **S9.2. Re-baseline.** Profiles show where the time goes.
            - [x] B2's kernels move to trusted shader modules, and B2 also
                  times the tree walk with the checks
            - [x] The step loop gains variants that split load cost from ALU
                  cost
            - [x] Probes report the subgroup size, the quad views, and each
                  eye's focal length
            - [x] B2 splits the tree walk's iterations by the side of the
                  region each one leaves
            - [x] Xcode's Metal capture costs the tree walk's lines on the
                  desktop
            - [x] `ovrgpuprofiler` reads the counters of the tree walk, the
                  step loop, the ray query, and the launches on Quest
            - [x] A sweep at 0 to 8 steps shows the compute launch's floor.
                  The Quest app logs the GPU clock's mix for each window
            - [x] RenderDoc Meta Fork reads the register footprints of the
                  tree walk, the ray query, and the step loop on Quest
            - [x] The report lands in benchmarks.md
            - [x] Each finding becomes an experiment in S9.4
      - [x] **S9.3. A raster to beat.** A bare greedy-mesh raster of S1 and
            S5 on Quest gives the march a rate to beat
      - [x] **S9.4. Experiments.** The experiments follow the research's
            [ladder](reference/speedup-research.md#5-experiment-ladder),
            with a round of new approaches after rung 3. They rework the
            tree walk, the 64-tree, and the ray query march, one change at
            a time. Each change is timed on the desktop through `b2-times`.
            A change that wins stays. One short Quest run confirms a batch
            on Quest. B1's ids check every change against the reference
            - [x] Rung 2 runs as three changes in turn: power-of-two masks
                  for `at % size`, the f32 walk with per-ray reciprocals,
                  and the placement cull. `leave()`, `enter()`, and
                  `at % size` take 65% of the S1 walk on the desktop
                  - [x] All three win on the desktop, and B1 stays exact
                  - [x] A Quest run confirms them
            - [x] Rung 3, boxes. Two chains gained 1.5x on Quest. A
                  latency-bound loop would gain 2x, so boxes stay ahead of
                  rung 4
                  - [x] Tile boxes win on the desktop, and B1 stays exact
                  - [x] Child boxes lose on the desktop and drop
                  - [x] A Quest run confirms tile boxes
            - [x] New approaches. Each gets a prototype of about one
                  session. B1's ids check each prototype. Start bounds
                  wait for S9.5. The ray-tracing unit waits for rung 8
                  - [x] Raster, then march. A fragment pass rasterizes the
                        box around each tile's live cells and marches each
                        pixel's ray inside the box. The depth test keeps
                        the nearest hit
                        - [x] The ray query's marches run in the boxes'
                              fragments, and B1 stays exact
                        - [x] A mask march steps through a bit per cell
                              from the rasterizer's point
                        - [x] A depth probe shows that Quest rejects early
                              only fragments that write no depth
                        - [x] Face depth lets the depth test reject a
                              fragment behind a nearer hit
                        - [x] Solid boxes draw as plain faces with no
                              march
                        - [x] A Quest run times the arms against the tree
                              walk and S9.3's raster. S1 takes 1.4 ms and
                              S5 3.2
                  - [x] A headset view. The Quest app draws a scene around
                        the wearer each frame, from each eye's pose, with
                        plain shading. S1 and S5 hold 90 Hz
                  - [x] The box raster's open ends, in order:
                        - [x] The frame's CPU time. A view sorts its boxes
                              when the head has moved 25 cm. A frame
                              between sorts takes S2 0.24 ms
                        - [x] A box that holds an eye. A view from inside a
                              bush showed farther leaves until back faces
                              drew a part in 1024 nearer
                        - [x] The trims of rungs 4 and 5 on the mask
                              march. Five trims take 21% off S1, 20% off
                              S5, and 16% off S2. Stray cells as boxes
                              lose. The occupancy stays at 62% to 66%
                        - [x] Boxes that cross another placement's box.
                              A front face's fragment steps through the
                              boxes its box crosses. Every box keeps its
                              face's depth. S2 runs in 4.7 ms
                        - [x] A pass a run. A pass of one draw runs in a
                              faster mode on Quest, so a draw of 1024
                              boxes or more gives each run its own pass
                        - [x] Stray cells over a dense layer come off as
                              boxes. A large draw draws three faces a box.
                              S5 runs in 2.1 ms
                        - [x] B3's shading load in the box raster's
                              fragments, on S1 and S5
                              - [x] The view shades as the contract's
                                    opaque surface and matches the
                                    reference's image
                              - [x] The sun's corner shadows take a bit a
                                    lattice point
                              - [x] Quest's counters put S5's fragment at
                                    650 instructions and S1's at 413.
                                    Under 1% of the time stalls on memory
                              - [x] A face reads its corners' occlusion
                                    and light from a record of its cell.
                                    S1 takes 2.41 ms and S5 4.10
                              - [x] A sun whose direction holds a small
                                    whole ratio, as S4's does. Each corner
                                    casts its ray there
                              - [x] The Quest app logs the driver's
                                    statistics for the view's pipelines:
                                    instructions, reads, and registers
                              - [x] A cell's entry leads to its material
                                    in one read, a vertex hands its
                                    fragments the eye's ray, and a tile's
                                    cells run by y first. S1 takes 2.12
                                    ms, S5 3.76, and S2 7.1
                              - [x] The bloom add, from a texture that
                                    nothing fills yet. S1 takes 2.24 ms,
                                    S5 3.89, and S2 7.31
                              - [x] A fragment reads three words of its
                                    tile where it read six. A word for
                                    each row of 16 cells holds their bits
                                    and the count that places their
                                    records. S5 takes 3.55 ms against the
                                    3.5 ms line, S1 2.16, and S2 6.70.
                                    B6's LOD remains for S5's floor past
                                    8 m
                              - [x] S1 shades 1.21 times a pixel and S2
                                    1.47. A depth pass of the solid boxes
                                    ahead of the march leaves 1.03 and
                                    1.18. It costs S5 0.48 ms and gains
                                    S2 0.21, so it drops. Bands of
                                    distance and one run nearest first
                                    lose too
                              - [x] A shadow fill on the GPU. A compute
                                    pass casts each corner's ray through
                                    the placements that can shadow its
                                    tile. S2 draws its shadows in 7.1 ms
                              - [x] The fill as casters move. A mover
                                    changes its tiles and the tiles it
                                    shadows before and after. On Quest a
                                    cell fills in 14 to 68 ns, and one
                                    median mover's tiles in 1.8 to 3.6 ms
                                    against B5's 1.0 ms line
                        - [x] A crossing box that holds the eye. Its back
                              faces draw first at the nearest depth. Its
                              fragment steps from the eye through the
                              boxes it crosses. A view from inside a bush
                              takes 5.6 to 6.4 ms where it took 8.4
                        - [x] The crossing test as placements move. It
                              takes this Mac 0.03 ms over S1's boxes and
                              13.7 ms over S2's. A mover holds 30 of the
                              26,325. S6's view runs it each frame
                        - [x] Why S1 shades a tenth more fragments over
                              three faces a box than over corners. Under
                              the shaded view it does not. A pass a run
                              now suits every draw: a model of 900 boxes
                              ran a third slower in one pass, and S1
                              takes 2.04 ms from 2.17
                  - [x] A gallery of models. The Quest app shows the
                        prompt trials' 35 Voxel Json models one at a time
                        under the view's shading. The controllers step
                        through them, walk, turn, and resize. Each model
                        holds 90 Hz on its table
                  - [x] Tiles of pixels walk together. An 8x8 tile walks
                        the empty space its rays share. Each ray then walks
                        on alone. The prototype runs only if the box raster
                        leaves a compute walk in the frame. It leaves
                        none, so the prototype does not run
            - [x] A profile of the tree walk after rung 3. Tile boxes
                  halved S1's iterations, yet the walk gained 1.11x on
                  Quest against 1.30x on the desktop. The profile runs
                  only if a compute walk stays in the frame. None stays,
                  so the counters, the registers, and the wave test do
                  not run
            - [x] Rung 4, register-resident leaves. It does not run: rung 6
                  stops the walk's tuning
            - [x] Rung 5, fetch and footprint trims. It does not run
            - [x] Rung 6, the decision. The tree walk traces S1 at 0.096
                  Grays/s after rung 3, under the ladder's 0.15, and the
                  box raster shades it at 2.90. The walk's tuning stops.
                  The box raster is the front end S9 hands on
            - [x] Rung 8, the ray-query arm. Each object's greedy quads
                  as triangles trace S1 at 0.83 Grays/s on Quest, 5.3
                  times the best march, and S5 at 0.40. The box raster
                  keeps the primary rays. The arm is at hand for second
                  rays. The march's scratch stays unread
            - [x] Rung 9, the output path. The box raster's march runs in
                  fragment passes. A compute launch costs Quest 28 ns a
                  workgroup: a pass over both eyes takes 2.55 ms at 8x8
                  groups and 0.64 at 16x16, and a fragment pass 0.25
      - [x] **S9.5. Start bounds.** Conservative start bounds join the
            experiments. A bound tells a march where it can start without
            skipping a hit, so the hits stay exact. Three bounds were to
            run: the second eye from the first, crossed halves, and the
            previous frame reprojected. The box raster starts a ray on its
            box's face, so a bound can only spare a march that misses. The
            best case ran: a prior frame's depth with the head still. Its
            read costs more than the marches it spares on every scene.
            Start bounds drop
      - [x] **S9.6. Lossy cuts.** Lossy cuts run as tests: the lens-matched
            grid, quad views, stereo hit copying, and iteration caps. Each
            test reports its gain and how many pixels it changes on every
            scene. It also writes three images per scene: the full trace,
            the cut, and a map of the changed pixels. A cut stays when the
            project lead accepts its tradeoff from the images
            - [x] The cut that fits the box raster is fewer pixels. The
                  Quest app draws at a scale of the eyes' size. At 0.8 the
                  scenes take 71% to 79% of their time
            - [x] A frame's time splits into 0.3 ms, about 55 ns a box,
                  and 0.29 to 0.84 ns a pixel. Three faces over 7 corners
                  take S5 to 3.40 ms, under B3's line
            - [x] The scale stays a property. The eyes draw at full size
                  unless a frame cannot fit
      - [x] **S9.7. The final run.** A final Quest run re-times B2 with the
            improved code. The report lands in benchmarks.md. R picks the B3
            arms: the box raster shades S1's both eyes in 2.03 ms and S5's
            in 3.40, under B3's 3.5 ms line

## Later

The steps after S9 get their detail as they come up. On 2026-11-12 the
project lead put the trial models' look in the headset first. On 2026-11-13
the lead moved level of detail ahead of the moving scene. On 2026-12-06 the
lead turned the renderer toward a game engine with about ten maps of the
valley's size. Items 7 to 11 serve the engine. Work that no step needs
waits in [Optional](#optional). The steps run in this order:

1. Reflections that follow the contract's materials
      - [x] A rough face mirrors less. The reference showed a face's mirror
            ray by one minus its GGX alpha, which left a brass at roughness
            0.5 three quarters of a mirror. What the ray meets now shows by
            the share of the face's lobe that lands within two cells of it,
            in the reference and in the box view. The box view's ray ends
            where that share runs out
      - [x] A face casts no ray that would end within two cells. Every
            trial model then draws in its old time or less on Quest
      - [x] A shadow at what a mirror ray meets. A second ray toward the
            sun took the chess set from 2.01 ms to 2.87 on Quest for 207
            pixels of the trial models'. It drops. The box view shades the
            quad flat. A quad within two cells takes its face's occlusion
2. Emission
      - [x] The box view adds the contract's bloom, which B4 was to time.
            It draws its glowing boxes at half size before a frame's
            passes, blurs them through levels that stand in for the
            contract's octaves, and adds the halo before the tonemap. A
            model that glows takes about 0.5 ms more on Quest, against a
            line of 0.6
3. Glass
      - [x] The box view draws the contract's transmission, which B7 was
            to time. The cells that pass light leave the opaque tiles. A
            pass after the opaque ones walks each box of surfaces between
            such materials, farthest first. A dual-source blend tints what
            lies behind. The trial models' pixels off the reference
            fall from 51,760 to 37,006, and the fish tank takes 5.6 ms on
            Quest
      - [x] A glass box draws behind its tile's opaque box, which closed
            holes in a tank's tint
      - [x] The sun through glass. The shadow fill carries the light
            through each surface a ray crosses. A cell keeps the tint that
            reaches it. The trial models' pixels off fall to 31,329
            for 0.03 ms on Quest
      - [x] A glass fragment shades its surfaces in fewer instructions.
            The fish tank takes 4.9 ms on Quest, down from 5.7
      - [x] The sun on a glass surface. The shadow fill lights each
            glass cell's surfaces too. A surface scales the sun's term by
            its cell's light. The trial models' pixels off fall to
            30,151, and the fish tank takes 5.0 ms on Quest
4. A pass over the bench's code and tests that drops what the box raster
   left without a use
      - [x] The arms that lost go: the tree walk and its tree, the ray
            query's marches, the first box rasters, the mesh raster, the
            step loops and probes, B1's check of them, and B2's timer.
            The bench keeps the view, the gallery, and their checks
5. A perspective view by its four edges in `voxrender`. `view-check` then
   compares a headset's two eyes with the reference
      - [x] `RenderProjection::Perspective` holds the slopes of its four
            edges, and `from_fov` maps a field of view and an image's shape
            into them. Every golden holds
      - [x] `view-check --headset` draws a Quest 3's two eyes in one frame.
            Each eye differs from the reference as one view does on S1, S5,
            S2, S4, and four models
6. Level of detail and S2's frame
      - [x] A study of what the research's rule would buy. Cells at 1.4
            pixels take S2 from 6.6 ms to 6.2 on Quest and leave S1, S4,
            and the models as they are. S2's pixels hold its time
      - [x] The project lead ruled on what follows: S2's pixels first
      - [x] A study of where S2's frame goes. It shades 2.2 times S1's
            fragments, and 60% of them march where 15% of S1's do. The
            march and the boxes hold its time. Shading takes 1.6 of its
            6.3 ms
      - [x] Three exact cuts, timed. A march that skips empty cells by a
            table of distances reads 46% fewer cells on S2 and runs
            slower. A box outside the view costs 8 ns. The boxes behind
            nearer ones cost S2 1.9 ms: 454 of its 26,325 own a pixel
      - [x] The project lead ruled on a test that keeps a hidden box from
            drawing: build it
      - [x] `BoxHide` leaves out the boxes that lie whole behind a solid
            slab from both eyes. S2 takes 5.12 ms on Quest, from 6.63, for
            0.9 ms of CPU. A scene under 4096 boxes has no test
      - [x] Two trials lost. A pyramid of the frame's depth costs the
            1.0 ms its test saves. A compute pass over the slabs' shadows
            costs 0.56 ms of the 1.06 it saves
      - [x] The test under a moving head. The app walks its wearer down
            S2 by a property. The walk took 2.2 to 2.7 ms of CPU a frame
            on Quest and 5.4 to 6.2 at p99, with stale frames. A deal
            from lists a sort keeps, a cheaper aim, and a radix sort
            bring it to 1.4 to 1.7 and 2.7 to 3.2 with none
      - [x] Coarser voxels with distance, as a count of pixels that is
            off unless set. An object keeps copies at half its voxels a
            side, and a sort draws each tile at the coarsest copy whose
            voxels span the count or fewer. At 1.4 pixels the valley
            draws from the table in 5.98 ms, from 35.6
      - [x] The Quest's gallery opens with the valley at 2 m and draws
            at 1.4 pixels unless a property sets a count. The lead asked
            on 2026-11-29 for every voxel near the wearer and accepted
            merged voxels far away
      - [x] The gallery's count of pixels stays at 1.4. The lead tried
            higher counts in the headset on 2026-12-02 and said the
            coarseness does not look good at all
7. The 5 km valley in the gallery
      - [x] The 5 km valley in the gallery. Its 23 M voxels at 2 m fail
            to load: the view sizes its buffers by each grid's cells. A
            copy at 8 m voxels loads in 8.5 s on Quest and draws in
            6.15 ms. The gallery opens with it
      - [x] The valley at 2 m in the headset. A view builds from each
            object's tiles, which a loader makes an object at a time on
            the spare cores. Its tiles and lit words fill pages of one
            binding each. The valley loads on Quest in 53 s
      - [x] The gallery in a window on desktop, which a keyboard and a
            mouse steer. The valley at 2 m loads on an M4 Max in 4.9 s.
            At 2560 by 1600 it holds the display's 60 frames a second at
            1.4 pixels and draws 52 a second with every voxel
      - [x] The slabs draw after the marched boxes, and the boxes of
            stray cells ahead of them. The valley shaded 0.82 solid
            fragments a pixel and showed 0.02. Its frame from within
            falls by 0.5 to 1.1 ms and S4's by 0.35
      - [x] The objects that hold glass pack into pages first, and a
            material that passes light marks no tile for the mirror's
            module. The valley's frame from within falls by 0.6 to 0.7
            ms on Quest, to 9.6 to 12.6, and no image changes. Boxes
            outside the eyes left out, the glass in one pass, and a
            higher GPU level gain nothing
      - [x] A frame that sorted the valley's boxes took 6 to 7 ms on the
            Quest's CPU, and one took 12.1 ms at a walk, over the 11.1
            of 90 frames a second. A `BoxSorter` makes each sort on a
            thread, ahead of need. The worst frame at a walk falls to
            4.9 ms and no frame of a flight takes over 6.5. At rest the
            app takes 1.9 to 2.7 ms on one core of six
8. A view's history
      - [x] A view's history reads under a Catmull-Rom filter, and an
            option sets the pixels a voxel spans while it keeps its
            history. The lead called the bilinear read blurry in the
            headset twice and the filter much better. The history takes
            2.4 to 2.7 ms on Quest with the filter, from 1.65
      - [x] A history's depth codes reach a 4096th of a cell from the
            eye, from a quarter. The lead grew the valley past life size
            to walk under its trees and saw the water behind a tree
            through it. A face nearer than the codes reached kept the
            history of what stood behind it
      - [x] Every pixel keeps its history, and the option for the
            pixels a voxel spans is gone. The lead raised the count as
            far as a trial build went on 2026-12-02, called the history
            obviously better on everything, and asked for its cost on
            Quest to fall
      - [x] A history's boxes draw at a part of the target's width and
            height, which an option sets, and the history fills each
            pixel from the frames before. A fast point keeps fewer
            frames of history. At 0.7 of each side the valley's frame
            from within takes 10.2 to 13.4 ms on Quest, from 14.0 to
            18.1 at every pixel and 11.6 to 15.2 with no history
      - [x] The Quest's gallery keeps a history at 0.7 of each side
            unless a property turns it off. The lead judged it in the
            headset on 2026-12-04: "this looks great as is", and "I
            PREFER the shimmer to be fixed"
9. The frame budget
      - [x] A budget fits the gallery's frames to 9.4 ms on the Quest's
            GPU. One cut lowers the part a frame draws at toward 0.5 and
            raises the detail toward 3, and gives back under the aim. A
            property sets the aim and each limit. The valley holds 87 to
            91 frames a second at rest and through walks, from 55 to 91
      - [x] The lead judged the budget in the headset on 2026-12-06:
            "This looks pretty good". Over the two minutes logged the cut
            reached a part of 0.5375 and a detail of 2.7. The budget's
            properties stay
      - [x] The budget rises where a view leaves time. Its cut passes a
            best rung above the start, a part of 1 and a detail of 1
            unless a property sets them. The valley's table draws every
            pixel in 7.8 to 8.0 ms, and the stands within it rest where
            they did
      - [x] The lead looked at the rise in the headset on 2026-12-10:
            "It looks really good!"
      - [x] Late frames cut the budget at once, ahead of the runtime's
            count of the GPU's time. Three late frames of the last 45
            deepen the cut as for a reading of the least time they took.
            A jump into the high stand ran two seconds at 56 to 84 frames
            a second. It runs one second at 81 to 85 at most, and no
            rest, spin, or walk cut on late frames. The lead snapped from
            the sky to the valley in the headset and said it felt great
      - [x] The gallery's budget aims at 7 ms, which leaves a game's
            draws room. The high stands rest at the least rung, which
            the lead called incredible in the headset
10. Foveation
      - [x] B9's fixed foveation by the runtime's foveated inset. The eyes
            draw their whole fields at half the pixels, and an inset view
            in each draws the middle at the whole pixels. The eyes leave a
            hole under the insets. At the eyes' own voxels the lead saw the
            inset's edge. At the inset's voxels the lead judged it
            excellent. Under the budget the high stand then rests at
            0.6375 and 1.9, from 0.5625 and 2.5, and the walk rests where
            the eyes alone do
      - [x] The gallery draws the foveated inset with the eyes at the
            inset's voxels by default. A bench scene draws the eyes
            alone
      - [x] The eyes leaving out the boxes under the inset's hole lost.
            It saved 0.3 ms at the high stand and nothing at the others.
            A box that fails the hole's depth costs little
      - [x] The eyes' voxels coarsening past the inset's edge lost.
            Grown even to twice the inset's detail right at its edge,
            they saved nothing measurable
      - [x] Each pair's sort leaves out the boxes outside its eyes'
            fields turned out by 20 degrees. That saves 0.6 ms at the
            high stands and 0.4 ms at the low one, and 0.3 to 1.0 ms
            while the view turns 45 to 180 degrees a second. Turning
            costs the CPU 0.05 to 0.3 ms a frame, and no frame waited on
            a sort. The lead turned fast in the headset and saw no block
            show late
11. Load time and memory. On 2026-12-06 the lead put load time first,
    then memory and OOM, then disk
      - [x] A load with the foveated inset took 1.1 to 1.2 s longer
            because each pair built its own pipelines. The inset's pair
            now draws through the eyes' pipelines. The valley's baked
            load takes 4.41 to 4.71 s with the inset, from 5.59 to 5.96,
            and 4.46 to 4.61 s without it
      - [x] One start of the app died in its load. wgpu freed a finished
            encoder on the load's thread and met a wild pointer in its
            texture tracker. A build with wgpu's strict asserts, started
            over and over, would show where the pointer comes from. On
            2026-12-07 one built start of six lost the device in the same
            wait of the shadows' fill. Later that day three of eleven
            built starts had failed, one of them on a wild pointer while
            the mirror rays' structures built. Each failure came while a
            thread other than the frame's submitted and waited. A baked
            load runs no fill. The valley's still makes fifteen such
            submits. wgpu 31.0.1 does not end the failures. On 2026-12-09
            two of six built starts on it died as the structures' batches
            began. All five baked starts landed. The failures came from
            two threads on one Vulkan queue. The OpenXR runtime submits
            to the app's queue inside the frame loop's calls, where a
            load's submits met it. Each submit now holds a `GatedQueue`'s
            gate, which the Quest app's frame holds around those calls.
            All 43 gated built starts landed. None of their 31 logs kept
            whole holds a sign of the two meeting. With no gate 19 of 24
            logs hold one. Four of the 28 starts with no gate failed
      - [x] A shadow ray of the bake crosses a tile with no cell in one
            stride. The valley's bake takes 10.2 s on Quest, from 14.4 to
            15.2, and its load 49 s, from 54
      - [x] The eyes show gray for 49 s until the valley lands. The tiles
            take 32 s of them and the bake 10. The lead ruled for a baked
            file on 2026-12-07. The desktop app's `bake` writes a model's
            file, and a load reads a current file in place of the build.
            The valley lands on Quest in 3.7 to 4.5 s from a file this Mac
            wrote, and no image changes
      - [x] A built load held about 4,000 megabytes at its most on Quest,
            2,793 of them on the GPU, where the headset has about 4,700
            to give. The mirror rays' structures build 250,000 quads a
            submit. The device takes its memory in smaller blocks. The
            GPU holds 1,565 megabytes at its most and a built load about
            2,800. A baked load takes 4.25 to 4.80 s, from 3.44 to 3.91
      - [x] A thread for the structures' builds won the baked load's
            second back. One of its three starts died before the queue
            had a gate. Behind the gate the valley's baked load takes
            3.34 to 3.64 s, from 4.47 to 4.74, and 32 of 32 starts land
      - [x] Compacted structures give back about 500 megabytes.
            wgpu 30.0.1 hung a load that compacted beside a frame's
            submit. On wgpu 31.0.1 the structures' thread compacts each
            batch. The GPU holds 1,008 to 1,016 MB once the valley
            loads, from 1,516 to 1,532, and a baked load takes about
            0.1 s longer
      - [x] The structures' thread starts before the view's pages, and
            the Quest app keeps its pipeline cache between starts. A
            baked load with a warm cache takes 2.65 to 2.81 s, from 3.48
            to 4.03. The app holds up to 180 MB more as it loads
12. Glass's cost
      - [x] A ray steps to its tile's surfaces through the tile's bits.
            The fish tank takes 4.65 ms on Quest, from 4.98
      - [x] Two trials lost. Clip distances would start a glass fragment
            only where its ray crosses the surfaces, and Quest's driver
            fails them under multiview. A walk that shades its surfaces
            in a loop of their own runs a third slower
      - [x] The most glass at half size can save. A quarter of the
            glass's pixels saves the fish tank 1.5 ms on Quest, the potion
            1.0, and the lantern 0.6. A second pass over the glass, a read
            of the eyes' depth, two targets, and a pass over the eyes come
            out of that
13. S6, the moving scene, joins the bench scenes. Its motion is a
    scripted function of time. The box view then moves a placement each
    frame: its matrices, the boxes it shares space with, and its lit
    words
      - [x] S6 starts as eight seeded cubes that drift and turn through S1's
            art room. Two of them pass through each other. On Quest the
            still scene takes 1.85 to 1.89 ms. The moving cubes take 2.40
            to 2.56 without their shadows and 6.23 to 6.59 with them. A
            frame's CPU work rises from 0.11 ms to 0.53
      - [x] A box that shares space with a mover writes its hit's depth.
            A list of the boxes it crosses each frame drew S6 exactly and
            0.1 ms faster without the shadows. The list lost because a box
            reads only its page's cells: a mover could not leave its page.
            Hit depth differs from a still view on up to 41 of 65,536 edge
            pixels
      - [x] The shadows' refill casts a still tile's rays from the corners
            its still casters leave lit through the movers alone. S6 takes
            6.0 ms, from 8.9. The movers' 25,000 record cells take about
            3.4 ms. Their walks through the room take 2.7 of it. Strides
            over empty bricks of 4 cells gained nothing. Casting through
            the movers first lost 0.7 ms
14. S6's motion cost. With the cubes held at 4 s and at 9 s, the refill
    took 3.2 and 5.4 ms on Quest, and the moving runs' draw about 0.3 ms
      - [x] The refill fills only the faces an eye can see. S6 held at 9 s
            takes 4.05 ms, from 8.1, and at 4 s 3.75, from 5.4 to 5.8
      - [x] A still map across the sun tells a mover's corner where the
            room leaves it lit or dark. Alone it takes S6 held at 4 s to
            4.7 ms and at 9 s to 7.8. Over the faces' cut it saves 0.3 to
            0.4 ms more
      - [x] With both, the moving S6 takes 3.6 to 3.75 ms at p50, from
            5.8 to 6.2, and 4.3 to 4.5 at p99, from 7.2 to 8.0
      - [x] A mover's box that shares space with nothing kept its faces'
            depth for the early depth test and lost. Runs that took turns
            with and without it put S6 within 0.04 ms
      - [x] The moving runs draw before the opaque ones. Their hit depth
            then rejects the opaque fragments behind them before they
            march. Held at 4 s and 9 s without shadows, S6 takes within
            0.03 to 0.15 ms of a still view of the pose, from 0.3. One
            pass for all the moving runs gained nothing
      - [x] The moving S6 now takes 3.2 to 3.5 ms at p50 and 3.9 to 4.0
            at p99, 2.1 to 2.3 without its shadows, and the still S6 1.85
15. B3's run of the box raster at p99 on S1 and S5. S9 timed the other
    arms
      - [x] S1 takes 2.07 ms at p99 at the most. S5 sits on the 3.5 ms
            line: its p99 tops it in 9 of 15 windows, by up to 0.18 ms.
            No run logs a stale frame. At 0.8 of the size S5 takes 2.80
      - [x] Shading trims take about 0.1 ms off S5. Its p99 then runs
            3.28 to 3.48 and tops the line in 1 of 12 windows
16. The reference rules B5 needs before it runs: the shadow memo's tier
    rules and `msaa4`
      - [x] The contract takes none of the research's shadow rules. A
            light that moves every frame falls under decision 12. Detail
            and the history are the box view's options, and the reference
            draws every voxel at every pixel, so coarser shadows on coarser
            copies need no rule
      - [x] B5 measures whether long shadow rays need a maximum distance
      - [x] `msaa4` moves to step 18 because no shadow depends on it
17. Shadows for every light, which B5 grew into. A still light fills as
    the view builds and costs no frame time. What moves takes its rays
    from the frame budget
      - [x] A study of what the sun's shadows cost and what other lights
            would. Still views, turns, and jumps cost nothing because the
            view fills every cell as it builds. A sun that moves refills
            every cell: about 4 frames for the median trial model and
            about 1,000 for the valley. The box view draws no point or
            spot light and ignores the sun's shadow granularity
      - [x] The project lead ruled on what follows: every kind of
            shadow, with switches per light and per object, as a knob
            the frame budget turns. A scene holds few moving lights and
            as many torches as fit. A day's sun moves only in some places
      - [x] The box view follows each light's shadow granularity and
            errors on a light it can't draw. A sun without a shadow lights
            every corner. On an unshadowed L-shape, `view-check` differs
            from the reference only in a reflection the box view cuts.
            The bench's golden scenes cast their shadows per corner, so
            the box view draws them. A point or spot light, a second sun,
            and a per-pixel or per-face shadow error
      - [x] Still point and spot lights with their corner shadows, and a
            room of torches in the headset. A tile takes at most
            `tile_lights` lights, 8 in the bench, and a scene past that
            fails its load. Lights match the reference within 0.042% of
            pixels. The torch hall's 12 torches take its Quest frame from
            3.0 ms dark to 8.7 ms at full size: a light that reaches every
            pixel costs about 1.5 ms
      - [x] A setting on each still light: its light baked at each face
            corner by a GPU pass, or shaded per pixel as now. The project
            lead ruled for it on 2026-12-15. Baked, the torch hall takes
            4.25 ms on Quest against 8.7 per pixel and 3.0 dark. A baked
            light shows no highlight and counts toward no tile's
            `tile_lights`. After a look in the headset on 2026-12-16, the
            project lead found baked fine and kept both shadings
      - [x] Two head words before each tile's lit words point at its
            lamps in place of a hash table. The vertex stage reads them.
            On Quest the torch hall takes 3.9 ms baked and 8.2 per pixel,
            down from 4.3 and 8.7
      - [ ] A switch on each light for the shadows of moving objects,
            which the project lead ruled for on 2026-12-15
      - [ ] Shadow rays through hardware ray queries, timed against the
            grid walk
      - [ ] Moving lights, their rays from a budget the frame budget sets
      - [ ] A switch on each object for casting and taking shadows
      - [ ] A sun that moves, its shadows refilled nearest first
18. Antialiasing and the research's `msaa4` rule. A look in the headset
    judges near edges under the history, and a run times the box raster
    with 4x MSAA
19. B8 to B12. B12 runs the box raster on each phone first

## Optional

No step needs this work yet. An item joins the steps when a need or the
lead's ruling picks it up.

- [ ] Movers in a scene with coarser copies, glass, bloom, or mirror rays.
      A view with movers errors on each. The valley draws coarser copies by
      default
- [ ] A line in the frame budget for the mirror rays
- [ ] B4's depth and motion vectors, and a level for each of the two
      narrowest octaves
- [ ] The walk's cost, a mirror ray through glass and from it, an eye
      inside a material, and the order of the boxes between sorts
- [ ] An eye inside an opaque cell. The reference and the box view draw
      apart there, as inside a bush's leaf
- [ ] Quad views, four views of 840 by 880. By the split they gain S1 and
      S4 a quarter and cost S5
- [ ] The valley from within at every pixel. At 1.4 pixels it took 11.5 to
      15.5 ms on Quest from 25 to 300 m over a forest. More marched boxes a
      tile and two rewrites of the march's loop lost. The history and the
      budget now hold its frames
- [ ] A cut takes the eyes' part and detail before the inset's
- [ ] Memory and OOM with about ten valley-size maps. It waits on whether
      a game holds maps that large
- [ ] The load's peak. The Quest app has held up to 180 MB more as it
      loads since the pipeline cache and the early structures' thread
      landed
- [ ] The maps' size on disk
- [ ] The reference's brick LOD and boxes that span several tiles with
      their cells whole. They wait on the lead's ruling
- [ ] Glass at half size, an option that is off by default. It waits on
      the lead's ruling

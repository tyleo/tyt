# Render speed

Status: **open**, drafted 2026-12-17. The project lead took A and B on
2026-12-17 and ruled the decisions below. A's first item is built: the
glade's still at 960x600 takes 5.4 s of CPU in place of 28.4, and its image
matches the old one byte for byte. Brick skipping and shared corner shadows
take the still to about 4.5 s, again byte for byte. The report's flipbook
frames now join only the lattice they change, which cuts the report's cost
from about 19 s to about 5 s with the same text. A's second item is built
too: a clip keeps one scene, and each pose changes only what it moves. The
glade's 97-frame video at 160x100 drops from 131 s to about 1.5 s. Walks that
leap whole empty cubes, tighter culls, and shadow memos kept per band of rows
then take the same video at 960x600 from about 144 s to about 9 s, with about
84 s of CPU. The still drops to about 1.3 s of CPU. Every image and video
matches the old one byte for byte. The project lead
asked for a plan that cuts `vxl object render`'s time by a wide margin, with
quality trades allowed. A Claude session iterates on these renders, so a
render should take under a minute and a still far less.

## The case

The glade in voxel-creations-2 holds 1.94 million voxels at 1 cm in about 430
objects: one 480x220x370 terrain object and the parts of about 40 animals. Its
24 s clip moves 356 parts and swaps 7 flipbooks. Its video of 577 frames at
960x600 took 32 minutes. Each iteration also voxelizes the scene, which took
36 s.

## Where the time goes

The runs below used a release build of main at 13786f90 on the M4 Max. Other
sessions loaded the machine, so the seconds vary by about 20%. The ratios
held from run to run.

| Run | Seconds |
| --- | ---: |
| A still at 960x600 | 2.1 |
| The same still with the terrain object alone | 0.9 |
| The same still at 16x10 | 0.8 |
| A video of 49 frames at 16x10 | 21.6 |
| A video of 49 frames at 960x600 | 87 |
| The GPU box view at rest, the whole run, at 960x600 or 1920x1200 | 1.0 |
| Voxelize with the report | 28.5 |
| Voxelize without the report | 9.3 |

Findings:

1. **Each ray pays for every object.** For each primary, shadow, and mirror
   ray, `voxrender-cpu` builds a grid ray and a walk for every placement,
   with no test against the placement's bounds first. That setup takes
   about 80% of the render threads' samples. Dropping the 430 animal parts
   takes the still from 2.1 s to 0.9 s
2. **A video rebuilds the scene twice a frame.**
   `RenderScene::from_posed_vox_main` looks up each voxel's material in a
   SipHash map. `PoseRenderer::new` builds a scene for every pose to frame
   the views, and each frame then builds its scene again. Each build takes
   about 0.43 s on one thread while the other threads wait. At 16x10, where
   drawing costs almost nothing, the glade's 97-frame clip takes 98 s. A
   still builds three scenes
3. **The voxelize report runs on one thread.** Its pass over detached
   pieces takes 19 of voxelize's 28.5 s. Without the report, sampling takes
   about half of the 9.3 s. Saving takes the rest, mostly deflate on one
   thread
4. **The GPU renderer already draws this scene.** voxrender-wgpu's box view,
   the realtime renderer built for Quest, draws the glade at rest through
   the desktop bench in 1.0 s for the whole run, almost all of it load and
   build. Against the CPU reference, 5.6% of its opaque pixels differ by
   more than 8 of 255, with a mean difference of 1.4. By eye the two
   images match

## Proposals

### A. Lossless fixes to the CPU path

These change no pixel. The CPU reference keeps its role for goldens and hero
shots, so it should be fast in any case.

1. A tree over the placements' boxes tests each ray first. Walks start only
   for the placements the ray reaches. A walk leaps each empty cube of 4,
   16, or 64 cells in one step, and a face casts each of its corner shadows
   once
2. A clip builds its scene once. Each pose changes only what it moves: the
   placements' transforms, the flipbook frames that show, and posed
   material values. Views frame from bounds, without building scenes
3. A video renders several frames at once as well as rows within a frame
4. A flipbook frame in the voxelize report joins only the lattice it
   changes. The save uses a faster deflate level or deflates in parallel

Expected for the glade: a still under a second, a frame of the video in 0.15
to 0.3 s, and the whole video in 1.5 to 3 minutes. Voxelize with its report
drops to about 10 s. These estimates come from the measurements, not from
built code.

### B. The GPU renderer in vxl

`vxl object render` draws through the box view on the Mac's GPU, under a flag
or by default for review. A still costs about a second at any size. A video
pays the load once, then a few milliseconds a frame and the encode. That puts
the glade's 577 frames near 10 to 20 s, an estimate.

The image stays close to the reference without matching it exactly. The box
view can also smooth edges by averaging jittered frames, which the reference
never does.

The work:

1. vxl's render record maps onto the box view: views, rigs, sky, bloom, and
   background. The desktop bench already draws a model under vxl's `hero`
   view and `studio` rig
2. Each frame poses the moving parts and flipbooks from the clip
3. Today a view with moving parts errors on glass, bloom, mirror rays, and
   coarser copies. The glade's water likely needs mirror rays, so that limit
   goes
4. The CPU reference stays behind a flag for exact images
5. A frame never mixes with the frames before it. The box view's history
   follows the eyes but not a moving part, so a clip played through it
   smears what moves. Each pose can still smooth its edges by averaging
   jittered draws of the scene held at that pose

### C. Reuse across a still camera's frames

Under a still camera most pixels match from frame to frame. A frame can
retrace only the pixels whose primary, shadow, or mirror rays reach a moving
part's bounds in either frame. It loses nothing but adds much complexity, and
B makes it unnecessary.

## Order

1. A first. It loses nothing, stays in `voxrender-cpu`, `voxrender`'s scene
   build, and voxsmith, and gets stills and short clips well under a minute
2. B next, for whole videos under a minute
3. C only if B fails

A draft switch on the CPU, with half size, shadows per face, and no mirror
rays, was dropped. It keeps the rebuild each frame, so a video still takes
many minutes, and A does better without a loss.

## Decisions

1. vxl depends on the GPU renderer as it does on its other crates, with no
   feature of its own
2. Review renders default to the GPU and take its small differences. The
   CPU reference stays behind a flag for exact images
3. B's owner is the project lead's call. tyt-2 is building animation in
   the box view and raised taking B whole
4. A's second item builds on `posed_placements`, which tyt-2's animation
   work adds to `voxrender`, so each frame moves placements in a kept scene
   without a second walk of the hierarchy

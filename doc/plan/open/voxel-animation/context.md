# Voxel animation context

_Background for the [voxel animation plan](README.md)._

This page explains how the SDF-to-voxel tools affect the way an animated model looks and what the GPU research says it costs to render. Both were last checked on 2026-11-29. Nobody has animated a model yet, so the advice about joints is untested. See [model evaluation](../../../ref/sdf-doc/model-evaluation.md) for what each call computes.

## Rigid Parts

Without `--flatten`, `vxl sdf-doc voxelize` never samples a rotation. Under `--frame world` and `--frame local` alike, a part samples unrotated and its node carries the rotation. `--frame world` folds each path's offsets into the sample shift, so translations stay on the world lattice. `--flatten` samples each part at its pose on the grid of the nearest joint or root part above it. A joint samples unrotated and keeps its node.

1. A turned part's grid turns with it. On small limbs this reads like a stylized voxel-rig game. It shows most where large flat faces meet at a joint
2. A pivot on a cell corner or a cell center keeps quarter turns exact on the parent's lattice. Any other pivot can land a quarter turn off the lattice. Every pivot off a cell corner gets an extra `voxels` child node
3. Surface fill runs per part and counts cells outside the part's grid as empty. Each part keeps a closed shell, its joint face included, so a turned limb never opens a hollow
4. Patterns read the frame position of their primitive and ride their part
5. Steps reach only their own part. `coat` treats a limb's joint face as exposed, which surprises on downward coats such as dirt or moss. Contact shading and decals cannot cross a joint, so each part paints its own side
6. Translation keys in whole voxels keep a part on its neighbors' lattice and give a crisp held-frame look. Other keys slide it off, which is fine for smooth motion

## Joints

A child part can end in a ball centered on its pivot: a sphere, a capsule, or a `roundCone` end. The ball sinks into the parent and reads the same at any angle, which hides the seam. The parent can carve its own socket because `carve` reaches its own grid.

Two objects covering one world cell at rest both draw it. With different materials the cell can z-fight or differ between renderers. The ball belongs inside the parent's shell, where surface fill has emptied the interior. `--flatten objects` resolves overlap within a joint's object by letting the later part win. A joint and its parent keep separate objects, so their overlap stays.

## Posed Frames

A posed frame samples the SDF posed at one time, on the world lattice.

1. Each frame is deterministic. Membership is the sign at cell centers, and the lattice anchors at the world origin, so frames share one lattice with no drift. The arithmetic is platform-stable `f64` except `twist` and `bend`, whose cells within rounding of the surface can differ between platforms. Per-frame goldens need to avoid them
2. Motion aliases. As a surface moves part of a voxel, cells pop one at a time where their centers cross it, and slow diagonal or rotating motion boils along its edges. Whole-voxel moves per frame and low held frame rates keep it down. Slow turns of long limbs boil the most
3. Thin features blink. A feature thinner than a voxel shows only where cell centers fall inside it, so antennae, blades, and tails flicker between frames
4. Loose voxels come and go. Nothing prunes small pieces. `--report` counts face-connected pieces and flags detached ones per frame
5. `smoothUnion` and `union` pass on the frame position of the nearest operand, the earliest winning a tie. At a blended elbow the switch line moves with the pose, and a pattern seam crawls across the joint. Plain colors are fine. `intersect` and `subtract` always take their first operand's frame position, which stays stable
6. Voxelize time and memory grow with the frame count. Surface fill keeps only shells, which cuts both

## Posing a Frame

Nothing in sampling is random. Patterns and `displace` hash an explicit `seed`, 0 when left out. A frame still matches its neighbors only when every frame samples the same way:

1. Every frame uses the same seeds. A loop that gives each frame its own seed re-rolls grain and noise every frame. `speckle` re-rolls even with fixed seeds because it hashes world-aligned cubes anchored at the world origin and stays pinned to the world
2. Every frame draws the same values from `random`. A generator advances on each draw, so a frame loop that shares one generator gives each frame different values. A loop that makes each frame's generator from the same seed gives every frame the same draws
3. A frame poses through transform methods such as `rotate` and `translate`. A transform carries the point back to the shape's frame, so the pattern rides the shape. A primitive whose arguments change per frame, such as a `capsule` with recomputed endpoints, evaluates in the part frame, and the shape moves through a pattern that stays put
4. The pose transform wraps `displace`, `twist`, and `bend`. `rock.displace(...).rotate(...)` turns the bumps with the rock. `rock.rotate(...).displace(...)` pins the bumps in the world while the rock turns under them. A pattern follows the rotate in either order
5. `coat` sides are fixed directions in the part frame. An upward coat stays on top as a limb turns, and the coat follows the limb's posed shapes. `set` points stay where written unless the SDF script transforms them. A pattern on a `coat` or a `set` reads the cell center, not a shape's frame position, so its texture slides across a posed limb
6. A part offset poses too. Under `--frame world` the offsets on a part's path move its shapes and their patterns together, and only the sampling lattice stays fixed

## GPU Costs

The [voxrender-wgpu research](../voxrender-wgpu/reference/research.md) prices animation in four places, which its scene S6 measures. The view's [history](../voxrender-wgpu/implementation-decisions.md#a-views-history) came after the research and adds a fifth:

1. **Lighting.** A moving part invalidates its faces' shadows and the light-space tiles under it. The frame refills them (3.8, item 8). A crowd lands on the over-budget fallback to per-face shadows
2. **Overlap.** A rig holds many small placements that overlap at the joints. Overlap is the remaining top-level cost (3.5)
3. **Pass changes.** A material whose pass crosses zero moves its placements between the opaque and transparent paths (3.9) and changes corner occlusion
4. **Flipbook memory.** Every frame stays resident in the brick pool. A frame change invalidates light tiles as an edit does
5. **History.** A view blends each pixel with up to 63 earlier frames, and it finds where the last frame showed the pixel from the eye's motion alone. A part that moves while the eye holds still can trail. A flipbook swap fades in instead of cutting: with the head still, a 0.1 second blink reaches about 13% of the lids. A palette track lags and flattens. B4's motion vectors cover moving parts. A change in place needs the history to drop the pixels that changed

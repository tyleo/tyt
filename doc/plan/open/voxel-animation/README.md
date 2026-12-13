# Voxel animation

Status: **open**, drafted 2026-10-19. The design was settled on 2026-12-12, and none of it is built yet. [examples.md](examples.md) animates one model four ways, each shown as its SDF script, its `.sdfj`, and its `.voxj`. [context.md](context.md) holds what the SDF-to-voxel tools and the GPU research say about animated models.

## Goal

You can describe an animation to an agent and it will produce clips. The clips start in the [SDF script](../../../../projects/sdf/sdfj-builder/docs/typescript-api.md#sdf-scripts). The script builds a `.voxj` that carries the clips. The design serves the `voxrender` contract first and glTF export second. The CPU reference renderer draws single moments of a clip as stills for the agent to review.

The work splits into three tracks:

1. [voxj and voxcore](#voxj-and-voxcore): the animation model and its wire format
2. [SDF scripts and sdfj](#sdf-scripts-and-sdfj): clips written in TypeScript, carried through `vxl sdf-doc build` and `voxelize`
3. [Rendering](#rendering): clips played in `voxrender-wgpu` and posed in the CPU reference

## Model

Each animation is a clip. A clip holds tracks on one timeline. Anything that refers to a clip uses its index, like other references. A clip's name is a label, like a node's. sdfj's `names` map lists exported clips, the same way it lists every other export. There are three kinds of tracks:

1. **Rigid tracks** drive a node's position, rotation, or scale. Each moving piece is its own voxel object. Playback moves placements and doesn't touch voxels. Most motion rides rigid tracks
2. **Flipbook tracks** pick which frame a flipbook shows. Each frame is its own object. Fire, water, and squash and stretch take this kind
3. **Palette tracks** drive a material property, such as a pulsing `emissiveStrength`

Rigid tracks move freely. A part turned 5 degrees carries its voxels on its local grid, off the world grid. Only flipbook frames sample the world grid anew.

Time counts seconds. A rigid or palette track interpolates by glTF's `STEP`, `LINEAR`, or `CUBICSPLINE`. `STEP` gives the held-frame look. A flipbook track always steps. A node's transform sets its rest pose. A playing track replaces the property it drives.

## voxj and voxcore

voxj stores clips in an `animations` list in `runtimeState`. The list is always present, and a file with no clips writes it empty. Every clip writes all three of its track lists, even empty ones. Timing, interpolation, and rotations follow glTF. Rotations are quaternions. voxj writes keyframes as plain JSON arrays where glTF uses binary buffers. A rigid track animates the position, rotation, or scale in a node's `transform`. A palette track points at a material by three indices: the palette, the material in that palette, and the property. Its `values` hold the numbers themselves, not value-pool ids, because playback blends between them. The [examples](examples.md) show each kind of track.

A node draws every object it places, so a flipbook needs a different kind of node. Each voxj node gets a `kind`. A `"node"` is the node voxj has today, with a transform, child objects, and child nodes. A `"flipbook"` has a transform, a `frames` list of objects, and the `restFrame` it shows while no clip plays. A flipbook has no children, so a rigid part that rides along with a flipbook sits beside it under a plain node. A flipbook track picks frames by their place in the flipbook's `frames`.

voxcore holds clips natively because meshing, rendering, and several bridges all read them. Tracks reference nodes and materials by branded id. Releasing a node, a material, or a property errors while a track still targets it, the same way releasing a node errors while a parent still lists it. The error lists the clips. A game finds a clip by its label through `clip_ids_by_name()`, which builds a map from labels to clip ids and errors when two clips share a label.

`vxl animation list` and `vxl animation show` let you and the agent check what a script or an import produced. `vxl animation remove` drops a clip or one of its tracks, which clears the way for a release. Clips themselves come from SDF scripts and imports.

Bridges:

1. mvox: MagicaVoxel's transform-node keyframes map to rigid tracks and its per-frame shape models to flipbook tracks. Both sit in `MVoxExt` today and promote to clips
2. vmax: `animations.vmaxa` is stored opaque. Reading it needs reverse engineering
3. `vxl object mesh`: rigid tracks write as glTF channels. A flipbook track writes one node per frame with step-keyed `KHR_node_visibility`. Palette tracks write through `KHR_animation_pointer`. `meshdoc` has no animation model yet. `gltf-meshdoc` only keeps a read file's animations as ext. A glTF import sorts each channel into a track list by its target path

## SDF scripts and sdfj

An agent writes clips in the SDF script, next to the parts and materials they move. Two existing commands carry the clips from there into a `.voxj`. `vxl sdf-doc build` runs the script and records the clips in the `.sdfj` with everything else. `vxl sdf-doc voxelize` then turns that document into voxels. Along the way it rewrites each clip to point at the `.voxj`'s nodes and materials in place of the script's.

### Parts already form a rig

An SDF script can split a model into [parts](../../../../projects/sdf/sdfj-builder/docs/typescript-api.md#parts). Each part voxelizes into an object under its own node at the part's pivot. The nodes form the same tree as the parts.

Rotation is what makes this a rig. A part's voxels are sampled as if the part were unrotated. Its rotation goes on its node instead. A clip turns a part by rotating that node.

`--flatten` merges parts into fewer objects, and it keeps nodes only for root parts, flipbooks, and parts marked `joint`. Every other part loses its node, which leaves a clip nothing to rotate. A rigid track can only target a root part, a flipbook, or a joint, and sdfj validation rejects a track aimed at any other part. Marking the part `joint` gives it a node to target.

### Clips in the script

A clip is a value, like a part or a material. The script makes one with `clip`, and the default export lists it next to the parts:

1. `clip(name, tracks)` makes a clip from its tracks
2. `rigidTrack(part, path, interpolation, keys)` moves or turns a part
3. `flipbook(name, options, frames)` makes a part with one list of steps per frame, and `flipbookTrack(flipbook, keys)` switches between the frames
4. `paletteTrack(material, property, interpolation, keys)` drives one of a material's properties

A track takes the part or material value itself, so a name only shows up where its part is made. The root part has no variable, so `root` stands in for it. A flipbook's frames have no names. Each frame's object takes the flipbook's name, and a track picks frames by number. The [examples](examples.md) show each call in a full script.

### Materials a track drives

A palette track changes one material, so we have to know which materials are the same material. Say a model has a plain red and a glowing red with the exact same color, and only the glowing red pulses. The plain red shouldn't pulse with it. But twenty objects that all use the glowing red should pulse together, because they share one material.

A material is whatever one `material(...)` call makes. The call takes an `intern` option that's on by default, as in `material({ ... }, { intern: false })`. The builder merges identical interned materials before it writes the `.sdfj`, and an interned material only merges with other interned ones. `voxelize` then writes each sdfj material as its own palette material. A material that a palette track drives usually sets `intern: false`, and the `vxl-model` skill teaches that.

### Tracks move from sdfj to voxj

sdfj and voxj both keep their tables under `main.runtimeState`. sdfj's `runtimeState` gets the same `animations` list voxj has, but its tracks point at sdfj nodes and materials. `voxelize` points each track at what its node or material became in the `.voxj`. A track that turns a part ends up turning that part's node, so the part spins around the pivot the script gave it. Sometimes `voxelize` adds an extra node under the part's node to shift the voxels onto the grid. The track still turns the part's node, which carries the extra node with it.

Each kind of track changes form on the way:

1. **Rigid tracks** use the script's units. A move counts meters, and a turn is an `[axis, degrees]` list like a part's `rotation`. `voxelize` converts both into a `.voxj` node's transform. A root part's moves stay in meters, and every other part's moves become voxel counts. A turn becomes a quaternion, the form glTF stores rotations in. glTF always turns the short way between two keys, so a turn of more than 180 degrees needs keys in between. Under `--flatten`, the parts between a joint and the node above it lose their nodes, and their turns move onto the joint's node. `voxelize` adds those turns into each key
2. **Flipbook tracks** switch between a part's frames. A flipbook part writes a flipbook node in both files, and each frame becomes one of its objects. `--flatten` keeps a flipbook's node, as it does a joint's, and voxelizes the frames on the flipbook's grid. `--tile` cuts a large part into cubes with one object each, which would spread each frame across several objects. `voxelize` errors on a flipbook part under `--tile`. A flipbook's frames come from one of two places:
   1. **Authored frames**: the script builds each frame separately
   2. **Posed frames**: the script poses the model at each key time, and `voxelize` turns each pose into voxels on the world grid. Posed frames give bends, smooth elbows, and squash and stretch without a rig. Today a script can pose a frame by moving and bending its shapes. A frame holds steps, not parts. A bend inside a bend chains transforms with the inner turn first, as in `foreBox.rotate("z", elbow, elbowPivot).rotate("z", shoulder, shoulderPivot)`
3. **Palette tracks** point at a material in the script. An sdfj material keeps its properties by name, so `voxelize` turns the property's name into its index in the palette. When `shades` varies that material, `voxelize` writes one palette material per shade. The track drives all of them

### Libraries

A model's named exports make its built `.sdfj` a [library](../../../../projects/sdf/sdfj-builder/docs/typescript-api.md#libraries), and another model copies parts out of it through `lib.parts`. A copied part brings the shapes and materials it references, but no clips. A clip can be exported by name like any other entry. It then gets an entry in the `clips` map of sdfj's `names`, and another model copies it with `lib.clips.greet`. Copying a clip brings the parts it drives, the same way copying a part brings the shapes it references.

### The agent loop

The `vxl-model` skill teaches the agent to make a model in a loop. The agent writes the script, builds the model, reviews it, and revises. We keep that loop for animation.

Review changes a little. A single still shows one pose, and the motion is what we want to check. So the agent reviews a filmstrip instead, with frames sampled across each clip. `--report` checks every one of those frames for pieces that came loose. The skill also teaches the [posing rules](context.md#posing-a-frame) that keep posed frames from shimmering.

## Rendering

The [render contract](../../../ref/render/contract.md) keeps describing one image of one scene. voxcore's sampler turns a clip and a time into node poses, frame choices, and material values. It lives in voxcore because `--report` poses a model to check its voxels, and that check never draws anything. voxrender copies a pose into a `RenderScene` through `set_placement_transform` and `set_voxel_material`, so every renderer plays clips the same way. `RenderScene` gains a placement visibility flag. A flipbook frame change then keeps every placement id.

1. `vxl object render` poses a clip at a time for review stills and filmstrips. Animated goldens are such stills
2. `voxrender-wgpu` samples once per frame. It holds only the GPU walk because its design settles after B3. Its plan takes [moving scenes](../voxrender-wgpu/README.md#moving-scenes) from any source. Its benchmark scene S6 scripts this plan's three track kinds without a clip format. [context.md](context.md#gpu-costs) lists the costs S6 measures
3. The bench gallery is where we watch clips play. `voxrender-bench-desktop gallery` shows a folder of `.voxj` models in a window, and the Quest app has a gallery too. Both play each model's clips. A `.glb` from `vxl object mesh` only checks the glTF export

## Build order

We build from the file format out. The first four steps never touch the realtime renderer, so they can start before `voxrender-wgpu` draws moving scenes cleanly.

We check a step off in the commit that finishes it.

- [ ] **1. voxcore and voxj**: everything in [voxj and voxcore](#voxj-and-voxcore), the sampler included. Code: `projects/voxel/voxcore`, `projects/voxel/formats/voxj`, and `projects/voxel/formats/voxj-voxcore`
- [ ] **2. vxl commands**: `vxl animation list`, `show`, and `remove`. Code: `projects/vxl/src/commands`
- [ ] **3. sdfj and the script**: sdfj's `animations` list and `clips` map, the calls in [Clips in the script](#clips-in-the-script), `intern`, and `lib.clips`. Code: `projects/sdf/formats/sdfj`, `projects/sdf/sdfcore`, and `projects/sdf/sdfj-builder/ts`
- [ ] **4. voxelize and review**: [Tracks move from sdfj to voxj](#tracks-move-from-sdfj-to-voxj), then the filmstrips and per-frame `--report` from [The agent loop](#the-agent-loop). Code: `projects/voxel/voxsmith/src/operations/sdf_doc/sdf_doc_voxelize`, `projects/vxl/src/commands/object/object_render`, and `projects/vxl/skills/vxl-model`
- [ ] **5. Playback and export**: clips in the bench gallery, glTF export, and the MagicaVoxel import from the bridges list. Playback waits on `voxrender-wgpu`'s S6, which checks that moving scenes draw cleanly

## Design notes

1. sdfj rotations interpolate as voxj's do. The two documents then agree on every pose between keys
2. `voxelize` errors on a palette track that moves a material's pass across zero. Surface fill empties a part's interior by each material's pass at build time, and a material turned transmissive would show the hollow
3. A writer whose format cannot hold a clip errors on it, and one with no flipbooks errors on a flipbook node, which would otherwise draw every frame at once

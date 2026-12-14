# Checklist

_Part of the [voxel animation plan](README.md)._

We build from the file format out. The first four steps never touch the realtime renderer, so they can start before `voxrender-wgpu` draws moving scenes cleanly.

This file changes as we work. When we touch a step, what we learn goes under it, and the step gets checked off in the commit that finishes it. The [README](README.md) holds the design each step builds.

- [x] **1. voxcore and voxj**: everything in [voxj and voxcore](README.md#voxj-and-voxcore), the sampler included. Code: `projects/voxel/voxcore`, `projects/voxel/formats/voxj`, and `projects/voxel/formats/voxj-voxcore`
  - We build it in four commits: the flipbook node, clips in voxcore, clips on the voxj wire, and the sampler
  - Code that cannot take a flipbook yet errors with `FlipbookNode`. Later steps find those sites by that name
  - A palette track can drive any property, and its values take the kind of the property's value pool. Every kind can step. Floats and ints can also blend, and a blended int rounds to the nearest integer, halves away from zero
  - Code that cannot carry a clip errors with `Clip`: the bridges and `vxl object mesh`. Later steps find those sites by that name
  - voxsmith edits check clips before changing anything. Removing or keeping objects and nodes errors on a node a clip drives, quantizing errors on a palette a clip drives, and scaling the scene errors on a clip that moves or scales a root
  - The sampler returns only what a clip drives: each driven node field, each driven flipbook's frame, and each driven material property's value. Reporting fields instead of whole transforms lets two clips drive different fields of one node
  - The first key's value applies to all times before the first key, and the last key's value applies to all times after the last key. A clip drives the same targets at every time. A negative or non-finite time errors. Looping is the caller's, using the clip's duration, its latest key time
  - `retain_clip` and the voxj validator reject a curve that can reach a bad value between keys: a scale component touching zero, an `int` leaving the int range, or a float overflowing. Each stretch's lowest and highest points are exact, the keys for a linear stretch and the zero-slope points for a cubic one. A blended flip from 1 to -1 rejects. A step flips instantly
  - Sampling goes through the state as `sample_clip(clip_id, time)`, so it only reads clips `retain_clip` checked. A blend that rounds to a value its target cannot take, such as a zero scale or a cubic rotation with no direction, errors for that time with `TrackSample`
  - A palette track's values keep their JSON spelling, so an `int` property rejects `1.0` the way an `int` value pool does
- [x] **2. vxl commands**: `vxl animation list`, `show`, and `remove`. Code: `projects/vxl/src/commands`
  - All three take `--select` and `--select-index`. `--select` matches clip names. `list` and `show` read every clip when neither flag is given
  - `show` labels each key with its time and splits a cubic key into `in`, `value`, and `out`. A rigid or flipbook track shows its node's id and name, and a palette track shows its palette, material, and property's name
  - `remove --track <kind> <index>` removes tracks of the one selected clip. voxcore's `release_clip_track` does the removal and keeps the clip's id. Every index counts within the clip as it stood before the removal
- [x] **3. sdfj and the script**: sdfj's `animations` list and `clips` map, the calls in [Clips in the script](README.md#clips-in-the-script), `intern`, and `lib.clips`. Code: `projects/sdf/formats/sdfj`, `projects/sdf/sdfcore`, and `projects/sdf/sdfj-builder/ts`
  - We build it in four commits: flipbook parts, clips in sdfcore and on the sdfj wire, `intern` on materials, and clips in the script with `lib.clips`
  - An sdfj node takes a `kind` like a voxj node. A flipbook has no `joint` key because it always keeps its node when parts flatten. sdfcore checks that a flipbook lists each frame once and rests on one of them
  - `flipbook` takes `pivot`, `offset`, and `rotation`. Every frame lists at least one step. A flipbook rests on its first frame, and one read from a library keeps its `restFrame`
  - `voxelize` errors on a flipbook part until step 4. `vxl sdf-doc build` still checks each frame's step names and `onto`
  - An sdfj rigid track drives `offset` or `rotation`. A cubic rotation's tangents are angular velocities, `[x, y, z]` in degrees per second about the frame above. A color track writes hex text, and its cubic tangents count linear light per second. A palette track on a shade errors because shades follow their base
  - sdfcore checks each track's target, times, and value count. A palette track's property and the form of its values get checked in step 4, where `voxelize` resolves the property. Until then `voxelize` errors on any clip
  - A material made with `intern: false` writes its own entry and never shares one with an identical material, interned or not. A material read from a library interns. `voxelize` still merges materials with identical properties into one palette material, and step 4 keeps a driven material and its shades out of that merge
  - The track calls check their arguments' types, including each value's form for a rigid path or a named property. sdfcore checks the track rules. `root` is a value only a rigid track takes
  - A clip can drive a part the model never places. The part then writes a node outside every root, and step 4's `voxelize` errors on a track that drives it
  - `lib.clips` copies a clip with the parts and materials it drives. A library material that one of its library's clips drives reads with `intern: false`. Copying a clip that drives its library's root part errors
- [ ] **4. voxelize and review**: [Tracks move from sdfj to voxj](README.md#tracks-move-from-sdfj-to-voxj), then the filmstrips and per-frame `--report` from [The agent loop](README.md#the-agent-loop). Code: `projects/voxel/voxsmith/src/operations/sdf_doc/sdf_doc_voxelize`, `projects/vxl/src/commands/object/object_render`, and `projects/vxl/skills/vxl-model`
  - We build it in six commits: the track rules in `check_model`, flipbook parts, rigid and flipbook tracks, palette tracks, filmstrips and `--report`, and the vxl-model skill
  - The track rules a script can break move from sdfcore into `check_model`: the time order, the value count, the target's kind, the frame range, shades, and repeated targets. sdfcore keeps the rules the builder always meets: references, at least one key, and the form of rotation values
  - `check_model` also errors on a track that drives a part the model never places, so `vxl sdf-doc build` catches it. An error shows the clip, the track call, and the part's path, like `clip "wave": rigidTrack model/lid rotation times[2] must be more than 0.5, not 0.25`
  - `voxelize` samples each flipbook frame into its own object, and a frame that keeps no cell errors. A flipbook whose frames sit off its node's lattice writes a plain node for the part holding a `voxels` flipbook, so a rigid track turns the part's node and a flipbook track switches the `voxels` node. `--tile` errors on a flipbook part, and `--report` reads each flipbook's rest frame until the per-frame report. `vxl object render` errors on a flipbook node until the filmstrips commit
  - `voxelize` carries rigid and flipbook tracks into the `.voxj`, `--tile` included. A move adds its change from the part's rest offset to the node's position, in meters on a root node and voxels below it. A turn becomes a quaternion signed nearer the key before it, and a cubic turn's angular velocity `w` becomes the quaternion rate `(pi / 360) w q`. Under `--flatten` each key takes the turns of the flattened parts above its joint, and a joint in several places gets a track on each of its nodes. `voxelize` errors on a palette track until the palette-tracks commit
- [ ] **5. Playback and export**: clips in the bench gallery, glTF export, and the MagicaVoxel import from the bridges list. Playback waits on `voxrender-wgpu`'s S6, which checks that moving scenes draw cleanly

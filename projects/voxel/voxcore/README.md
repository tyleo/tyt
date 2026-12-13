# voxcore

The in-memory voxel model at the bottom of the voxel stack. Each format has a `-voxcore` bridge crate that reads its files into a `VoxMain` and writes one back out.

## Architecture

`VoxMain<T>` holds a scene the way every format sees it. Value pools hold the shared values. Palettes bind named properties to those pools and hold the materials that draw from them. Objects are dense voxel grids whose layers reference palettes. Hierarchy nodes place objects and each other under transforms. Clips move nodes and change materials over time. `T` is the ext, the format-specific state a bridge carries alongside the scene.

Each kind of entity lives in an id pool. Ids are branded, so a material id cannot stand in for a voxel id. Ids are meaningful only within the state that issued them. Because every mutation checks the cross-references it could break, a state reached through the public API never violates a referential rule. `validate` checks a whole state at once.

The sections below build one scene up from a value pool and read it back.

## Value Pools

A `VoxValuePool` is one typed column: `bool`, `float`, `int`, `string`, `json`, or a vector of two, three, or four floats or ints. The constructor for a kind takes its values and hands out ids in order.

```rust
let mut main: VoxMain = VoxMain::default();

let colors = VoxValuePool::vec_4_float(vec![[1.0, 0.0, 0.0, 1.0]])?;
let colors_id = main.retain_value_pool(colors);
let red_value_id = U32Id::from_u32(0);
```

## Palettes

A `VoxPalette` binds each named property to a value pool. Each material picks one value id per property. The `material` module fixes the shared metallic-roughness names, such as `BASE_COLOR` for `baseColor`. Under the `color` feature, `pass` takes a material's values and gives the light its surface lets through, so a renderer and a mesher agree on what is opaque. A palette that already has materials takes `retain_property_filled`, which gives them a default value.

```rust
let palette_id = main.retain_palette(VoxPalette::default())?;
main.retain_property(palette_id, BASE_COLOR.to_owned(), colors_id)?;
let red_id = main.retain_material(palette_id, vec![red_value_id])?;
```

## Objects

A `VoxObject` is a dense grid with a build volume and an origin, on glTF's frame: Y-up, right-handed, with +Z toward the viewer. Each layer references a palette. Each live voxel samples one material per layer. Layers override back to front: a property reads through the last layer whose palette supplies it. Every cell has a voxel id, which `voxel_id` looks up from a position. An object that already has live voxels takes `retain_layer_filled`, which gives them a default material.

```rust
let cube = VoxObject::new("cube".to_owned(), TyVector3U32::new(2, 2, 2))?;
let corner = TyVector3U32::new(0, 0, 0);
let corner_id = cube.voxel_id(corner).expect("inside the grid");

let cube_id = main.retain_object(cube)?;
main.retain_layer(cube_id, palette_id)?;
main.retain_voxel(cube_id, corner_id, &[red_id])?;
```

## Hierarchy

A `VoxHierarchyNode` carries a transform, and its `kind` says what sits under it. A `Node` places child nodes and objects. A `Flipbook` shows one object from its frames at a time. Nodes form a DAG: one node can sit under several parents. `push_root_hierarchy_node_id` lists a node among the scene's roots.

```rust
let root_id = main.retain_hierarchy_node(VoxHierarchyNode {
    name: "root".to_owned(),
    kind: VoxHierarchyNodeKind::Node {
        child_node_ids: Vec::new(),
        child_object_ids: vec![cube_id],
    },
    ..Default::default()
})?;
main.push_root_hierarchy_node_id(root_id)?;

main.validate()?;
```

## Clips

A `VoxClip` is a named animation. Its tracks play together on one timeline, and each track drives a different target. A rigid track moves a node through one field of its transform. A flipbook track switches the frame a flipbook shows. A palette track changes one property of one material. Each track pairs key times in seconds with a value per key. This clip gives the root a quarter turn about Y over one second:

```rust
let quarter_turn = TyQuaternionF64::from_rotation_y(FRAC_PI_2);
let turn = VoxRigidTrackValues::Rotation(vec![TyQuaternionF64::IDENTITY, quarter_turn]);
let turn_id = main.retain_clip(VoxClip {
    name: "turn".to_owned(),
    rigid_tracks: vec![VoxRigidTrack {
        node_id: root_id,
        interpolation: VoxInterpolation::Linear,
        times: vec![0.0, 1.0],
        values: turn,
    }],
    ..VoxClip::default()
})?;
```

`sample_clip` gives what a clip's tracks drive at a time: each driven node field, flipbook frame, and material value. The first key's value applies to all times before the first key, and the last key's value applies to all times after the last key. Anything the clip doesn't drive stays at rest, and `node_transform` writes a node's driven fields over its rest transform.

```rust
let pose = main.sample_clip(turn_id, 0.5)?;
let root = main.hierarchy_node(root_id).expect("retained above");
let posed = pose.node_transform(root_id, root.transform);
let eighth_turn = TyQuaternionF64::from_rotation_y(FRAC_PI_2 / 2.0);
assert!(posed.rotation.abs_diff_eq(eighth_turn, 1e-12));
```

## Reading Back

`effective_palette` resolves an object's layer override rule once. Look a property up by name, then read its value pool through the accessor for its kind, such as `vec_4_float_values`. Inside a voxel loop, `voxel_value_id` gives each voxel's value id, and the typed column looks it up. A reader that takes any kind matches `values` once instead.

```rust
let cube = main.object(cube_id).expect("retained above");
let palette = main.effective_palette(cube)?;
let base_color_id = palette
    .property_id_by_name(BASE_COLOR)
    .expect("bound above");

let colors = palette
    .property(base_color_id)
    .expect("resolved above")
    .value_pool()
    .vec_4_float_values()
    .expect("bound to colors above");

let value_id = palette.voxel_value_id(corner_id, base_color_id);
let color = value_id.and_then(|value_id| colors.get(value_id));
assert_eq!(color, Some(&[1.0, 0.0, 0.0, 1.0]));
```

## Releasing and Compaction

A release refuses while anything still references the entity. A release that goes through leaves a hole in its id pool. `gc` compacts every pool back to contiguous ids. Call it once before a save to keep saves deterministic. It returns a `VoxGcRemap` that translates any ids held outside the main.

```rust
let spare_id = main.retain_material(palette_id, vec![red_value_id])?;
main.release_material(palette_id, spare_id)?;

main.gc()?;
```

## The Ext

Every format keeps state that voxcore has no home for: Voxel Max's material coefficients and object state, MagicaVoxel's cameras and unknown chunks, Goxel's lights and previews, Qubicle's thumbnails and metadata. Dropping that state would make a round trip through voxcore lossy. A bridge's loader stores its format's ext as the state's `T`, and its writer reads the ext back. A document loaded from a format writes back to that format exactly. A bare state writes from the scene. The core never reads the ext.

A format ext keeps an entry per entity, keyed by the entity's id. A mutation that retains, releases, or edits an entity would leave it stale. The main tells the ext through `VoxExt`, and every mutation carries that bound:

1. a retain fires its hook after the mutation
2. a release fires its hook before the mutation, once every check has passed
3. a setter or move fires its hook after the mutation with the value it replaced
4. `gc` fires `did_gc` with the id remap

Each hook sees the `VoxState` and can write a complete entry for the entity on the spot. A hook returns a `Result`. A `will` hook's error refuses the mutation and leaves the main unchanged. Every hook defaults to `Ok(())`. `()` ignores them all. The hooks are the whole trait. How an ext persists, and how a boxed one downcasts or clones, belongs to the crate that converts between formats.

```rust
#[derive(Clone, Debug, Default)]
struct Released(Vec<String>);

impl VoxExt for Released {
    fn object_will_release(
        &mut self,
        state: &VoxState,
        object_id: U32Id<BVoxObject>,
    ) -> Result<()> {
        let object = state
            .object(object_id)
            .expect("a released object is live");
        self.0.push(object.name().to_owned());
        Ok(())
    }
}

let mut main: VoxMain<Released> = VoxMain::default();
let first_id = main.retain_object(first)?;
main.retain_object(second)?;
main.release_object(first_id)?;
assert_eq!(main.ext().0, ["first"]);
```

`take_ext` takes the ext off a main. The result is a `TakenExt` holding the bare `VoxMain<()>` beside the ext. `put_ext` puts an ext on a bare main. Together they change a state's ext type and move the scene over unchanged.

```rust
let TakenExt { main: bare, ext: released } = main.take_ext();
let main: VoxMain<Released> = bare.put_ext(released);
```

## Features

The `color` feature adds the `color` module: the sRGB transfer at the 8-bit boundary and color reads over palettes. It is on by default.

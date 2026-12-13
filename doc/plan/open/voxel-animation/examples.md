# Worked examples

_Part of the [voxel animation plan](README.md): one small model animated four ways, each shown as its SDF script, its `.sdfj`, and its `.voxj`._

The static files show real output of `vxl sdf-doc build` and `vxl sdf-doc voxelize --voxel-size 0.1 --encoding-preset pretty` with the plan's format changes applied. Every node takes a `kind`, both files hold an `animations` list, empty until a clip arrives, and sdfj's `names` gains a `clips` map. No tool writes animations yet, so every animation key is a proposal. Its indices follow the real builds. The scripts use the calls from [Clips in the script](README.md#clips-in-the-script).

Each snippet folds the keys it leaves alone into `/* ... */`. Every clip writes all three of its track lists in both files.

## The model

`robot.ts` is a steel body with a glowing antenna, an arm that turns at the shoulder, and a pair of eyes:

```ts
// robot.ts
const steel = material({ baseColor: "#8A9099", metallic: 1, roughness: 0.4 });
const glow = material({
  baseColor: "#301010",
  emissiveColor: "#FF4030",
  emissiveStrength: 1,
});
const eye = material({ baseColor: "#F0F0F0" });
const arm = part("arm", { pivot: [0.1, 0.4, 0], joint: true }, [
  add("arm", box([0.1, 0.2, 0], [0.2, 0.4, 0.1]), steel),
]);
const eyes = part("eyes", {}, [
  add("eyes", box([-0.1, 0.3, 0.1], [0.1, 0.4, 0.2]), eye),
]);

export default [
  add("body", box([-0.1, 0, -0.1], [0.1, 0.4, 0.1]), steel),
  add("antenna", box([0, 0.4, 0], [0.1, 0.5, 0.1]), glow),
  arm,
  eyes,
];
```

`vxl sdf-doc build robot.ts` records the steps and parts. The root part takes the file's stem, `robot`. sdfj lists children before parents, so the root node comes last:

```jsonc
// robot.sdfj
{
  "version": 1,
  "main": {
    "runtimeState": {
      "shapes3d": [
        {
          "kind": "box",
          "min": [-0.1, 0, -0.1],
          "max": [0.1, 0.4, 0.1],
          "round": 0,
        },
        {
          "kind": "box",
          "min": [0, 0.4, 0],
          "max": [0.1, 0.5, 0.1],
          "round": 0,
        },
        {
          "kind": "box",
          "min": [0.1, 0.2, 0],
          "max": [0.2, 0.4, 0.1],
          "round": 0,
        },
        {
          "kind": "box",
          "min": [-0.1, 0.3, 0.1],
          "max": [0.1, 0.4, 0.2],
          "round": 0,
        },
      ],
      "shapes2d": [],
      "fonts": [],
      "materials": [
        {
          "kind": "material",
          "properties": {
            "baseColor": { "kind": "text", "value": "#8A9099" },
            "metallic": { "kind": "float", "value": 1 },
            "roughness": { "kind": "float", "value": 0.4 },
          },
        },
        {
          "kind": "material",
          "properties": {
            "baseColor": { "kind": "text", "value": "#301010" },
            "emissiveColor": { "kind": "text", "value": "#FF4030" },
            "emissiveStrength": { "kind": "float", "value": 1 },
          },
        },
        {
          "kind": "material",
          "properties": { "baseColor": { "kind": "text", "value": "#F0F0F0" } },
        },
      ],
      "shades": [],
      "patterns": [],
      "steps": [
        {
          "kind": "add",
          "name": "body",
          "shape": 0,
          "material": { "kind": "material", "material": 0 },
        },
        {
          "kind": "add",
          "name": "antenna",
          "shape": 1,
          "material": { "kind": "material", "material": 1 },
        },
        {
          "kind": "add",
          "name": "arm",
          "shape": 2,
          "material": { "kind": "material", "material": 0 },
        },
        {
          "kind": "add",
          "name": "eyes",
          "shape": 3,
          "material": { "kind": "material", "material": 2 },
        },
      ],
      "objects": [
        { "name": "arm", "steps": [2] },
        { "name": "eyes", "steps": [3] },
        { "name": "robot", "steps": [0, 1] },
      ],
      "nodes": [
        {
          "kind": "node",
          "name": "arm",
          "pivot": [0.1, 0.4, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "joint": true,
          "childObjects": [0],
          "childNodes": [],
        },
        {
          "kind": "node",
          "name": "eyes",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [1],
          "childNodes": [],
        },
        {
          "kind": "node",
          "name": "robot",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [2],
          "childNodes": [0, 1],
        },
      ],
      "rootNodes": [2],
      "animations": [],
      "names": {
        "shapes3d": {},
        "shapes2d": {},
        "materials": {},
        "patterns": {},
        "steps": {},
        "parts": {},
        "clips": {},
      },
    },
  },
}
```

`vxl sdf-doc voxelize robot.sdfj --voxel-size 0.1` writes 21 voxels. voxj lists the root node first. The root node carries the voxel size as its scale, so every node below it counts voxels: the arm's node sits at the pivot, `[0.1, 0.4, 0]` meters or `[1, 4, 0]` voxels:

```jsonc
// robot.voxj
{
  "version": 1,
  "main": {
    "runtimeState": {
      "valuePools": [
        {
          "kind": "vec-4-float",
          "values": [
            [0.25415209433082664, 0.2788942634768104, 0.3185467781250917, 1],
            [0.0295568344378088, 0.005181516702338387, 0.005181516702338387, 1],
            [0.871367119198797, 0.871367119198797, 0.871367119198797, 1],
          ],
        },
        { "kind": "float", "values": [1, 0] },
        { "kind": "float", "values": [0.4, 1] },
        {
          "kind": "vec-3-float",
          "values": [
            [0, 0, 0],
            [1, 0.05126945837404324, 0.0295568344378088],
          ],
        },
        { "kind": "float", "values": [1] },
        { "kind": "float", "values": [1] },
        { "kind": "float", "values": [1.5] },
        { "kind": "float", "values": [0] },
      ],
      "palettes": [
        {
          "properties": [
            { "name": "baseColor", "valuePool": 0 },
            { "name": "metallic", "valuePool": 1 },
            { "name": "roughness", "valuePool": 2 },
            { "name": "emissiveColor", "valuePool": 3 },
            { "name": "emissiveStrength", "valuePool": 4 },
            { "name": "occlusionStrength", "valuePool": 5 },
            { "name": "ior", "valuePool": 6 },
            { "name": "transmission", "valuePool": 7 },
          ],
          "materials": [
            [0, 0, 0, 0, 0, 0, 0, 0], // steel
            [1, 1, 1, 1, 0, 0, 0, 0], // glow
            [2, 1, 1, 0, 0, 0, 0, 0], // eye
          ],
        },
      ],
      "objects": [
        {
          "name": "robot",
          "bounds": [2, 5, 2],
          "origin": [-1, 0, -1],
          "voxelPositions": {
            "encoding": "raw-json",
            "data": [/* 17 cells */],
          },
          "layers": [0],
          "voxelSamples": {
            "encoding": "raw-json",
            "data": [/* 17 samples */],
          },
        },
        {
          "name": "arm",
          "bounds": [1, 2, 1],
          "origin": [0, -2, 0],
          "voxelPositions": {
            "encoding": "raw-json",
            "data": [
              [0, 0, 0],
              [0, 1, 0],
            ],
          },
          "layers": [0],
          "voxelSamples": { "encoding": "raw-json", "data": [[0, 0]] },
        },
        {
          "name": "eyes",
          "bounds": [2, 1, 1],
          "origin": [-1, 3, 1],
          "voxelPositions": {
            "encoding": "raw-json",
            "data": [
              [0, 0, 0],
              [1, 0, 0],
            ],
          },
          "layers": [0],
          "voxelSamples": { "encoding": "raw-json", "data": [[2, 2]] },
        },
      ],
      "nodes": [
        {
          "kind": "node",
          "name": "robot",
          "transform": {
            "position": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "scale": [0.1, 0.1, 0.1],
          },
          "childNodes": [1, 2],
          "childObjects": [0],
        },
        {
          "kind": "node",
          "name": "arm",
          "transform": {
            "position": [1.0, 4.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "scale": [1.0, 1.0, 1.0],
          },
          "childNodes": [],
          "childObjects": [1],
        },
        {
          "kind": "node",
          "name": "eyes",
          "transform": {
            "position": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "scale": [1.0, 1.0, 1.0],
          },
          "childNodes": [],
          "childObjects": [2],
        },
      ],
      "rootNodes": [0],
      "animations": [],
    },
  },
}
```

The node indices differ between the files. The arm's node is sdfj node 0 and voxj node 1, and `voxelize` maps each track from one to the other.

## Rigid Tracks

The `greet` clip raises the arm 60 degrees and back while the robot hops one voxel. The arm turns smoothly. The hop holds each key:

```ts
// robot.ts
const greet = clip("greet", [
  rigidTrack(arm, "rotation", "LINEAR", {
    times: [0, 0.25, 0.5],
    values: [[["z", 0]], [["z", 60]], [["z", 0]]],
  }),
  rigidTrack(root, "offset", "STEP", {
    times: [0, 0.25, 0.5],
    values: [
      [0, 0, 0],
      [0, 0.1, 0],
      [0, 0, 0],
    ],
  }),
]);

export default [
  /* ... the steps and parts above */
  greet,
];
```

sdfj keeps the authored forms. A rotation key holds the `[axis, degrees]` list a part's `rotation` holds, and an offset key counts meters:

```jsonc
// robot.sdfj
{
  "version": 1,
  "main": {
    "runtimeState": {
      /* ... */
      "animations": [
        {
          "name": "greet",
          "rigidTracks": [
            {
              "node": 0, // arm
              "path": "rotation",
              "interpolation": "LINEAR",
              "times": [0, 0.25, 0.5],
              "values": [
                [{ "axis": "z", "degrees": 0 }],
                [{ "axis": "z", "degrees": 60 }],
                [{ "axis": "z", "degrees": 0 }],
              ],
            },
            {
              "node": 2, // robot
              "path": "offset",
              "interpolation": "STEP",
              "times": [0, 0.25, 0.5],
              "values": [
                [0, 0, 0],
                [0, 0.1, 0],
                [0, 0, 0],
              ],
            },
          ],
          "flipbookTracks": [],
          "paletteTracks": [],
        },
      ],
    },
  },
}
```

voxj keys the node's transform fields. A rotation key becomes a quaternion: 60 degrees about z is the quaternion a part posed at 60 degrees gets today. An offset key becomes the node's whole position in its parent's units. The robot's node is a root, so its position counts meters. An offset of `[0, 0.1, 0]` on the arm would land as the position `[1, 5, 0]` in voxels:

```jsonc
// robot.voxj
{
  "version": 1,
  "main": {
    "runtimeState": {
      /* ... */
      "animations": [
        {
          "name": "greet",
          "rigidTracks": [
            {
              "node": 1, // arm
              "path": "rotation",
              "interpolation": "LINEAR",
              "times": [0, 0.25, 0.5],
              "values": [
                [0, 0, 0, 1],
                [0, 0, 0.49999999999999994, 0.8660254037844387],
                [0, 0, 0, 1],
              ],
            },
            {
              "node": 0, // robot
              "path": "position",
              "interpolation": "STEP",
              "times": [0, 0.25, 0.5],
              "values": [
                [0, 0, 0],
                [0, 0.1, 0],
                [0, 0, 0],
              ],
            },
          ],
          "flipbookTracks": [],
          "paletteTracks": [],
        },
      ],
    },
  },
}
```

Between keys the arm's two voxels turn on their own grid, off the world grid.

## Authored Flipbook

The `blink` clip shuts the eyes for a tenth of a second every two seconds. The `eyes` part becomes a flipbook with two frames, the open eyes and steel lids:

```ts
// robot.ts
const eyeBox = box([-0.1, 0.3, 0.1], [0.1, 0.4, 0.2]);
const eyes = flipbook("eyes", {}, [
  [add("eyes", eyeBox, eye)],
  [add("lids", eyeBox, steel)],
]);

const blink = clip("blink", [
  flipbookTrack(eyes, { times: [0, 2, 2.1], frames: [0, 1, 0] }),
]);

export default [
  /* ... the body, antenna, and arm */
  eyes,
  blink,
];
```

Each frame writes an object, and the flipbook node lists both in its `frames`. `restFrame` picks the frame it shows while no clip plays, and a track's frames index the `frames` list:

```jsonc
// robot.sdfj
{
  "version": 1,
  "main": {
    "runtimeState": {
      /* ... */
      "steps": [
        /* ... the body, antenna, and arm */
        {
          "kind": "add",
          "name": "eyes",
          "shape": 3,
          "material": { "kind": "material", "material": 2 },
        },
        {
          "kind": "add",
          "name": "lids",
          "shape": 3,
          "material": { "kind": "material", "material": 0 },
        },
      ],
      "objects": [
        { "name": "arm", "steps": [2] },
        { "name": "eyes", "steps": [3] },
        { "name": "eyes", "steps": [4] },
        { "name": "robot", "steps": [0, 1] },
      ],
      "nodes": [
        /* ... arm */
        {
          "kind": "flipbook",
          "name": "eyes",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "restFrame": 0,
          "frames": [1, 2],
        },
        {
          "kind": "node",
          "name": "robot",
          /* ... */
          "childObjects": [3],
          "childNodes": [0, 1],
        },
      ],
      "animations": [
        {
          "name": "blink",
          "rigidTracks": [],
          "flipbookTracks": [
            { "node": 1, "times": [0, 2, 2.1], "frames": [0, 1, 0] },
          ],
          "paletteTracks": [],
        },
      ],
    },
  },
}
```

Both frames fill the same two cells with different materials. The lids draw steel, material 0:

```jsonc
// robot.voxj
{
  "version": 1,
  "main": {
    "runtimeState": {
      /* ... */
      "objects": [
        /* ... robot and arm */
        {
          "name": "eyes",
          "bounds": [2, 1, 1],
          "origin": [-1, 3, 1],
          "voxelPositions": {
            "encoding": "raw-json",
            "data": [
              [0, 0, 0],
              [1, 0, 0],
            ],
          },
          "layers": [0],
          "voxelSamples": { "encoding": "raw-json", "data": [[2, 2]] },
        },
        {
          "name": "eyes",
          "bounds": [2, 1, 1],
          "origin": [-1, 3, 1],
          "voxelPositions": {
            "encoding": "raw-json",
            "data": [
              [0, 0, 0],
              [1, 0, 0],
            ],
          },
          "layers": [0],
          "voxelSamples": { "encoding": "raw-json", "data": [[0, 0]] },
        },
      ],
      "nodes": [
        /* ... robot and arm */
        {
          "kind": "flipbook",
          "name": "eyes",
          "transform": {
            "position": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "scale": [1.0, 1.0, 1.0],
          },
          "restFrame": 0,
          "frames": [2, 3],
        },
      ],
      "animations": [
        {
          "name": "blink",
          "rigidTracks": [],
          "flipbookTracks": [
            { "node": 2, "times": [0, 2, 2.1], "frames": [0, 1, 0] },
          ],
          "paletteTracks": [],
        },
      ],
    },
  },
}
```

## Posed Flipbook

The `wave` clip swings the arm through 0, 60, and 90 degrees as posed frames. Each frame turns the arm's box about the shoulder and samples it on the world grid. Shape transforms pose a frame today:

```ts
// robot.ts
const armBox = box([0.1, 0.2, 0], [0.2, 0.4, 0.1]);
const arm = flipbook(
  "arm",
  {},
  [0, 60, 90].map((deg) => [
    add("arm", armBox.rotate("z", deg, [0.1, 0.4, 0]), steel),
  ]),
);

const wave = clip("wave", [
  flipbookTrack(arm, { times: [0, 0.1, 0.2, 0.3], frames: [0, 1, 2, 1] }),
]);

export default [
  /* ... the body and antenna */
  arm,
  /* ... the eyes */
  wave,
];
```

sdfj records each turned box as a `rotate` shape over the base box:

```jsonc
// robot.sdfj
{
  "version": 1,
  "main": {
    "runtimeState": {
      /* ... */
      "shapes3d": [
        /* ... the body and antenna */
        {
          "kind": "box",
          "min": [0.1, 0.2, 0],
          "max": [0.2, 0.4, 0.1],
          "round": 0,
        },
        {
          "kind": "rotate",
          "shape": 2,
          "axis": "z",
          "degrees": 0,
          "pivot": [0.1, 0.4, 0],
        },
        {
          "kind": "rotate",
          "shape": 2,
          "axis": "z",
          "degrees": 60,
          "pivot": [0.1, 0.4, 0],
        },
        {
          "kind": "rotate",
          "shape": 2,
          "axis": "z",
          "degrees": 90,
          "pivot": [0.1, 0.4, 0],
        },
        /* ... the eyes */
      ],
      "steps": [
        /* ... the body and antenna */
        {
          "kind": "add",
          "name": "arm",
          "shape": 3,
          "material": { "kind": "material", "material": 0 },
        },
        {
          "kind": "add",
          "name": "arm",
          "shape": 4,
          "material": { "kind": "material", "material": 0 },
        },
        {
          "kind": "add",
          "name": "arm",
          "shape": 5,
          "material": { "kind": "material", "material": 0 },
        },
        /* ... the eyes */
      ],
      "objects": [
        { "name": "arm", "steps": [2] },
        { "name": "arm", "steps": [3] },
        { "name": "arm", "steps": [4] },
        { "name": "eyes", "steps": [5] },
        { "name": "robot", "steps": [0, 1] },
      ],
      "nodes": [
        {
          "kind": "flipbook",
          "name": "arm",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "restFrame": 0,
          "frames": [0, 1, 2],
        },
        {
          "kind": "node",
          "name": "eyes",
          /* ... */
          "childObjects": [3],
          "childNodes": [],
        },
        {
          "kind": "node",
          "name": "robot",
          /* ... */
          "childObjects": [4],
          "childNodes": [0, 1],
        },
      ],
      "animations": [
        {
          "name": "wave",
          "rigidTracks": [],
          "flipbookTracks": [
            { "node": 0, "times": [0, 0.1, 0.2, 0.3], "frames": [0, 1, 2, 1] },
          ],
          "paletteTracks": [],
        },
      ],
    },
  },
}
```

Every frame lands on the world grid. The 60-degree frame keeps the arm's two cells, but they meet only at an edge. `--report` counts its `add` as 2 pieces, the per-frame check the plan calls for. The `greet` clip's rigid track turns the same two voxels to 60 degrees whole, on their own grid:

```jsonc
// robot.voxj
{
  "version": 1,
  "main": {
    "runtimeState": {
      /* ... */
      "objects": [
        /* ... robot */
        {
          "name": "arm",
          "bounds": [1, 2, 1],
          "origin": [1, 2, 0],
          "voxelPositions": {
            "encoding": "raw-json",
            "data": [
              [0, 0, 0],
              [0, 1, 0],
            ],
          },
          "layers": [0],
          "voxelSamples": { "encoding": "raw-json", "data": [[0, 0]] },
        },
        {
          "name": "arm",
          "bounds": [2, 2, 1],
          "origin": [1, 3, 0],
          "voxelPositions": {
            "encoding": "raw-json",
            "data": [
              [0, 1, 0],
              [1, 0, 0],
            ],
          },
          "layers": [0],
          "voxelSamples": { "encoding": "raw-json", "data": [[0, 0]] },
        },
        {
          "name": "arm",
          "bounds": [2, 1, 1],
          "origin": [1, 4, 0],
          "voxelPositions": {
            "encoding": "raw-json",
            "data": [
              [0, 0, 0],
              [1, 0, 0],
            ],
          },
          "layers": [0],
          "voxelSamples": { "encoding": "raw-json", "data": [[0, 0]] },
        },
        /* ... eyes */
      ],
      "nodes": [
        /* ... robot */
        {
          "kind": "flipbook",
          "name": "arm",
          "transform": {
            "position": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "scale": [1.0, 1.0, 1.0],
          },
          "restFrame": 0,
          "frames": [1, 2, 3],
        },
        /* ... eyes */
      ],
      "animations": [
        {
          "name": "wave",
          "rigidTracks": [],
          "flipbookTracks": [
            { "node": 1, "times": [0, 0.1, 0.2, 0.3], "frames": [0, 1, 2, 1] },
          ],
          "paletteTracks": [],
        },
      ],
    },
  },
}
```

## Palette Track

The `pulse` clip swells the antenna's glow from strength 1 to 4 and back over a second. The track takes the material value itself. `glow` sets `intern: false`, so an identical material elsewhere in the model stays apart and doesn't pulse with it:

```ts
// robot.ts
const glow = material(
  { baseColor: "#301010", emissiveColor: "#FF4030", emissiveStrength: 1 },
  { intern: false },
);

const pulse = clip("pulse", [
  paletteTrack(glow, "emissiveStrength", "LINEAR", {
    times: [0, 0.5, 1],
    values: [1, 4, 1],
  }),
]);

export default [
  /* ... the steps and parts */
  pulse,
];
```

sdfj points at the sdfj material, which keeps its properties by name:

```jsonc
// robot.sdfj
{
  "version": 1,
  "main": {
    "runtimeState": {
      /* ... */
      "animations": [
        {
          "name": "pulse",
          "rigidTracks": [],
          "flipbookTracks": [],
          "paletteTracks": [
            {
              "material": 1, // glow
              "property": "emissiveStrength",
              "interpolation": "LINEAR",
              "times": [0, 0.5, 1],
              "values": [1, 4, 1],
            },
          ],
        },
      ],
    },
  },
}
```

voxj points at the material by indices: palette 0, material 1, and property 4, which is `emissiveStrength`. Every material reads `emissiveStrength` through value 0 of pool 4, the one value `[1]`. The track drives the glow material's property and leaves the shared pool value alone, so steel and the eyes never pulse:

```jsonc
// robot.voxj
{
  "version": 1,
  "main": {
    "runtimeState": {
      /* ... */
      "animations": [
        {
          "name": "pulse",
          "rigidTracks": [],
          "flipbookTracks": [],
          "paletteTracks": [
            {
              "palette": 0,
              "material": 1, // glow
              "property": 4, // emissiveStrength
              "interpolation": "LINEAR",
              "times": [0, 0.5, 1],
              "values": [1, 4, 1],
            },
          ],
        },
      ],
    },
  },
}
```

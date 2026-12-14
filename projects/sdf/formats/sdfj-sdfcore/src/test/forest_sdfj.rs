/// One tree in three places and one rabbit under two of the trees.
pub const FOREST_SDFJ: &str = r##"{
  "version": 1,
  "main": {
    "runtimeState": {
      "shapes3d": [
        { "kind": "cylinder", "a": [0, 0, 0], "b": [0, 0.5, 0], "radius": 0.05, "round": 0 },
        { "kind": "sphere", "center": [0, 0.65, 0], "radius": 0.25 },
        { "kind": "ellipsoid", "center": [0, 0.05, 0], "radii": [0.05, 0.05, 0.075] }
      ],
      "shapes2d": [],
      "fonts": [],
      "materials": [
        {
          "kind": "material",
          "properties": {
            "baseColor": { "kind": "vec-4-float", "value": [0.1, 0.04, 0.016, 1] },
            "roughness": { "kind": "float", "value": 0.9 }
          }
        },
        {
          "kind": "material",
          "properties": {
            "baseColor": { "kind": "vec-4-float", "value": [0.05, 0.2, 0.03, 1] },
            "roughness": { "kind": "float", "value": 0.7 }
          }
        },
        {
          "kind": "material",
          "properties": {
            "baseColor": { "kind": "vec-4-float", "value": [0.58, 0.48, 0.35, 1] }
          }
        }
      ],
      "shades": [],
      "patterns": [],
      "steps": [
        { "kind": "add", "name": "trunk", "shape": 0, "material": { "kind": "material", "material": 0 } },
        { "kind": "add", "name": "crown", "shape": 1, "material": { "kind": "material", "material": 1 } },
        { "kind": "add", "name": "body", "shape": 2, "material": { "kind": "material", "material": 2 } }
      ],
      "objects": [
        { "name": "tree", "steps": [0, 1] },
        { "name": "rabbit", "steps": [2] }
      ],
      "nodes": [
        { "kind": "node", "name": "tree", "pivot": [0, 0, 0], "offset": [0, 0, 0], "rotation": [], "joint": false, "childObjects": [0], "childNodes": [] },
        { "kind": "node", "name": "rabbit", "pivot": [0, 0, 0], "offset": [0, 0, 0], "rotation": [], "joint": false, "childObjects": [1], "childNodes": [] },
        { "kind": "node", "name": "rabbit.1", "pivot": [0, 0, 0], "offset": [0.15, 0, 0.15], "rotation": [], "joint": false, "childObjects": [], "childNodes": [1] },
        { "kind": "node", "name": "tree.1", "pivot": [0, 0, 0], "offset": [-0.75, 0, 0], "rotation": [], "joint": false, "childObjects": [], "childNodes": [0, 2] },
        { "kind": "node", "name": "tree.2", "pivot": [0, 0, 0], "offset": [0, 0, -0.5], "rotation": [], "joint": false, "childObjects": [], "childNodes": [0] },
        { "kind": "node", "name": "rabbit.2", "pivot": [0, 0, 0], "offset": [-0.15, 0, 0.15], "rotation": [], "joint": false, "childObjects": [], "childNodes": [1] },
        { "kind": "node", "name": "tree.3", "pivot": [0, 0, 0], "offset": [0.75, 0, 0], "rotation": [], "joint": false, "childObjects": [], "childNodes": [0, 5] },
        { "kind": "node", "name": "forest", "pivot": [0, 0, 0], "offset": [0, 0, 0], "rotation": [], "joint": false, "childObjects": [], "childNodes": [3, 4, 6] }
      ],
      "rootNodes": [7],
      "animations": [],
      "names": { "shapes3d": {}, "shapes2d": {}, "materials": {}, "patterns": {}, "steps": {}, "parts": {}, "clips": {} }
    }
  }
}
"##;

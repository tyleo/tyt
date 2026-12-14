/// The legs and seat of a chair.
pub const CHAIR_SDFJ: &str = r##"{
  "version": 1,
  "main": {
    "runtimeState": {
      "shapes3d": [
        { "kind": "lathe", "points": [[0.0375, 0], [0.03, 0.15], [0.045, 0.225], [0.03, 0.425]], "axis": "y", "center": [0, 0, 0] },
        { "kind": "translate", "shape": 0, "offset": [0.2, 0, 0.2] },
        { "kind": "mirror", "shape": 1, "axes": "xz", "center": [0, 0, 0] },
        { "kind": "box", "min": [-0.25, 0.425, -0.25], "max": [0.25, 0.475, 0.25], "round": 0 }
      ],
      "shapes2d": [],
      "fonts": [],
      "materials": [
        {
          "kind": "material",
          "properties": {
            "baseColor": { "kind": "vec-4-float", "value": [0.25, 0.1, 0.025, 1] },
            "roughness": { "kind": "float", "value": 0.8 }
          }
        },
        { "kind": "shade", "shades": 0, "index": 0 },
        { "kind": "shade", "shades": 0, "index": 1 },
        { "kind": "shade", "shades": 0, "index": 2 }
      ],
      "shades": [{ "base": 0, "color": "baseColor", "count": 3, "spread": 0.05 }],
      "patterns": [
        { "kind": "grain", "materials": [1, 2, 3], "axis": "y", "period": 0.05, "warp": 0.0375, "seed": 1 },
        { "kind": "grain", "materials": [1, 2, 3], "axis": "x", "period": 0.05, "warp": 0.0375, "seed": 2 }
      ],
      "steps": [
        { "kind": "add", "name": "legs", "shape": 2, "material": { "kind": "pattern", "pattern": 0 } },
        { "kind": "add", "name": "seat", "shape": 3, "material": { "kind": "pattern", "pattern": 1 } }
      ],
      "objects": [{ "name": "chair", "steps": [0, 1] }],
      "nodes": [
        {
          "kind": "node",
          "name": "chair",
          "pivot": [0, 0, 0],
          "offset": [0, 0, 0],
          "rotation": [],
          "joint": false,
          "childObjects": [0],
          "childNodes": []
        }
      ],
      "rootNodes": [0],
      "animations": [],
      "names": { "shapes3d": {}, "shapes2d": {}, "materials": {}, "patterns": {}, "steps": {}, "parts": {}, "clips": {} }
    }
  }
}
"##;

/// One entry of every kind and of every form a key takes, each referencing
/// earlier entries, and a name in every names table.
pub const EVERY_KIND_SDFJ: &str = r##"{
  "version": 1,
  "main": {
    "runtimeState": {
      "shapes3d": [
        { "kind": "box", "min": [0, 0, 0], "max": [1, 1, 1], "round": 0.1 },
        { "kind": "boxFrame", "min": [0, 0, 0], "max": [1, 1, 1], "thickness": 0.1 },
        { "kind": "sphere", "center": [0, 0, 0], "radius": 1 },
        { "kind": "ellipsoid", "center": [0, 0, 0], "radii": [1, 2, 3] },
        { "kind": "cylinder", "a": [0, 0, 0], "b": [0, 1, 0], "radius": 0.5, "round": 0.1 },
        { "kind": "cone", "a": [0, 0, 0], "b": [0, 1, 0], "radiusA": 0.5, "radiusB": 0 },
        { "kind": "roundCone", "a": [0, 0, 0], "b": [0, 1, 0], "radiusA": 0.5, "radiusB": 0.25 },
        { "kind": "capsule", "a": [0, 0, 0], "b": [0, 1, 0], "radius": 0.5 },
        { "kind": "torus", "center": [0, 0, 0], "ringRadius": 1, "tubeRadius": 0.25, "axis": "x", "ring": { "kind": "arc", "from": 0, "to": 180 } },
        { "kind": "octahedron", "center": [0, 0, 0], "radius": 1 },
        { "kind": "pyramid", "baseCenter": [0, 0, 0], "width": 1, "height": 2 },
        { "kind": "halfSpace", "side": "-z", "at": 0.5 },
        { "kind": "extrude", "profile": 0, "axis": "y", "from": 0, "to": 1 },
        { "kind": "revolve", "profile": 0, "axis": "z", "center": [0, 1, 0] },
        { "kind": "lathe", "points": [[0.5, 0], [0.25, 1]], "axis": "x", "center": [0, 1, 0] },
        { "kind": "union", "shapes": [0, 1] },
        { "kind": "intersect", "shapes": [0, 2] },
        { "kind": "subtract", "base": 0, "cutters": [1, 2] },
        { "kind": "smoothUnion", "radius": 0.1, "shapes": [0, 1] },
        { "kind": "smoothIntersect", "radius": 0.1, "shapes": [0, 2] },
        { "kind": "smoothSubtract", "radius": 0.1, "base": 0, "cutters": [1] },
        { "kind": "translate", "shape": 0, "offset": [1, 0, 0] },
        { "kind": "rotate", "shape": 0, "axis": "y", "degrees": 30, "pivot": [0, 1, 0] },
        { "kind": "orient", "shape": 0, "from": [0, 1, 0], "to": [1, 0, 0], "pivot": [0, 0, 1] },
        { "kind": "scale", "shape": 0, "factor": [1, 2, 3], "pivot": [1, 0, 0] },
        { "kind": "mirror", "shape": 0, "axes": "xyz", "center": [0, 0, 1] },
        { "kind": "repeat", "shape": 0, "step": [1, 0, 0], "count": [4, 1, 1] },
        { "kind": "repeatPolar", "shape": 0, "axis": "y", "count": 12, "center": [0, 0, 0] },
        { "kind": "offset", "shape": 0, "distance": -0.1 },
        { "kind": "shell", "shape": 0, "thickness": 0.1 },
        { "kind": "elongate", "shape": 0, "lengths": [1, 0, 0], "center": [0.5, 0.5, 0.5] },
        { "kind": "twist", "shape": 0, "axis": "y", "degreesPerMeter": 90, "center": [0, 0, 0] },
        { "kind": "bend", "shape": 0, "along": "x", "toward": "+y", "radius": 2, "pivot": [0, 0, 0] },
        { "kind": "displace", "shape": 0, "amplitude": 0.1, "scale": 0.5, "octaves": 3, "seed": 7 },
        { "kind": "sweep", "profile": 0, "points": [[0, 0, 0], [1, 1, 0]], "scales": [1, 0.5], "up": [0, 0, 1] },
        { "kind": "torus", "center": [0, 0, 0], "ringRadius": 1, "tubeRadius": 0.25, "axis": "y", "ring": { "kind": "full" } }
      ],
      "shapes2d": [
        { "kind": "circle", "center": [0, 0], "radius": 1 },
        { "kind": "rect", "min": [0, 0], "max": [1, 2], "corners": { "kind": "chamfer", "leg": 0.1 } },
        { "kind": "ellipse", "center": [0, 0], "radii": [1, 2] },
        { "kind": "ngon", "center": [0, 0], "sides": 6, "radius": 1 },
        { "kind": "star", "center": [0, 0], "points": 5, "outerRadius": 1, "innerRadius": 0.5 },
        { "kind": "polygon", "points": [[0, 0], [1, 0], [0, 1]] },
        { "kind": "polyline", "points": [[0, 0], [1, 0]], "width": 0.1 },
        { "kind": "arc", "center": [0, 0], "radius": 1, "fromDegrees": 0, "toDegrees": 90, "width": 0.1, "caps": "round" },
        { "kind": "sector", "center": [0, 0], "radius": 1, "fromDegrees": 0, "toDegrees": 90 },
        { "kind": "vesica", "a": [0, 0], "b": [0, 1], "width": 0.25 },
        { "kind": "arch", "min": [0, 0], "max": [1, 2] },
        { "kind": "union", "shapes": [0, 1] },
        { "kind": "intersect", "shapes": [0, 2] },
        { "kind": "subtract", "base": 0, "cutters": [1] },
        { "kind": "smoothUnion", "radius": 0.1, "shapes": [0, 1] },
        { "kind": "smoothIntersect", "radius": 0.1, "shapes": [0, 2] },
        { "kind": "smoothSubtract", "radius": 0.1, "base": 0, "cutters": [1, 2] },
        { "kind": "translate", "shape": 0, "offset": [1, 0] },
        { "kind": "rotate", "shape": 0, "degrees": 45, "pivot": [1, 0] },
        { "kind": "scale", "shape": 0, "factor": [2, 1], "pivot": [0, 1] },
        { "kind": "mirror", "shape": 0, "axes": "uv", "center": [1, 1] },
        { "kind": "repeat", "shape": 0, "step": [1, 1], "count": [2, 3] },
        { "kind": "repeatPolar", "shape": 0, "count": 6, "center": [0, 1] },
        { "kind": "offset", "shape": 0, "distance": 0.1 },
        { "kind": "shell", "shape": 0, "thickness": 0.1 },
        { "kind": "spline", "points": [[0, 0], [1, 0], [0, 1]], "curve": { "kind": "closed" } },
        { "kind": "spline", "points": [[0, 0], [1, 0]], "curve": { "kind": "open", "width": 0.1 } },
        { "kind": "text", "font": 0, "string": "OPEN", "size": 0.1, "align": "start" },
        { "kind": "text", "font": 1, "string": "Aisle 4", "size": 0.03, "align": "center" },
        { "kind": "rect", "min": [0, 0], "max": [1, 2], "corners": { "kind": "round", "radius": 0.1 } }
      ],
      "fonts": [
        {
          "kind": "embedded",
          "name": "label",
          "data": {
            "unitsPerEm": 1000,
            "capHeight": 700,
            "glyphs": {
              "E": { "advance": 550, "contours": [] },
              "N": { "advance": 650, "contours": [] },
              "O": {
                "advance": 700,
                "contours": [
                  {
                    "start": [50, 0],
                    "segments": [
                      { "kind": "line", "to": [50, 700] },
                      { "kind": "quadratic", "control": [350, 750], "to": [650, 700] },
                      { "kind": "cubic", "control1": [700, 500], "control2": [700, 200], "to": [650, 0] }
                    ]
                  },
                  { "start": [150, 100], "segments": [{ "kind": "line", "to": [550, 100] }, { "kind": "line", "to": [350, 600] }] }
                ]
              },
              "P": { "advance": 600, "contours": [] }
            },
            "kerning": { "OP": -20, "PE": -15, "PO": 10 }
          }
        },
        { "kind": "file", "name": "small", "path": "../fonts/plex.otf" },
        { "kind": "installed", "name": "sign", "font": "Futura" }
      ],
      "materials": [
        {
          "kind": "material",
          "properties": {
            "baseColor": { "kind": "vec-4-float", "value": [0.04, 0.05, 0.06, 0.5] },
            "cell": { "kind": "vec-3-int", "value": [1, 2, 3] },
            "emissiveColor": { "kind": "vec-3-float", "value": [0.05, 0.5, 1] },
            "label": { "kind": "string", "value": "crate" },
            "locked": { "kind": "bool", "value": true },
            "lootTier": { "kind": "int", "value": 3 },
            "offset": { "kind": "vec-2-float", "value": [0.5, 0.25] },
            "quad": { "kind": "vec-4-int", "value": [1, 2, 3, 4] },
            "slots": { "kind": "vec-2-int", "value": [1, 2] },
            "tags": { "kind": "json", "value": { "a": [1.5, null, true, "s"] } },
            "roughness": { "kind": "float", "value": 0.25 }
          }
        },
        {
          "kind": "material",
          "properties": { "baseColor": { "kind": "vec-4-float", "value": [0.7, 0.87, 1, 1] } }
        },
        { "kind": "shade", "shades": 0, "index": 0 },
        { "kind": "shade", "shades": 0, "index": 1 }
      ],
      "shades": [{ "base": 1, "color": "baseColor", "count": 2, "spread": 0.1 }],
      "patterns": [
        { "kind": "bands", "materials": [0, 1], "axis": "x", "period": 0.1, "warp": 0.05, "seed": 3 },
        { "kind": "grain", "materials": [2, 3], "axis": "y", "period": 0.1, "warp": 0.05, "seed": 4 },
        { "kind": "gradient", "materials": [0, 1], "axis": "z", "from": 0, "to": 1, "warp": 0.05, "seed": 5 },
        { "kind": "noise", "materials": [0, 1], "scale": 0.5, "octaves": 3, "seed": 6 },
        { "kind": "cells", "materials": [0, 2], "size": 0.15, "seed": 7, "border": { "kind": "seam", "material": 1, "width": 0.02 } },
        { "kind": "speckle", "base": 0, "accents": [1, 2], "size": 0.1, "density": 0.2, "seed": 8 },
        { "kind": "checker", "materials": [0, 1], "size": 0.1 },
        { "kind": "bricks", "materials": [0, 2], "length": 0.2, "height": 0.05, "axis": "z", "seed": 9, "border": { "kind": "seam", "material": 1, "width": 0.01 } },
        { "kind": "cells", "materials": [0, 2], "size": 0.15, "seed": 7, "border": { "kind": "none" } }
      ],
      "steps": [
        { "kind": "add", "name": "add", "shape": 0, "material": { "kind": "material", "material": 0 } },
        { "kind": "carve", "name": "carve", "shape": 1 },
        { "kind": "paint", "name": "paint", "shape": 2, "material": { "kind": "pattern", "pattern": 0 }, "onto": { "kind": "steps", "steps": [0] } },
        {
          "kind": "coat",
          "name": "coat",
          "material": { "kind": "pattern", "pattern": 1 },
          "sides": ["+y", "-x"],
          "depth": 2,
          "slope": 40,
          "within": { "kind": "shape", "shape": 3 },
          "onto": { "kind": "steps", "steps": [0] }
        },
        { "kind": "set", "name": "set", "points": [[0, 0, 0], [0.5, 0, 0]], "size": 0.1, "material": { "kind": "material", "material": 1 } },
        {
          "kind": "coat",
          "name": "dust",
          "material": { "kind": "material", "material": 1 },
          "sides": ["-x", "-y", "-z", "+x", "+y", "+z"],
          "depth": 0.05,
          "slope": 90,
          "within": { "kind": "anywhere" },
          "onto": { "kind": "all" }
        }
      ],
      "objects": [
        { "name": "part", "steps": [0, 1, 2, 3, 4, 5] },
        { "name": "flame", "steps": [0] },
        { "name": "flame", "steps": [4] }
      ],
      "nodes": [
        {
          "kind": "node",
          "name": "part",
          "pivot": [0, 0.5, 0],
          "offset": [1, 0, 0],
          "rotation": [{ "axis": "y", "degrees": 120 }, { "axis": "x", "degrees": -35 }],
          "joint": true,
          "childObjects": [0],
          "childNodes": []
        },
        {
          "kind": "flipbook",
          "name": "flame",
          "pivot": [0, 1, 0],
          "offset": [0, 0, 0],
          "rotation": [{ "axis": "z", "degrees": 10 }],
          "restFrame": 1,
          "frames": [1, 2]
        },
        { "kind": "node", "name": "model", "pivot": [0, 0, 0], "offset": [0, 0, 0], "rotation": [], "joint": false, "childObjects": [], "childNodes": [0, 1] }
      ],
      "rootNodes": [2],
      "animations": [
        {
          "name": "flicker",
          "rigidTracks": [
            { "node": 2, "path": "offset", "interpolation": "STEP", "times": [0, 0.5], "values": [[0, 0, 0], [0, 0.1, 0]] },
            {
              "node": 0,
              "path": "rotation",
              "interpolation": "CUBICSPLINE",
              "times": [0, 1],
              "values": [[0, 0, 0], [], [0, 90, 0], [0, 90, 0], [{ "axis": "y", "degrees": 90 }], [0, 0, 0]]
            }
          ],
          "flipbookTracks": [{ "node": 1, "times": [0, 0.1], "frames": [1, 0] }],
          "paletteTracks": [
            { "material": 0, "property": "baseColor", "interpolation": "CUBICSPLINE", "times": [0], "values": [[0, 0.5, 0.25, 0], "#3A3F44", [0, 0.5, 0.25, 0]] },
            { "material": 0, "property": "locked", "interpolation": "STEP", "times": [0], "values": [false] },
            { "material": 0, "property": "lootTier", "interpolation": "STEP", "times": [0, 1], "values": [3, 4] },
            { "material": 0, "property": "tags", "interpolation": "STEP", "times": [0], "values": [{ "a": [1.5, null, true, "s"] }] },
            { "material": 1, "property": "roughness", "interpolation": "LINEAR", "times": [0, 1], "values": [0.5, 1.0] }
          ]
        }
      ],
      "names": {
        "shapes3d": { "block": 0 },
        "shapes2d": { "disk": 0 },
        "materials": { "rune": 0, "glass": 1, "stone": 0 },
        "patterns": { "stripes": 0 },
        "steps": { "set": 4 },
        "parts": { "flame": 1, "part": 0 },
        "clips": { "flicker": 0 }
      }
    }
  }
}
"##;

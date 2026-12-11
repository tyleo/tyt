use crate::{
    Dependencies, Result, RotUnit, Script, axis_slots, embed_blender_script, select_object_names,
    slot_arg,
};
use clap::{ArgGroup, Parser, ValueEnum};
use std::{ffi::OsString, path::PathBuf};

/// The Blender script that writes transform components on named objects.
const FBX_TRANSFORM_PY: Script = embed_blender_script!("fbx_transform.py");

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Space {
    Local,

    World,
}

/// Overwrites individual position, rotation, and scale components on every
/// object whose hierarchy path matches a selection pattern. Unset components
/// are left untouched.
#[derive(Clone, Debug, Parser)]
#[command(group(
    ArgGroup::new("set_args").multiple(true).conflicts_with("mod_args"),
))]
#[command(group(
    ArgGroup::new("mod_args").multiple(true),
))]
pub struct Transform {
    /// The input FBX file.
    #[arg(value_name = "input-fbx")]
    input_fbx: PathBuf,

    /// Gitignore-style pattern selecting object hierarchy paths, with more
    /// passed via `--select`. A bare name matches at any depth, a slashed
    /// pattern anchors to a scene root, and `**/name/**` selects a whole
    /// subtree.
    #[arg(value_name = "pattern")]
    pattern: String,

    /// Additional patterns unioned with the positional `pattern`. Repeatable.
    #[arg(value_name = "select", long)]
    select: Vec<String>,

    /// The output FBX file to write. When omitted, the input file is
    /// overwritten.
    #[arg(value_name = "output-fbx")]
    output_fbx: Option<PathBuf>,

    /// The transform space used for the `--set-*` and `--mod-*` values. When
    /// omitted, Blender's default (`local`) is used.
    #[arg(value_name = "space", long = "space")]
    space: Option<Space>,

    /// The unit used for the `--set-rot-*` and `--mod-rot-*` values.
    #[arg(value_name = "rot-unit", long = "rot-unit", default_value = "rad")]
    rot_unit: RotUnit,

    /// Sets the x position of the matched objects.
    #[arg(
        value_name = "x",
        long = "set-pos-x",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_pos_x: Option<f64>,

    /// Sets the y position of the matched objects.
    #[arg(
        value_name = "y",
        long = "set-pos-y",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_pos_y: Option<f64>,

    /// Sets the z position of the matched objects.
    #[arg(
        value_name = "z",
        long = "set-pos-z",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_pos_z: Option<f64>,

    /// Sets the Euler rotation of the matched objects around the x-axis.
    #[arg(
        value_name = "x",
        long = "set-rot-x",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_rot_x: Option<f64>,

    /// Sets the Euler rotation of the matched objects around the y-axis.
    #[arg(
        value_name = "y",
        long = "set-rot-y",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_rot_y: Option<f64>,

    /// Sets the Euler rotation of the matched objects around the z-axis.
    #[arg(
        value_name = "z",
        long = "set-rot-z",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_rot_z: Option<f64>,

    /// Sets the scale of the matched objects along the x-axis.
    #[arg(
        value_name = "x",
        long = "set-scl-x",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_scl_x: Option<f64>,

    /// Sets the scale of the matched objects along the y-axis.
    #[arg(
        value_name = "y",
        long = "set-scl-y",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_scl_y: Option<f64>,

    /// Sets the scale of the matched objects along the z-axis.
    #[arg(
        value_name = "z",
        long = "set-scl-z",
        allow_negative_numbers = true,
        group = "set_args"
    )]
    set_scl_z: Option<f64>,

    /// Sets all three components of the matched objects' position.
    #[arg(
        value_names = ["x", "y", "z"],
        long = "set-pos",
        allow_negative_numbers = true,
        num_args = 3,
        group = "set_args",
        conflicts_with_all = ["set_pos_x", "set_pos_y", "set_pos_z", "set_xfm"],
    )]
    set_pos: Option<Vec<f64>>,

    /// Sets all three components of the matched objects' Euler rotation.
    #[arg(
        value_names = ["x", "y", "z"],
        long = "set-rot",
        allow_negative_numbers = true,
        num_args = 3,
        group = "set_args",
        conflicts_with_all = ["set_rot_x", "set_rot_y", "set_rot_z", "set_xfm"],
    )]
    set_rot: Option<Vec<f64>>,

    /// Sets all three components of the matched objects' scale.
    #[arg(
        value_names = ["x", "y", "z"],
        long = "set-scl",
        allow_negative_numbers = true,
        num_args = 3,
        group = "set_args",
        conflicts_with_all = ["set_scl_x", "set_scl_y", "set_scl_z", "set_xfm"],
    )]
    set_scl: Option<Vec<f64>>,

    /// Sets the full transform of the matched objects. Takes nine values in
    /// pos-x/y/z, rot-x/y/z, scl-x/y/z order.
    #[arg(
        value_names = ["px", "py", "pz", "rx", "ry", "rz", "sx", "sy", "sz"],
        long = "set-xfm",
        allow_negative_numbers = true,
        num_args = 9,
        group = "set_args",
        conflicts_with_all = [
            "set_pos", "set_pos_x", "set_pos_y", "set_pos_z",
            "set_rot", "set_rot_x", "set_rot_y", "set_rot_z",
            "set_scl", "set_scl_x", "set_scl_y", "set_scl_z",
        ],
    )]
    set_xfm: Option<Vec<f64>>,

    /// Adds to the x position of the matched objects.
    #[arg(
        value_name = "x",
        long = "mod-pos-x",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_pos_x: Option<f64>,

    /// Adds to the y position of the matched objects.
    #[arg(
        value_name = "y",
        long = "mod-pos-y",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_pos_y: Option<f64>,

    /// Adds to the z position of the matched objects.
    #[arg(
        value_name = "z",
        long = "mod-pos-z",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_pos_z: Option<f64>,

    /// Adds to the Euler rotation of the matched objects around the x-axis.
    #[arg(
        value_name = "x",
        long = "mod-rot-x",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_rot_x: Option<f64>,

    /// Adds to the Euler rotation of the matched objects around the y-axis.
    #[arg(
        value_name = "y",
        long = "mod-rot-y",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_rot_y: Option<f64>,

    /// Adds to the Euler rotation of the matched objects around the z-axis.
    #[arg(
        value_name = "z",
        long = "mod-rot-z",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_rot_z: Option<f64>,

    /// Adds to the scale of the matched objects along the x-axis.
    #[arg(
        value_name = "x",
        long = "mod-scl-x",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_scl_x: Option<f64>,

    /// Adds to the scale of the matched objects along the y-axis.
    #[arg(
        value_name = "y",
        long = "mod-scl-y",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_scl_y: Option<f64>,

    /// Adds to the scale of the matched objects along the z-axis.
    #[arg(
        value_name = "z",
        long = "mod-scl-z",
        allow_negative_numbers = true,
        group = "mod_args"
    )]
    mod_scl_z: Option<f64>,

    /// Adds to all three components of the matched objects' position.
    #[arg(
        value_names = ["x", "y", "z"],
        long = "mod-pos",
        allow_negative_numbers = true,
        num_args = 3,
        group = "mod_args",
        conflicts_with_all = ["mod_pos_x", "mod_pos_y", "mod_pos_z", "mod_xfm"],
    )]
    mod_pos: Option<Vec<f64>>,

    /// Adds to all three components of the matched objects' Euler rotation.
    #[arg(
        value_names = ["x", "y", "z"],
        long = "mod-rot",
        allow_negative_numbers = true,
        num_args = 3,
        group = "mod_args",
        conflicts_with_all = ["mod_rot_x", "mod_rot_y", "mod_rot_z", "mod_xfm"],
    )]
    mod_rot: Option<Vec<f64>>,

    /// Adds to all three components of the matched objects' scale.
    #[arg(
        value_names = ["x", "y", "z"],
        long = "mod-scl",
        allow_negative_numbers = true,
        num_args = 3,
        group = "mod_args",
        conflicts_with_all = ["mod_scl_x", "mod_scl_y", "mod_scl_z", "mod_xfm"],
    )]
    mod_scl: Option<Vec<f64>>,

    /// Adds to the full transform of the matched objects. Takes nine values in
    /// pos-x/y/z, rot-x/y/z, scl-x/y/z order.
    #[arg(
        value_names = ["px", "py", "pz", "rx", "ry", "rz", "sx", "sy", "sz"],
        long = "mod-xfm",
        allow_negative_numbers = true,
        num_args = 9,
        group = "mod_args",
        conflicts_with_all = [
            "mod_pos", "mod_pos_x", "mod_pos_y", "mod_pos_z",
            "mod_rot", "mod_rot_x", "mod_rot_y", "mod_rot_z",
            "mod_scl", "mod_scl_x", "mod_scl_y", "mod_scl_z",
        ],
    )]
    mod_xfm: Option<Vec<f64>>,

    /// Bakes the x position of the matched objects, zeroing it on the final
    /// transform and displacing the mesh vertices so the object appears
    /// unmoved.
    #[arg(value_name = "bak-pos-x", long = "bak-pos-x")]
    bak_pos_x: bool,

    /// Bakes the y position of the matched objects.
    #[arg(value_name = "bak-pos-y", long = "bak-pos-y")]
    bak_pos_y: bool,

    /// Bakes the z position of the matched objects.
    #[arg(value_name = "bak-pos-z", long = "bak-pos-z")]
    bak_pos_z: bool,

    /// Bakes the Euler rotation of the matched objects around the x-axis.
    #[arg(value_name = "bak-rot-x", long = "bak-rot-x")]
    bak_rot_x: bool,

    /// Bakes the Euler rotation of the matched objects around the y-axis.
    #[arg(value_name = "bak-rot-y", long = "bak-rot-y")]
    bak_rot_y: bool,

    /// Bakes the Euler rotation of the matched objects around the z-axis.
    #[arg(value_name = "bak-rot-z", long = "bak-rot-z")]
    bak_rot_z: bool,

    /// Bakes the scale of the matched objects along the x-axis.
    #[arg(value_name = "bak-scl-x", long = "bak-scl-x")]
    bak_scl_x: bool,

    /// Bakes the scale of the matched objects along the y-axis.
    #[arg(value_name = "bak-scl-y", long = "bak-scl-y")]
    bak_scl_y: bool,

    /// Bakes the scale of the matched objects along the z-axis.
    #[arg(value_name = "bak-scl-z", long = "bak-scl-z")]
    bak_scl_z: bool,

    /// Bakes all three components of the matched objects' position to 0,
    /// displacing the mesh vertices so the object appears unmoved.
    #[arg(
        value_name = "bak-pos",
        long = "bak-pos",
        conflicts_with_all = ["bak_pos_x", "bak_pos_y", "bak_pos_z", "bak_xfm"],
    )]
    bak_pos: bool,

    /// Bakes all three components of the matched objects' Euler rotation to 0.
    #[arg(
        value_name = "bak-rot",
        long = "bak-rot",
        conflicts_with_all = ["bak_rot_x", "bak_rot_y", "bak_rot_z", "bak_xfm"],
    )]
    bak_rot: bool,

    /// Bakes all three components of the matched objects' scale to 1.
    #[arg(
        value_name = "bak-scl",
        long = "bak-scl",
        conflicts_with_all = ["bak_scl_x", "bak_scl_y", "bak_scl_z", "bak_xfm"],
    )]
    bak_scl: bool,

    /// Bakes the full transform of the matched objects to identity
    /// (pos=0, rot=0, scl=1).
    #[arg(
        value_name = "bak-xfm",
        long = "bak-xfm",
        conflicts_with_all = [
            "bak_pos", "bak_pos_x", "bak_pos_y", "bak_pos_z",
            "bak_rot", "bak_rot_x", "bak_rot_y", "bak_rot_z",
            "bak_scl", "bak_scl_x", "bak_scl_y", "bak_scl_z",
        ],
    )]
    bak_xfm: bool,
}

impl Transform {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let mut patterns = vec![self.pattern];
        patterns.extend(self.select);
        let matched_names = select_object_names(&dependencies, &self.input_fbx, &patterns)?;

        let (set_xfm, mod_xfm) = (self.set_xfm.as_deref(), self.mod_xfm.as_deref());
        let radians = |slots: [Option<f64>; 3]| {
            slots.map(|slot| slot.map(|value| self.rot_unit.to_radians(value)))
        };
        let bake = |all: bool, axes: [bool; 3], identity: f64| {
            axes.map(|axis| (all || self.bak_xfm || axis).then_some(identity))
        };

        // The slot order `fbx_transform.py` reads: set, mod, then bake.
        let transform_slots = [
            axis_slots(
                [self.set_pos_x, self.set_pos_y, self.set_pos_z],
                self.set_pos.as_deref(),
                set_xfm,
                0,
            ),
            radians(axis_slots(
                [self.set_rot_x, self.set_rot_y, self.set_rot_z],
                self.set_rot.as_deref(),
                set_xfm,
                3,
            )),
            axis_slots(
                [self.set_scl_x, self.set_scl_y, self.set_scl_z],
                self.set_scl.as_deref(),
                set_xfm,
                6,
            ),
            axis_slots(
                [self.mod_pos_x, self.mod_pos_y, self.mod_pos_z],
                self.mod_pos.as_deref(),
                mod_xfm,
                0,
            ),
            radians(axis_slots(
                [self.mod_rot_x, self.mod_rot_y, self.mod_rot_z],
                self.mod_rot.as_deref(),
                mod_xfm,
                3,
            )),
            axis_slots(
                [self.mod_scl_x, self.mod_scl_y, self.mod_scl_z],
                self.mod_scl.as_deref(),
                mod_xfm,
                6,
            ),
            bake(
                self.bak_pos,
                [self.bak_pos_x, self.bak_pos_y, self.bak_pos_z],
                0.0,
            ),
            bake(
                self.bak_rot,
                [self.bak_rot_x, self.bak_rot_y, self.bak_rot_z],
                0.0,
            ),
            bake(
                self.bak_scl,
                [self.bak_scl_x, self.bak_scl_y, self.bak_scl_z],
                1.0,
            ),
        ];

        let space = match self.space {
            Some(Space::Local) => "local",
            Some(Space::World) => "world",
            None => "default",
        };

        let output_fbx = self.output_fbx.unwrap_or_else(|| self.input_fbx.clone());
        let mut args: Vec<OsString> = vec![self.input_fbx.into(), output_fbx.into()];
        args.extend(transform_slots.into_iter().flatten().map(slot_arg));
        args.push(space.into());
        args.push(matched_names.len().to_string().into());
        args.extend(matched_names.into_iter().map(OsString::from));

        dependencies.exec_temp_blender_script_with_stdout(&FBX_TRANSFORM_PY, args)
    }
}

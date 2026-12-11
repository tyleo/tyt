use crate::{Dependencies, Error, Result, RotUnit, axis_slots, slot_arg};
use clap::{ArgGroup, Args};
use std::{
    f64::consts::PI,
    ffi::OsString,
    io::{Error as IOError, ErrorKind},
    result::Result as StdResult,
    str,
};

/// Camera controls for the `render` command. Two mutually exclusive paths:
///
/// - **Auto-frame** (`--subject`, `--orbit-*`, `--zoom`, `--yaw` / `--pitch` /
///   `--roll`): computes a look-at pose from scene or subject bounds.
/// - **Explicit pose** (`--cam-pos-*`, `--cam-rot-*`, `--cam-xfm`): sets the
///   camera position and euler rotation directly.
///
/// `--rot-unit` controls the unit for every rotation-valued *input*.
/// `--print-camera` emits the resolved pose to stdout; it has its own
/// independent output unit.
#[derive(Clone, Debug, Args)]
#[command(group(
    ArgGroup::new("explicit_pose").multiple(true).conflicts_with("auto_frame"),
))]
#[command(group(
    ArgGroup::new("auto_frame").multiple(true),
))]
pub struct CameraArgs {
    /// Gitignore-style patterns selecting the objects the camera targets. The
    /// matched objects' combined world bounds drive auto-frame distance,
    /// look-at, and orbit pivot. A bare name matches at any depth, a slashed
    /// pattern anchors to a scene root, and `**/name/**` selects a whole
    /// subtree. Repeatable.
    #[arg(value_name = "subject", long, group = "auto_frame")]
    pub subject: Vec<String>,

    /// Horizontal orbit around the subject up axis. Unit from `--rot-unit`.
    #[arg(
        value_name = "orbit-h",
        long,
        allow_negative_numbers = true,
        group = "auto_frame"
    )]
    pub orbit_h: Option<f64>,

    /// Vertical orbit (elevates or lowers the camera while still facing the
    /// subject). Unit from `--rot-unit`.
    #[arg(
        value_name = "orbit-v",
        long,
        allow_negative_numbers = true,
        group = "auto_frame"
    )]
    pub orbit_v: Option<f64>,

    /// Distance multiplier applied to the auto-computed camera distance.
    /// `<1` closer, `>1` farther.
    #[arg(value_name = "zoom", long, group = "auto_frame")]
    pub zoom: Option<f64>,

    /// Camera-local rotation about the camera's up axis, applied after the
    /// look-at base rotation. Unit from `--rot-unit`.
    #[arg(
        value_name = "yaw",
        long,
        allow_negative_numbers = true,
        group = "auto_frame"
    )]
    pub yaw: Option<f64>,

    /// Camera-local rotation about the camera's right axis, applied after
    /// the look-at base rotation. Unit from `--rot-unit`.
    #[arg(
        value_name = "pitch",
        long,
        allow_negative_numbers = true,
        group = "auto_frame"
    )]
    pub pitch: Option<f64>,

    /// Camera-local rotation about the camera's forward axis, applied after
    /// the look-at base rotation. Unit from `--rot-unit`.
    #[arg(
        value_name = "roll",
        long,
        allow_negative_numbers = true,
        group = "auto_frame"
    )]
    pub roll: Option<f64>,

    /// Sets the x position of the camera.
    #[arg(
        value_name = "x",
        long = "cam-pos-x",
        allow_negative_numbers = true,
        group = "explicit_pose"
    )]
    pub cam_pos_x: Option<f64>,

    /// Sets the y position of the camera.
    #[arg(
        value_name = "y",
        long = "cam-pos-y",
        allow_negative_numbers = true,
        group = "explicit_pose"
    )]
    pub cam_pos_y: Option<f64>,

    /// Sets the z position of the camera.
    #[arg(
        value_name = "z",
        long = "cam-pos-z",
        allow_negative_numbers = true,
        group = "explicit_pose"
    )]
    pub cam_pos_z: Option<f64>,

    /// Sets the Euler rotation of the camera around the x-axis. Unit from
    /// `--rot-unit`.
    #[arg(
        value_name = "x",
        long = "cam-rot-x",
        allow_negative_numbers = true,
        group = "explicit_pose"
    )]
    pub cam_rot_x: Option<f64>,

    /// Sets the Euler rotation of the camera around the y-axis. Unit from
    /// `--rot-unit`.
    #[arg(
        value_name = "y",
        long = "cam-rot-y",
        allow_negative_numbers = true,
        group = "explicit_pose"
    )]
    pub cam_rot_y: Option<f64>,

    /// Sets the Euler rotation of the camera around the z-axis. Unit from
    /// `--rot-unit`.
    #[arg(
        value_name = "z",
        long = "cam-rot-z",
        allow_negative_numbers = true,
        group = "explicit_pose"
    )]
    pub cam_rot_z: Option<f64>,

    /// Sets all three components of the camera's position.
    #[arg(
        value_names = ["x", "y", "z"],
        long = "cam-pos",
        allow_negative_numbers = true,
        num_args = 3,
        group = "explicit_pose",
        conflicts_with_all = ["cam_pos_x", "cam_pos_y", "cam_pos_z", "cam_xfm"],
    )]
    pub cam_pos: Option<Vec<f64>>,

    /// Sets all three components of the camera's Euler rotation. Unit from
    /// `--rot-unit`.
    #[arg(
        value_names = ["x", "y", "z"],
        long = "cam-rot",
        allow_negative_numbers = true,
        num_args = 3,
        group = "explicit_pose",
        conflicts_with_all = ["cam_rot_x", "cam_rot_y", "cam_rot_z", "cam_xfm"],
    )]
    pub cam_rot: Option<Vec<f64>>,

    /// Sets the camera's full pose (position + Euler rotation). Takes six
    /// values in pos-x/y/z, rot-x/y/z order. Rotation unit from `--rot-unit`.
    #[arg(
        value_names = ["px", "py", "pz", "rx", "ry", "rz"],
        long = "cam-xfm",
        allow_negative_numbers = true,
        num_args = 6,
        group = "explicit_pose",
        conflicts_with_all = [
            "cam_pos", "cam_pos_x", "cam_pos_y", "cam_pos_z",
            "cam_rot", "cam_rot_x", "cam_rot_y", "cam_rot_z",
        ],
    )]
    pub cam_xfm: Option<Vec<f64>>,

    /// The unit used for every rotation-valued input (`--orbit-h`,
    /// `--orbit-v`, `--yaw`, `--pitch`, `--roll`, `--cam-rot-*`,
    /// `--cam-rot`, and the rotation portion of `--cam-xfm`). Does not
    /// affect the `--print-camera` output.
    #[arg(value_name = "rot-unit", long = "rot-unit", default_value = "rad")]
    pub rot_unit: RotUnit,

    /// Prints the resolved camera pose to stdout. Takes up to three values
    /// `[<format>] [<unit>] [<precision>]`: `format` is `pose` (JSON),
    /// `pose-args` (paste-able `--cam-pos` and `--cam-rot` args), or
    /// `target-args` (paste-able `--orbit-*`, `--yaw`, and similar args),
    /// defaulting to `target-args` when auto-framed and `pose-args` when the
    /// pose is explicit; `unit` is `rad` (default) or `deg`; and `precision`
    /// is the decimal places (default `2`).
    #[arg(
        value_names = ["format", "unit", "precision"],
        long = "print-camera",
        num_args = 0..=3,
    )]
    pub print_camera: Option<Vec<String>>,
}

impl CameraArgs {
    /// Returns true if any explicit-pose flag was set.
    pub fn has_explicit_pose(&self) -> bool {
        self.cam_pos_x.is_some()
            || self.cam_pos_y.is_some()
            || self.cam_pos_z.is_some()
            || self.cam_rot_x.is_some()
            || self.cam_rot_y.is_some()
            || self.cam_rot_z.is_some()
            || self.cam_pos.is_some()
            || self.cam_rot.is_some()
            || self.cam_xfm.is_some()
    }

    /// Validates cross-cutting rules clap can't express: `--print-camera`
    /// format + unit + precision are well-formed, and `target-args` is not
    /// explicitly paired with an explicit pose.
    pub fn validate(&self) -> Result<()> {
        let Some(tokens) = &self.print_camera else {
            return Ok(());
        };

        if let Some(format_str) = tokens.first() {
            match format_str.as_str() {
                "pose" | "pose-args" | "target-args" => {}

                other => {
                    return Err(Error::IO(IOError::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "--print-camera format must be 'pose', 'pose-args', or 'target-args'; got '{other}'"
                        ),
                    )));
                }
            }
            if format_str == "target-args" && self.has_explicit_pose() {
                return Err(Error::IO(IOError::new(
                    ErrorKind::InvalidInput,
                    "--print-camera target-args cannot describe an explicit pose",
                )));
            }
        }

        if let Some(unit_str) = tokens.get(1)
            && unit_str != "rad"
            && unit_str != "deg"
        {
            return Err(Error::IO(IOError::new(
                ErrorKind::InvalidInput,
                format!("--print-camera unit must be 'rad' or 'deg'; got '{unit_str}'"),
            )));
        }

        if let Some(precision_str) = tokens.get(2) {
            precision_str.parse::<u32>().map_err(|e| {
                IOError::new(
                    ErrorKind::InvalidInput,
                    format!("--print-camera precision must be a non-negative integer: {e}"),
                )
            })?;
        }

        Ok(())
    }

    /// Serializes all modifier args for the Blender script. Rotations are
    /// converted from `self.rot_unit` to radians. `subject_names` is appended
    /// as a count + variable-length tail.
    pub fn to_python_args(&self, subject_names: &[String]) -> Vec<OsString> {
        let xfm = self.cam_xfm.as_deref();
        let position = axis_slots(
            [self.cam_pos_x, self.cam_pos_y, self.cam_pos_z],
            self.cam_pos.as_deref(),
            xfm,
            0,
        );
        let rotation = axis_slots(
            [self.cam_rot_x, self.cam_rot_y, self.cam_rot_z],
            self.cam_rot.as_deref(),
            xfm,
            3,
        )
        .map(|slot| slot.map(|value| self.rot_unit.to_radians(value)));
        let mut args: Vec<OsString> = position.into_iter().chain(rotation).map(slot_arg).collect();

        let radians =
            |angle: Option<f64>| self.rot_unit.to_radians(angle.unwrap_or(0.0)).to_string();
        let modifiers = [
            radians(self.orbit_h),
            radians(self.orbit_v),
            self.zoom.unwrap_or(1.0).to_string(),
            radians(self.yaw),
            radians(self.pitch),
            radians(self.roll),
            self.print_camera.is_some().to_string(),
            subject_names.len().to_string(),
        ];
        args.extend(modifiers.map(OsString::from));
        args.extend(subject_names.iter().map(OsString::from));

        args
    }

    /// Parses the `===CAMERA===` / `===/CAMERA===` block emitted by the Blender
    /// script and writes the formatted output to stdout. No-op when
    /// `--print-camera` wasn't set.
    pub fn emit_print_camera(
        &self,
        dependencies: &impl Dependencies,
        blender_stdout: &[u8],
    ) -> Result<()> {
        let Some(tokens) = &self.print_camera else {
            return Ok(());
        };

        let (position, rotation_rad) = parse_camera_block(blender_stdout)?;

        let unit_str = tokens.get(1).map(String::as_str).unwrap_or("rad");
        let precision: usize = tokens
            .get(2)
            .map(String::as_str)
            .unwrap_or("2")
            .parse()
            .expect("precision validated earlier");
        let rad_to_out = if unit_str == "deg" { 180.0 / PI } else { 1.0 };
        let format = match tokens.first() {
            Some(f) => f.as_str(),

            None => {
                if self.has_explicit_pose() {
                    "pose-args"
                } else {
                    "target-args"
                }
            }
        };

        let [px, py, pz] = position;
        let [rx, ry, rz] = rotation_rad.map(|angle| angle * rad_to_out);

        let output = match format {
            "pose" => format!(
                "{{\"Position\": {{\"X\": {px:.precision$}, \"Y\": {py:.precision$}, \"Z\": {pz:.precision$}}}, \"Rotation\": {{\"X\": {rx:.precision$}, \"Y\": {ry:.precision$}, \"Z\": {rz:.precision$}}}}}\n"
            ),

            "pose-args" => format!(
                "--cam-pos {px:.precision$} {py:.precision$} {pz:.precision$} --cam-rot {rx:.precision$} {ry:.precision$} {rz:.precision$} --rot-unit {unit_str}\n"
            ),

            "target-args" => format_target_args(self, unit_str, precision),

            _ => unreachable!("format validated earlier"),
        };

        dependencies.write_stdout(output.as_bytes())?;
        Ok(())
    }
}

fn format_target_args(args: &CameraArgs, unit_str: &str, precision: usize) -> String {
    let rad_to_out = if unit_str == "deg" { 180.0 / PI } else { 1.0 };
    let angle_out = |value: f64| args.rot_unit.to_radians(value) * rad_to_out;

    let mut parts: Vec<String> = args
        .subject
        .iter()
        .map(|subject| format!("--subject '{subject}'"))
        .collect();
    let values = [
        ("--orbit-h", args.orbit_h.map(angle_out)),
        ("--orbit-v", args.orbit_v.map(angle_out)),
        ("--zoom", args.zoom),
        ("--yaw", args.yaw.map(angle_out)),
        ("--pitch", args.pitch.map(angle_out)),
        ("--roll", args.roll.map(angle_out)),
    ];
    for (flag, value) in values {
        if let Some(value) = value {
            parts.push(format!("{flag} {value:.precision$}"));
        }
    }
    parts.push(format!("--rot-unit {unit_str}"));
    format!("{}\n", parts.join(" "))
}

fn parse_camera_block(bytes: &[u8]) -> Result<([f64; 3], [f64; 3])> {
    const OPEN: &[u8] = b"===CAMERA===";
    const CLOSE: &[u8] = b"===/CAMERA===";

    let start = bytes
        .windows(OPEN.len())
        .position(|window| window == OPEN)
        .ok_or_else(|| IOError::new(ErrorKind::InvalidData, "camera block marker not found"))?;
    let body_start = start + OPEN.len();
    let close_rel = bytes[body_start..]
        .windows(CLOSE.len())
        .position(|window| window == CLOSE)
        .ok_or_else(|| {
            IOError::new(
                ErrorKind::InvalidData,
                "camera block close marker not found",
            )
        })?;
    let body = &bytes[body_start..body_start + close_rel];

    let text = str::from_utf8(body).map_err(|e| {
        IOError::new(
            ErrorKind::InvalidData,
            format!("camera block not valid utf-8: {e}"),
        )
    })?;

    let mut position: Option<[f64; 3]> = None;
    let mut rotation: Option<[f64; 3]> = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("POSITION") {
            position = Some(parse_three_floats(rest.trim())?);
        } else if let Some(rest) = line.strip_prefix("ROTATION") {
            rotation = Some(parse_three_floats(rest.trim())?);
        }
    }

    let position = position.ok_or_else(|| {
        IOError::new(ErrorKind::InvalidData, "camera block missing POSITION line")
    })?;
    let rotation = rotation.ok_or_else(|| {
        IOError::new(ErrorKind::InvalidData, "camera block missing ROTATION line")
    })?;
    Ok((position, rotation))
}

fn parse_three_floats(s: &str) -> Result<[f64; 3]> {
    let values: Vec<f64> = s
        .split_whitespace()
        .map(|t| t.parse::<f64>())
        .collect::<StdResult<Vec<_>, _>>()
        .map_err(|e| {
            IOError::new(
                ErrorKind::InvalidData,
                format!("camera block: invalid float: {e}"),
            )
        })?;
    if values.len() != 3 {
        return Err(Error::IO(IOError::new(
            ErrorKind::InvalidData,
            format!("camera block: expected 3 floats, got {}", values.len()),
        )));
    }
    Ok([values[0], values[1], values[2]])
}

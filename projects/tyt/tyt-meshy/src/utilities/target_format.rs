use clap::ValueEnum;

/// A 3D file format Meshy can include in a task's output.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum TargetFormat {
    /// glTF binary.
    Glb,

    /// Wavefront OBJ.
    Obj,

    /// Autodesk FBX.
    Fbx,

    /// Stereolithography.
    Stl,

    /// Universal Scene Description (zipped).
    Usdz,

    /// 3D Manufacturing Format.
    #[value(name = "3mf")]
    ThreeMf,
}

impl TargetFormat {
    /// Returns the string sent in the API's `target_formats`.
    pub fn as_api_str(self) -> &'static str {
        match self {
            TargetFormat::Glb => "glb",
            TargetFormat::Obj => "obj",
            TargetFormat::Fbx => "fbx",
            TargetFormat::Stl => "stl",
            TargetFormat::Usdz => "usdz",
            TargetFormat::ThreeMf => "3mf",
        }
    }

    /// Returns the API's `target_formats` for the given `--target-format`
    /// values: `usdz` when there are none, otherwise each format once, in order.
    pub fn api_strs(formats: &[TargetFormat]) -> Vec<String> {
        let formats: &[TargetFormat] = if formats.is_empty() {
            &[TargetFormat::Usdz]
        } else {
            formats
        };
        let mut strs: Vec<String> = Vec::new();
        for format in formats {
            let format = format.as_api_str().to_owned();
            if !strs.contains(&format) {
                strs.push(format);
            }
        }
        strs
    }
}

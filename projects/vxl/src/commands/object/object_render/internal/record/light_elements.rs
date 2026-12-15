use crate::{
    CliValue, Error, Result,
    commands::{LightEntry, LightKind, NonNegativeF64, SpotCone, SrgbColor, TransformFrame},
};
use ty_math::{TyLinSrgbF64, TyVector3F64};
use voxsmith::operations::object::{
    LightRecord, PositionTransform, RenderShadow, Rotation, RotationTransform, SpotTransform,
};

/// The kinds that shine from somewhere, every kind but the hemisphere.
const DIRECT_KINDS: &[LightKind] = &[LightKind::Directional, LightKind::Point, LightKind::Spot];

/// A light's elements as the flags set them, over the light's entry: the
/// rig's, or the defaults of a declared light's kind. A flag setting an
/// element twice errors, as does one whose element the light's kind never
/// reads.
#[derive(Debug)]
pub struct LightElements {
    index: u32,

    entry: LightEntry,

    frame: Option<TransformFrame>,

    node: Option<String>,

    position: Option<TyVector3F64>,

    rotation: Option<Rotation>,

    orbit: Option<Orbit>,

    shadow: Option<RenderShadow>,

    color: Option<TyLinSrgbF64>,

    strength: Option<f64>,

    range: Option<f64>,

    cone: Option<SpotCone>,

    sky: Option<TyLinSrgbF64>,

    ground: Option<TyLinSrgbF64>,
}

/// An orbit's values before the kind picks the shape they lower into.
#[derive(Debug)]
struct Orbit {
    azimuth: f64,

    elevation: f64,

    distance: f64,
}

impl LightElements {
    /// The empty elements of light `index`, declared as `kind`, over the
    /// kind's defaults.
    pub(crate) fn declared(index: u32, kind: LightKind) -> Self {
        LightElements::from_entry(index, LightEntry::defaults(kind))
    }

    /// The empty elements of light `index` over the rig's `entry`.
    pub(crate) fn from_entry(index: u32, entry: LightEntry) -> Self {
        LightElements {
            index,
            entry,
            frame: None,
            node: None,
            position: None,
            rotation: None,
            orbit: None,
            shadow: None,
            color: None,
            strength: None,
            range: None,
            cone: None,
            sky: None,
            ground: None,
        }
    }

    /// Sets the frame the transform is read in, which `flag` gives.
    pub(crate) fn set_frame(&mut self, flag: &str, frame: TransformFrame) -> Result<()> {
        self.check_kind(flag, DIRECT_KINDS)?;
        self.check_posed(flag)?;

        claim(&mut self.frame, frame, flag, self.index, "frame")
    }

    /// Sets the node path the `node` frame reads, which `flag` gives.
    pub(crate) fn set_node(&mut self, flag: &str, path: String) -> Result<()> {
        self.check_kind(flag, DIRECT_KINDS)?;
        self.check_posed(flag)?;

        claim(&mut self.node, path, flag, self.index, "node path")
    }

    /// Sets the position, which `flag` gives.
    pub(crate) fn set_position(&mut self, flag: &str, position: TyVector3F64) -> Result<()> {
        self.check_kind(flag, &[LightKind::Point, LightKind::Spot])?;
        self.check_posed(flag)?;

        claim(&mut self.position, position, flag, self.index, "position")
    }

    /// Sets the rotation, which `flag` gives.
    pub(crate) fn set_rotation(&mut self, flag: &str, rotation: Rotation) -> Result<()> {
        self.check_kind(flag, &[LightKind::Directional, LightKind::Spot])?;
        self.check_posed(flag)?;

        claim(&mut self.rotation, rotation, flag, self.index, "rotation")
    }

    /// Sets the whole transform to the orbit `flag` gives: an azimuth and an
    /// elevation in degrees and a distance in meters.
    pub(crate) fn set_orbit(
        &mut self,
        flag: &str,
        azimuth: f64,
        elevation: f64,
        distance: f64,
    ) -> Result<()> {
        self.check_kind(flag, &[LightKind::Point, LightKind::Spot])?;

        if self.frame.is_some()
            || self.node.is_some()
            || self.position.is_some()
            || self.rotation.is_some()
        {
            return Err(Error::usage(format!(
                "{flag} sets light {}'s transform, which --light-frame, --light-node, \
                 --light-position, or a rotation flag sets already",
                self.index
            )));
        }

        let orbit = Orbit {
            azimuth,
            elevation,
            distance,
        };

        claim(&mut self.orbit, orbit, flag, self.index, "transform")
    }

    /// Sets the shadow granularity, which `flag` gives.
    pub(crate) fn set_shadow(&mut self, flag: &str, shadow: RenderShadow) -> Result<()> {
        self.check_kind(flag, DIRECT_KINDS)?;

        claim(&mut self.shadow, shadow, flag, self.index, "shadow")
    }

    /// Sets the color, which `flag` gives.
    pub(crate) fn set_color(&mut self, flag: &str, color: TyLinSrgbF64) -> Result<()> {
        self.check_kind(flag, DIRECT_KINDS)?;

        claim(&mut self.color, color, flag, self.index, "color")
    }

    /// Sets the strength, which `flag` gives.
    pub(crate) fn set_strength(&mut self, flag: &str, strength: f64) -> Result<()> {
        claim(&mut self.strength, strength, flag, self.index, "strength")
    }

    /// Sets the range in meters, which `flag` gives.
    pub(crate) fn set_range(&mut self, flag: &str, range: f64) -> Result<()> {
        self.check_kind(flag, &[LightKind::Point, LightKind::Spot])?;

        claim(&mut self.range, range, flag, self.index, "range")
    }

    /// Sets the cone half-angles in degrees, which `flag` gives. Errors
    /// unless the inner angle is below the outer, which is at most `90`.
    pub(crate) fn set_cone(&mut self, flag: &str, inner: f64, outer: f64) -> Result<()> {
        self.check_kind(flag, &[LightKind::Spot])?;

        let cone = SpotCone::new(inner, outer)
            .map_err(|reason| Error::usage(format!("light {}'s {reason}", self.index)))?;

        claim(&mut self.cone, cone, flag, self.index, "cone")
    }

    /// Sets the sky color, which `flag` gives.
    pub(crate) fn set_sky(&mut self, flag: &str, sky: TyLinSrgbF64) -> Result<()> {
        self.check_kind(flag, &[LightKind::Hemisphere])?;

        claim(&mut self.sky, sky, flag, self.index, "sky")
    }

    /// Sets the ground color, which `flag` gives.
    pub(crate) fn set_ground(&mut self, flag: &str, ground: TyLinSrgbF64) -> Result<()> {
        self.check_kind(flag, &[LightKind::Hemisphere])?;

        claim(&mut self.ground, ground, flag, self.index, "ground")
    }

    /// The light record the elements lower into. A flag's element stands,
    /// and the light's entry fills the rest. Errors if a directional, point,
    /// or spot light has no transform, a posed transform lacks a part, a
    /// directional light's frame is `subject`, or a node path sits under
    /// another frame.
    pub(crate) fn finish(self) -> Result<LightRecord> {
        let index = self.index;

        let linear = |flag: Option<TyLinSrgbF64>, entry: SrgbColor| {
            flag.unwrap_or_else(|| entry.to_linear())
        };

        let strength = |entry: NonNegativeF64| self.strength.unwrap_or(entry.0);

        let node = self.node;
        let has_node = node.is_some();

        let node_path = |frame| node_path(index, frame, node);

        Ok(match self.entry {
            LightEntry::Directional {
                transform: entry_transform,
                shadow: entry_shadow,
                color: entry_color,
                strength: entry_strength,
            } => {
                let transform = match (self.frame, self.rotation) {
                    (None, None) if !has_node => entry_transform
                        .map(|transform| transform.into_transform())
                        .ok_or_else(|| {
                            Error::usage(format!(
                                "light {index} has no transform; give it --light-frame and a \
                                 rotation flag"
                            ))
                        })?,

                    (Some(frame), Some(rotation)) => match (frame, node_path(frame)?) {
                        (TransformFrame::World, _) => RotationTransform::World { rotation },

                        (TransformFrame::Camera, _) => RotationTransform::Camera { rotation },

                        (TransformFrame::Node, path) => RotationTransform::Node {
                            path: path.expect("the node frame found its path"),
                            rotation,
                        },

                        (TransformFrame::Subject, _) => {
                            return Err(Error::usage(format!(
                                "light {index}'s frame is subject, and a directional light's \
                                 frame is world, camera, or node"
                            )));
                        }
                    },

                    (frame, _) => {
                        return Err(Error::usage(format!(
                            "light {index}'s transform lacks {}; a directional light takes \
                             --light-frame and a rotation flag",
                            if frame.is_none() {
                                "--light-frame"
                            } else {
                                "a rotation flag"
                            }
                        )));
                    }
                };

                LightRecord::Directional {
                    transform,
                    shadow: self.shadow.unwrap_or(entry_shadow.0),
                    color: linear(self.color, entry_color),
                    strength: strength(entry_strength),
                }
            }

            LightEntry::Point {
                transform: entry_transform,
                shadow: entry_shadow,
                color: entry_color,
                strength: entry_strength,
                range: entry_range,
            } => {
                let transform = match (self.orbit, self.frame, self.position) {
                    (
                        Some(Orbit {
                            azimuth,
                            elevation,
                            distance,
                        }),
                        ..,
                    ) => PositionTransform::Orbit {
                        azimuth,
                        elevation,
                        distance,
                    },

                    (None, None, None) if !has_node => entry_transform
                        .map(|transform| transform.into_transform())
                        .ok_or_else(|| {
                            Error::usage(format!(
                                "light {index} has no transform; give it --light-orbit, or \
                                 --light-frame with --light-position"
                            ))
                        })?,

                    (None, Some(frame), Some(position)) => match (frame, node_path(frame)?) {
                        (TransformFrame::World, _) => PositionTransform::World { position },

                        (TransformFrame::Subject, _) => PositionTransform::Subject { position },

                        (TransformFrame::Camera, _) => PositionTransform::Camera { position },

                        (TransformFrame::Node, path) => PositionTransform::Node {
                            path: path.expect("the node frame found its path"),
                            position,
                        },
                    },

                    (None, frame, _) => {
                        return Err(Error::usage(format!(
                            "light {index}'s transform lacks {}; a posed point light takes \
                             --light-frame and --light-position",
                            if frame.is_none() {
                                "--light-frame"
                            } else {
                                "--light-position"
                            }
                        )));
                    }
                };

                LightRecord::Point {
                    transform,
                    shadow: self.shadow.unwrap_or(entry_shadow.0),
                    color: linear(self.color, entry_color),
                    strength: strength(entry_strength),
                    range: self.range.or(entry_range.map(|range| range.0)),
                }
            }

            LightEntry::Spot {
                transform: entry_transform,
                shadow: entry_shadow,
                color: entry_color,
                strength: entry_strength,
                range: entry_range,
                inner_cone: entry_inner_cone,
                outer_cone: entry_outer_cone,
            } => {
                let transform = match (self.orbit, self.frame, self.position, self.rotation) {
                    (
                        Some(Orbit {
                            azimuth,
                            elevation,
                            distance,
                        }),
                        ..,
                    ) => SpotTransform::Orbit {
                        azimuth,
                        elevation,
                        distance,
                    },

                    (None, None, None, None) if !has_node => entry_transform
                        .map(|transform| transform.into_transform())
                        .ok_or_else(|| {
                            Error::usage(format!(
                                "light {index} has no transform; give it --light-orbit, or \
                                 --light-frame with --light-position and a rotation flag"
                            ))
                        })?,

                    (None, Some(frame), Some(position), Some(rotation)) => {
                        match (frame, node_path(frame)?) {
                            (TransformFrame::World, _) => {
                                SpotTransform::World { position, rotation }
                            }

                            (TransformFrame::Subject, _) => {
                                SpotTransform::Subject { position, rotation }
                            }

                            (TransformFrame::Camera, _) => {
                                SpotTransform::Camera { position, rotation }
                            }

                            (TransformFrame::Node, path) => SpotTransform::Node {
                                path: path.expect("the node frame found its path"),
                                position,
                                rotation,
                            },
                        }
                    }

                    (None, frame, position, rotation) => {
                        let missing: Vec<&str> = [
                            (frame.is_none(), "--light-frame"),
                            (position.is_none(), "--light-position"),
                            (rotation.is_none(), "a rotation flag"),
                        ]
                        .into_iter()
                        .filter_map(|(missing, flag)| missing.then_some(flag))
                        .collect();

                        return Err(Error::usage(format!(
                            "light {index}'s transform lacks {}; a posed spot light takes \
                             --light-frame, --light-position, and a rotation flag",
                            missing.join(" and ")
                        )));
                    }
                };

                let cone = self.cone.unwrap_or_else(|| {
                    SpotCone::new(entry_inner_cone.0, entry_outer_cone.0)
                        .expect("a rig's cone checks as its profile loads, and the default holds")
                });

                LightRecord::Spot {
                    transform,
                    shadow: self.shadow.unwrap_or(entry_shadow.0),
                    color: linear(self.color, entry_color),
                    strength: strength(entry_strength),
                    range: self.range.or(entry_range.map(|range| range.0)),
                    inner_cone: cone.inner,
                    outer_cone: cone.outer,
                }
            }

            LightEntry::Hemisphere {
                sky: entry_sky,
                ground: entry_ground,
                strength: entry_strength,
            } => LightRecord::Hemisphere {
                sky: linear(self.sky, entry_sky),
                ground: linear(self.ground, entry_ground),
                strength: strength(entry_strength),
            },
        })
    }

    /// Errors unless the light's kind is one of `kinds`, the kinds `flag`
    /// applies to.
    fn check_kind(&self, flag: &str, kinds: &[LightKind]) -> Result<()> {
        let kind = self.entry.kind();

        if kinds.contains(&kind) {
            return Ok(());
        }

        let applies: Vec<_> = kinds.iter().map(|kind| kind.name()).collect();

        let applies = match applies.as_slice() {
            [one] => (*one).to_owned(),

            [first, last] => format!("{first} or {last}"),

            [rest @ .., last] => format!("{}, or {last}", rest.join(", ")),

            [] => unreachable!("a flag applies to some kind"),
        };

        Err(Error::usage(format!(
            "{flag} applies to a {applies} light, and light {} is {}",
            self.index,
            kind.name()
        )))
    }

    /// Errors when `flag` poses a light whose transform an orbit set already.
    fn check_posed(&self, flag: &str) -> Result<()> {
        if self.orbit.is_some() {
            return Err(Error::usage(format!(
                "{flag} sets light {}'s transform, which --light-orbit sets already",
                self.index
            )));
        }

        Ok(())
    }
}

/// Fills `slot` with `value`, the `element` of light `index` that `flag`
/// gives. A slot filled already errors.
fn claim<T>(slot: &mut Option<T>, value: T, flag: &str, index: u32, element: &str) -> Result<()> {
    if slot.is_some() {
        return Err(Error::usage(format!(
            "{flag} sets light {index}'s {element}, which is set already"
        )));
    }

    *slot = Some(value);

    Ok(())
}

/// The node path light `index` reads under `frame`: the path given under the
/// `node` frame, and none under another. Errors if a path sits under another
/// frame or the `node` frame has none.
fn node_path(index: u32, frame: TransformFrame, node: Option<String>) -> Result<Option<String>> {
    match (frame, node) {
        (TransformFrame::Node, Some(path)) => Ok(Some(path)),

        (TransformFrame::Node, None) => Err(Error::usage(format!(
            "light {index}'s frame is node, and its transform lacks --light-node"
        ))),

        (_, Some(path)) => Err(Error::usage(format!(
            "light {index} reads the node path `{path}`, which applies under the node frame, and \
             its frame is {}",
            frame.name()
        ))),

        (_, None) => Ok(None),
    }
}

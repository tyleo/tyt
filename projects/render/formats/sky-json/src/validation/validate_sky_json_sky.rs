use crate::{
    SkyJsonSky,
    validation::{Error, Result},
};

/// How far a sprite's rotation may stray from unit length.
const UNIT_TOLERANCE: f64 = 1e-6;

/// Checks `sky` against the format's ranges, and fails on the first
/// finding:
///
/// 1. the strength is finite and zero or more
/// 2. each sprite's width lies above `0` and below `180` degrees, and its
///    rotation is a unit quaternion
/// 3. at most one sprite is the sun
///
/// The images go unread here.
pub fn validate_sky_json_sky(sky: &SkyJsonSky) -> Result<()> {
    if !(sky.strength.is_finite() && sky.strength >= 0.0) {
        return invalid(format!(
            "the strength {} is not finite and zero or more",
            sky.strength
        ));
    }

    for (index, sprite) in sky.sprites.iter().enumerate() {
        if !(sprite.width > 0.0 && sprite.width < 180.0) {
            return invalid(format!(
                "sprite {index}'s width {} is not above 0 and below 180 degrees",
                sprite.width
            ));
        }

        let length = (sprite.rotation.iter())
            .map(|part| part * part)
            .sum::<f64>()
            .sqrt();

        // A NaN part fails here too.
        let unit = (length - 1.0).abs() <= UNIT_TOLERANCE;

        if !unit {
            return invalid(format!(
                "sprite {index} has a rotation {length} long, not a unit quaternion"
            ));
        }
    }

    let suns = sky.sprites.iter().filter(|sprite| sprite.sun).count();

    if suns > 1 {
        return invalid(format!(
            "{suns} sprites are its sun, and a sky has at most one"
        ));
    }

    Ok(())
}

fn invalid(message: String) -> Result<()> {
    Err(Error::Invalid(message))
}

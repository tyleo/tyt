use crate::{Error, ModelGallery, Result, StandPin};
use std::time::Instant;

/// The stands a gallery's view moves through once its first model lands.
#[derive(Clone, Debug)]
pub struct GalleryPlaces {
    stands: Vec<StandPin>,

    /// The seconds each stand holds before the next.
    seconds: Option<f64>,

    /// Whether the stands hold the view in place of the controls and the
    /// head.
    pin: bool,

    /// The stand in place and when it took its place, once one has.
    at: Option<(usize, Instant)>,
}

impl GalleryPlaces {
    /// Stands that hold `seconds` each, pinned where `pin` holds.
    /// A pin with no stand holds the table stand. Errors if more than one
    /// stand comes with no seconds, seconds come with fewer than two
    /// stands, or a stand that walks or spins comes with no pin.
    pub fn new(stands: Vec<StandPin>, seconds: Option<f64>, pin: bool) -> Result<Self> {
        if (stands.len() > 1) != seconds.is_some() {
            return Err(Error::PlaceSeconds {
                places: stands.len(),
                seconds,
            });
        }

        if !pin
            && let Some(walks) = (stands.iter())
                .find(|stand| matches!(stand, StandPin::At { speed, spin, .. } if *speed > 0.0 || *spin != 0.0))
        {
            return Err(Error::PlacedWalk {
                pin: walks.to_string(),
            });
        }

        let stands = if pin && stands.is_empty() {
            vec![StandPin::Table { times: 1.0 }]
        } else {
            stands
        };

        Ok(GalleryPlaces {
            stands,
            seconds,
            pin,
            at: None,
        })
    }

    /// Moves `gallery`'s view to the first stand once a model is in view,
    /// and on to each next stand at `now` once the one before has held
    /// its seconds. Returns the line that reports a move.
    pub fn step(&mut self, gallery: &mut ModelGallery, now: Instant) -> Result<Option<String>> {
        if self.stands.is_empty() || gallery.stand().is_none() {
            return Ok(None);
        }

        let next = match self.at {
            None => 0,

            Some((at, since)) => {
                let held =
                    (self.seconds).is_some_and(|seconds| (now - since).as_secs_f64() >= seconds);

                if !held || at + 1 == self.stands.len() {
                    return Ok(None);
                }

                at + 1
            }
        };

        let stand = self.stands[next];

        if self.pin {
            gallery.pin(Some(stand));
        } else {
            gallery.place(stand)?;
        }

        self.at = Some((next, now));

        let pinned = if self.pin { ", pinned" } else { "" };

        Ok(Some(format!(
            "place {} of {}: {stand}{pinned}",
            next + 1,
            self.stands.len()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ty_math::TyVector3F64;

    /// A stand at the origin that walks at `speed`.
    fn at(speed: f64) -> StandPin {
        StandPin::At {
            origin: TyVector3F64::ZERO,
            turn: 0.0,
            pitch: 0.0,
            scale: 1.0,
            speed,
            spin: 0.0,
        }
    }

    #[test]
    fn stands_and_seconds_come_together() {
        assert!(GalleryPlaces::new(vec![at(0.0)], None, false).is_ok());
        assert!(GalleryPlaces::new(vec![at(0.0), at(0.0)], Some(5.0), false).is_ok());

        for (stands, seconds) in [(2, None), (1, Some(5.0)), (0, Some(5.0))] {
            assert!(matches!(
                GalleryPlaces::new(vec![at(0.0); stands], seconds, false),
                Err(Error::PlaceSeconds { .. })
            ));
        }
    }

    #[test]
    fn a_stand_that_walks_needs_a_pin() {
        assert!(matches!(
            GalleryPlaces::new(vec![at(2.0)], None, false),
            Err(Error::PlacedWalk { .. })
        ));
        assert!(GalleryPlaces::new(vec![at(2.0)], None, true).is_ok());
    }

    #[test]
    fn a_pin_alone_holds_the_table() {
        let places = GalleryPlaces::new(Vec::new(), None, true).unwrap();

        assert_eq!(places.stands, [StandPin::Table { times: 1.0 }]);
    }
}

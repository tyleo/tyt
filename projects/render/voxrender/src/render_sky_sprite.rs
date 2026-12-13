use crate::RenderSkySpritePlacement;
use ty_math::{TyQuaternionF64, TyVector3F64};

/// A sprite on a sky: a square of the sky's image, laid on the sky in its
/// own grid. Its pixels are square on the plane that touches the sky at the
/// sprite's center, so it keeps its shape anywhere on the sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSkySprite {
    /// The column of the square's top left pixel in the sky's image.
    pub x: u32,

    /// The row of the square's top left pixel in the sky's image.
    pub y: u32,

    /// The square's side in pixels. The square lies within one spare square
    /// of the cross.
    pub side: u32,

    /// The angle across the sprite in radians, within `(0, pi)`.
    pub width: f64,

    /// Where the sprite sits.
    pub placement: RenderSkySpritePlacement,
}

impl RenderSkySprite {
    /// The pixel of the sprite's square, as `(column, row)` from its top
    /// left, that `direction` looks through when the sprite sits under
    /// `rotation`, or `None` past the sprite's edges.
    ///
    /// The sprite's center lies along the rotation's +Z, its up along +Y,
    /// and its right, seen from inside the sky, along -X. On the plane that
    /// touches the sky at the center, `direction` lands at `u` along the
    /// right and `v` along the up, each over the tangent of half the
    /// width. The column is `floor((u + 1) / 2 * side)` and the row is
    /// `floor((1 - v) / 2 * side)`. A direction away from the center's half
    /// of the sky misses.
    pub fn pixel_at(
        &self,
        direction: TyVector3F64,
        rotation: TyQuaternionF64,
    ) -> Option<(u32, u32)> {
        let center = rotation * TyVector3F64::Z;
        let along = direction.dot(center);

        if along <= 0.0 {
            return None;
        }

        let half = (self.width / 2.0).tan() * along;
        let u = direction.dot(rotation * -TyVector3F64::X) / half;
        let v = direction.dot(rotation * TyVector3F64::Y) / half;

        let side = f64::from(self.side);
        let x = ((u + 1.0) / 2.0 * side).floor();
        let y = ((1.0 - v) / 2.0 * side).floor();
        let within = 0.0..side;

        (within.contains(&x) && within.contains(&y)).then_some((x as u32, y as u32))
    }
}

#[cfg(test)]
mod tests {
    use crate::{RenderSkySprite, RenderSkySpritePlacement, SkyTexel};
    use ty_math::{TyQuaternionExt, TyQuaternionF64, TyVector3F64};

    fn sprite(side: u32, width: f64) -> RenderSkySprite {
        RenderSkySprite {
            x: 0,
            y: 0,
            side,
            width,
            placement: RenderSkySpritePlacement::Rotation {
                rotation: TyQuaternionF64::IDENTITY,
            },
        }
    }

    /// The direction through the center of pixel `(x, y)` of `sprite`
    /// under `rotation`.
    fn through(
        sprite: &RenderSkySprite,
        rotation: TyQuaternionF64,
        x: u32,
        y: u32,
    ) -> TyVector3F64 {
        let half = (sprite.width / 2.0).tan();
        let side = f64::from(sprite.side);
        let u = ((f64::from(x) + 0.5) / side * 2.0 - 1.0) * half;
        let v = (1.0 - (f64::from(y) + 0.5) / side * 2.0) * half;

        rotation * TyVector3F64::new(-u, v, 1.0)
    }

    #[test]
    fn a_sprite_sits_along_its_rotation_with_up_along_its_y() {
        let even = sprite(4, 0.2);

        // At rest the sprite sits behind a view at rest, with its right
        // toward -X as seen from inside.
        assert_eq!(
            even.pixel_at(TyVector3F64::Z, TyQuaternionF64::IDENTITY),
            Some((2, 2))
        );
        let right = TyVector3F64::new(-0.07, 0.0, 1.0);
        assert_eq!(
            even.pixel_at(right, TyQuaternionF64::IDENTITY),
            Some((3, 2))
        );
        let up = TyVector3F64::new(0.0, 0.07, 1.0);
        assert_eq!(even.pixel_at(up, TyQuaternionF64::IDENTITY), Some((2, 0)));

        // Ahead of a view at rest it misses.
        assert_eq!(
            even.pixel_at(-TyVector3F64::Z, TyQuaternionF64::IDENTITY),
            None
        );

        // Turned toward a sun up and to the right of ahead, it sits there.
        // An odd side puts a pixel's center rather than an edge at the
        // sprite's center.
        let odd = sprite(5, 0.2);
        let toward = TyVector3F64::new(1.0, 1.0, -1.0).normalize();
        let rotation = TyQuaternionF64::from_look_direction(-toward, TyVector3F64::Y).unwrap();
        assert_eq!(odd.pixel_at(toward, rotation), Some((2, 2)));
        assert_eq!(odd.pixel_at(TyVector3F64::Z, rotation), None);
    }

    #[test]
    fn a_sprite_ends_at_its_width() {
        let sprite = sprite(4, 0.2);
        let half = 0.1f64.tan();

        let inside = TyVector3F64::new(0.0, half * 0.99, 1.0);
        assert_eq!(
            sprite.pixel_at(inside, TyQuaternionF64::IDENTITY),
            Some((2, 0))
        );

        let outside = TyVector3F64::new(0.0, half * 1.01, 1.0);
        assert_eq!(sprite.pixel_at(outside, TyQuaternionF64::IDENTITY), None);

        let outside = TyVector3F64::new(half * 1.01, 0.0, 1.0);
        assert_eq!(sprite.pixel_at(outside, TyQuaternionF64::IDENTITY), None);
    }

    #[test]
    fn a_sprite_at_a_cube_corner_keeps_square_pixels() {
        // A 9-pixel sun over a corner of the cube spans three faces, and
        // each pixel center comes back to its pixel.
        let sprite = sprite(9, 0.15);
        let toward = TyVector3F64::new(1.0, 1.0, -1.0).normalize();
        let rotation = TyQuaternionF64::from_look_direction(-toward, TyVector3F64::Y).unwrap();

        let mut faces = Vec::new();

        for y in 0..9 {
            for x in 0..9 {
                let direction = through(&sprite, rotation, x, y);
                assert_eq!(sprite.pixel_at(direction, rotation), Some((x, y)));

                faces.push(SkyTexel::from_direction(direction, 128).face);
            }
        }

        faces.sort_by_key(|face| face.index());
        faces.dedup();
        assert_eq!(faces.len(), 3);

        // Pixels across the middle row and column span the same angle.
        let angle = |a: TyVector3F64, b: TyVector3F64| a.normalize().dot(b.normalize()).acos();
        let across = angle(
            through(&sprite, rotation, 3, 4),
            through(&sprite, rotation, 4, 4),
        );
        let down = angle(
            through(&sprite, rotation, 4, 3),
            through(&sprite, rotation, 4, 4),
        );
        assert!((across - down).abs() < 1e-12);
    }
}

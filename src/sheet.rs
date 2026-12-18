use image::{RgbImage, RgbaImage};

use crate::canvas::{canvas_size, place_image};
use crate::ops::{DeltaImage, delta_between, delta_to_display};

/// The computed images for one Left / Delta / Right comparison row.
///
/// `left` and `right` are the originals placed on the shared comparison
/// canvas (scaled up as needed, centered, with transparent uncovered areas).
/// `delta` is the signed per-channel difference on that same canvas.
pub struct Comparison {
    pub left: RgbaImage,
    pub right: RgbaImage,
    pub delta: DeltaImage,
}

impl Comparison {
    pub fn new(left: &RgbImage, right: &RgbImage) -> Self {
        let (width, height) = canvas_size(left, right);
        let placed_left = place_image(left, width, height);
        let placed_right = place_image(right, width, height);
        let delta = delta_between(&placed_left, &placed_right);

        Self {
            left: placed_left,
            right: placed_right,
            delta,
        }
    }

    /// The signed delta mapped into the first viewer's 128-offset RGBA display.
    pub fn delta_display(&self) -> RgbaImage {
        delta_to_display(&self.delta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, Rgba};

    #[test]
    fn different_sized_images_share_the_max_canvas() {
        let left = RgbImage::from_pixel(2, 2, Rgb([255, 0, 0]));
        let right = RgbImage::from_pixel(4, 2, Rgb([0, 0, 255]));

        let comparison = Comparison::new(&left, &right);

        assert_eq!(comparison.delta.dimensions(), (4, 2));
        assert_eq!(comparison.left.dimensions(), (4, 2));
        assert_eq!(comparison.right.dimensions(), (4, 2));

        // Left (2x2) is centered at x = 1..=2; columns 0 and 3 are unmatched.
        assert_eq!(comparison.left.get_pixel(0, 0)[3], 0);
        assert_eq!(comparison.left.get_pixel(1, 0), &Rgba([255, 0, 0, 255]));
        assert_eq!(comparison.left.get_pixel(3, 0)[3], 0);

        assert_eq!(comparison.delta.pixel(0, 0).alpha, 0);
        assert_eq!(comparison.delta.pixel(3, 0).alpha, 0);
        let delta = comparison.delta.pixel(1, 0);
        assert_eq!(delta.channels, [255, 0, -255]);
        assert_eq!(delta.alpha, 255);

        // 255 maps to 255, 0 to 128, -255 clips to 0.
        assert_eq!(
            comparison.delta_display().get_pixel(1, 0),
            &Rgba([255, 128, 0, 255])
        );
        assert_eq!(comparison.delta_display().get_pixel(0, 0), &Rgba([0, 0, 0, 0]));
    }
}

use image::imageops::FilterType;
use image::{RgbImage, Rgba, RgbaImage};

/// The common comparison canvas for two images: the maximum extent in each
/// dimension, so every pixel available from either image is represented.
pub fn canvas_size(left: &RgbImage, right: &RgbImage) -> (u32, u32) {
    (
        left.width().max(right.width()),
        left.height().max(right.height()),
    )
}

/// Uniformly scale `image` (aspect ratio preserved) to the largest size that
/// fits inside the canvas, then center it.
///
/// For a row canvas produced by [`canvas_size`], the scale is always `>= 1`:
/// comparison images are scaled up or left unchanged, never downscaled.
///
/// The returned image is RGBA8. Pixels inside the placed image are opaque and
/// keep their RGB values; pixels the image does not cover are fully
/// transparent. Upscaling uses bilinear (`Triangle`) filtering. Scaled
/// dimensions are rounded to the nearest pixel, and leftover canvas space is
/// split evenly with any extra pixel on the right/bottom.
pub fn place_image(image: &RgbImage, canvas_width: u32, canvas_height: u32) -> RgbaImage {
    let (width, height) = image.dimensions();

    assert!(width > 0 && height > 0, "cannot place an empty image");
    assert!(
        canvas_width > 0 && canvas_height > 0,
        "canvas must not be empty"
    );
    assert!(
        canvas_width >= width && canvas_height >= height,
        "comparison canvas ({canvas_width}x{canvas_height}) is smaller than the image ({width}x{height})"
    );

    let scale = f64::min(
        canvas_width as f64 / width as f64,
        canvas_height as f64 / height as f64,
    );

    let scaled_width = ((width as f64) * scale)
        .round()
        .clamp(1.0, canvas_width as f64) as u32;
    let scaled_height = ((height as f64) * scale)
        .round()
        .clamp(1.0, canvas_height as f64) as u32;

    let offset_x = (canvas_width - scaled_width) / 2;
    let offset_y = (canvas_height - scaled_height) / 2;

    let mut canvas = RgbaImage::from_pixel(canvas_width, canvas_height, Rgba([0, 0, 0, 0]));

    if (scaled_width, scaled_height) == (width, height) {
        for (x, y, pixel) in image.enumerate_pixels() {
            canvas.put_pixel(
                offset_x + x,
                offset_y + y,
                Rgba([pixel[0], pixel[1], pixel[2], 255]),
            );
        }
    } else {
        let resized =
            image::imageops::resize(image, scaled_width, scaled_height, FilterType::Triangle);
        for (x, y, pixel) in resized.enumerate_pixels() {
            canvas.put_pixel(
                offset_x + x,
                offset_y + y,
                Rgba([pixel[0], pixel[1], pixel[2], 255]),
            );
        }
    }

    canvas
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage, RgbaImage};

    fn solid(width: u32, height: u32, color: [u8; 3]) -> RgbImage {
        RgbImage::from_pixel(width, height, Rgb(color))
    }

    fn alpha(image: &RgbaImage, x: u32, y: u32) -> u8 {
        image.get_pixel(x, y)[3]
    }

    #[test]
    fn canvas_uses_the_maximum_in_each_dimension() {
        let left = solid(2, 5, [0, 0, 0]);
        let right = solid(7, 3, [0, 0, 0]);
        assert_eq!(canvas_size(&left, &right), (7, 5));
    }

    #[test]
    fn same_size_image_is_not_resampled() {
        let image = solid(2, 2, [10, 20, 30]);
        let placed = place_image(&image, 2, 2);

        assert_eq!(placed.dimensions(), (2, 2));
        for pixel in placed.pixels() {
            assert_eq!(pixel[3], 255);
            assert_eq!([pixel[0], pixel[1], pixel[2]], [10, 20, 30]);
        }
    }

    #[test]
    fn image_is_centered_and_not_upscaled_when_aspect_limits_it() {
        // 2x2 into a 4x2 canvas: height is already the limit, so scale = 1.
        let image = solid(2, 2, [255, 0, 0]);
        let placed = place_image(&image, 4, 2);

        // Placed at x = 1..=2, y = 0..=1.
        assert_eq!(alpha(&placed, 0, 0), 0);
        assert_eq!(alpha(&placed, 1, 0), 255);
        assert_eq!(alpha(&placed, 2, 1), 255);
        assert_eq!(alpha(&placed, 3, 0), 0);
        assert_eq!(*placed.get_pixel(1, 0), Rgba([255, 0, 0, 255]));
    }

    #[test]
    fn image_is_scaled_up_uniformly_and_centered() {
        // 2x2 into 6x3: scale = min(3, 1.5) = 1.5 -> 3x3 placed at x = 1..=3.
        let image = solid(2, 2, [0, 200, 0]);
        let placed = place_image(&image, 6, 3);

        assert_eq!(placed.dimensions(), (6, 3));
        for y in 0..3 {
            assert_eq!(alpha(&placed, 0, y), 0);
            for x in 1..=3 {
                assert_eq!(alpha(&placed, x, y), 255);
                assert_eq!(*placed.get_pixel(x, y), Rgba([0, 200, 0, 255]));
            }
            assert_eq!(alpha(&placed, 4, y), 0);
            assert_eq!(alpha(&placed, 5, y), 0);
        }
    }

    #[test]
    fn matching_aspect_ratio_fills_the_canvas() {
        let image = solid(2, 1, [7, 8, 9]);
        let placed = place_image(&image, 4, 2);

        assert_eq!(placed.dimensions(), (4, 2));
        for pixel in placed.pixels() {
            assert_eq!(pixel[3], 255);
            assert_eq!([pixel[0], pixel[1], pixel[2]], [7, 8, 9]);
        }
    }
}

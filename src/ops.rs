use image::RgbaImage;

/// One pixel of a delta image: signed per-channel values plus coverage alpha.
///
/// `alpha` is `255` where both placed images have a pixel and `0` where either
/// image has no matching pixel. Channels are meaningless when `alpha` is `0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeltaPixel {
    pub channels: [i16; 3],
    pub alpha: u8,
}

/// A complete signed delta image, with dimensions equal to the comparison
/// canvas and pixels in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeltaImage {
    width: u32,
    height: u32,
    pixels: Vec<DeltaPixel>,
}

#[allow(dead_code)] // accessors are used by tests and future consumers
impl DeltaImage {
    fn new(width: u32, height: u32, pixels: Vec<DeltaPixel>) -> Self {
        assert_eq!(
            pixels.len(),
            width as usize * height as usize,
            "delta buffer does not match its dimensions"
        );
        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn pixel(&self, x: u32, y: u32) -> DeltaPixel {
        self.pixels[y as usize * self.width as usize + x as usize]
    }
}

/// Compute `Left − Right` channel by channel over a shared canvas.
///
/// Both inputs must have the same dimensions. A pixel is covered only when
/// both inputs have a pixel at that position; otherwise the delta pixel is
/// fully transparent.
pub fn delta_between(left: &RgbaImage, right: &RgbaImage) -> DeltaImage {
    assert_eq!(
        left.dimensions(),
        right.dimensions(),
        "delta inputs must share the comparison canvas"
    );

    let (width, height) = left.dimensions();
    let pixels = left
        .pixels()
        .zip(right.pixels())
        .map(|(left, right)| {
            let covered = left[3] > 0 && right[3] > 0;
            if covered {
                DeltaPixel {
                    channels: [
                        i16::from(left[0]) - i16::from(right[0]),
                        i16::from(left[1]) - i16::from(right[1]),
                        i16::from(left[2]) - i16::from(right[2]),
                    ],
                    alpha: 255,
                }
            } else {
                DeltaPixel {
                    channels: [0, 0, 0],
                    alpha: 0,
                }
            }
        })
        .collect();

    DeltaImage::new(width, height, pixels)
}

/// Map a signed delta channel to display space with 128 as zero.
///
/// `display = clamp(128 + delta, 0, 255)`. Values outside `-128..=127` clip.
pub fn display_channel(delta: i16) -> u8 {
    (128 + i32::from(delta)).clamp(0, 255) as u8
}

/// Convert a signed delta into the RGBA8 image shown in the Delta cell.
///
/// Covered pixels use the 128-offset mapping and are opaque; uncovered pixels
/// stay fully transparent with zeroed RGB.
pub fn delta_to_display(delta: &DeltaImage) -> RgbaImage {
    let mut raw = vec![0u8; delta.width as usize * delta.height as usize * 4];

    for (index, pixel) in delta.pixels.iter().enumerate() {
        if pixel.alpha == 0 {
            continue;
        }
        let offset = index * 4;
        raw[offset] = display_channel(pixel.channels[0]);
        raw[offset + 1] = display_channel(pixel.channels[1]);
        raw[offset + 2] = display_channel(pixel.channels[2]);
        raw[offset + 3] = 255;
    }

    RgbaImage::from_raw(delta.width, delta.height, raw)
        .expect("display buffer must match the delta dimensions")
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn one_pixel(color: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(1, 1, Rgba(color))
    }

    #[test]
    fn subtracts_channels_independently_with_signs() {
        let left = one_pixel([10, 200, 50, 255]);
        let right = one_pixel([20, 100, 250, 255]);
        let delta = delta_between(&left, &right);
        let pixel = delta.pixel(0, 0);

        assert_eq!(pixel.channels, [-10, 100, -200]);
        assert_eq!(pixel.alpha, 255);
        assert_eq!(delta.dimensions(), (1, 1));
    }

    #[test]
    fn no_counterpart_means_transparent() {
        let opaque = one_pixel([50, 60, 70, 255]);
        let transparent = one_pixel([0, 0, 0, 0]);

        let from_right_transparent = delta_between(&opaque, &transparent);
        assert_eq!(from_right_transparent.pixel(0, 0).alpha, 0);
        assert_eq!(from_right_transparent.pixel(0, 0).channels, [0, 0, 0]);

        let from_left_transparent = delta_between(&transparent, &opaque);
        assert_eq!(from_left_transparent.pixel(0, 0).alpha, 0);

        let both = delta_between(&transparent, &transparent);
        assert_eq!(both.pixel(0, 0).alpha, 0);
    }

    #[test]
    fn display_mapping_is_centered_at_128_and_clips() {
        assert_eq!(display_channel(0), 128);
        assert_eq!(display_channel(1), 129);
        assert_eq!(display_channel(127), 255);
        assert_eq!(display_channel(128), 255);
        assert_eq!(display_channel(255), 255);
        assert_eq!(display_channel(-1), 127);
        assert_eq!(display_channel(-128), 0);
        assert_eq!(display_channel(-129), 0);
        assert_eq!(display_channel(-255), 0);
    }

    #[test]
    fn display_preserves_transparency_and_maps_rgb() {
        // Build a two-pixel delta directly: one covered, one uncovered.
        let pixels = vec![
            DeltaPixel {
                channels: [10, -10, 0],
                alpha: 255,
            },
            DeltaPixel {
                channels: [40, 40, 40],
                alpha: 0,
            },
        ];
        let delta = DeltaImage::new(2, 1, pixels);
        let display = delta_to_display(&delta);

        assert_eq!(*display.get_pixel(0, 0), Rgba([138, 118, 128, 255]));
        assert_eq!(*display.get_pixel(1, 0), Rgba([0, 0, 0, 0]));
    }
}

use std::fmt;
use std::path::Path;

use image::{DynamicImage, RgbImage};

/// Why an image file could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    Decode(String),
    Empty,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Decode(message) => write!(f, "{message}"),
            LoadError::Empty => write!(f, "the image has zero width or height"),
        }
    }
}

impl std::error::Error for LoadError {}

/// Decode an image file into an opaque 8-bit RGB image.
///
/// The file format is guessed from the file contents rather than only from the
/// file name. Source alpha and color profiles are ignored (see docs/design.md).
pub fn load_rgb_image(path: &Path) -> Result<RgbImage, LoadError> {
    let reader = image::ImageReader::open(path)
        .map_err(|err| LoadError::Decode(err.to_string()))?
        .with_guessed_format()
        .map_err(|err| LoadError::Decode(err.to_string()))?;
    let decoded = reader
        .decode()
        .map_err(|err| LoadError::Decode(err.to_string()))?;

    let rgb = match decoded {
        DynamicImage::ImageRgb8(image) => image,
        other => other.to_rgb8(),
    };

    if rgb.width() == 0 || rgb.height() == 0 {
        return Err(LoadError::Empty);
    }

    Ok(rgb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    #[test]
    fn loads_a_png_as_rgb8() {
        let path = std::env::temp_dir().join(format!(
            "delta-images-load-test-{}-{}.png",
            std::process::id(),
            line!(),
        ));
        let mut source = RgbImage::new(2, 2);
        source.put_pixel(0, 0, Rgb([1, 2, 3]));
        source.put_pixel(1, 0, Rgb([4, 5, 6]));
        source.put_pixel(0, 1, Rgb([7, 8, 9]));
        source.put_pixel(1, 1, Rgb([10, 11, 12]));
        source.save(&path).expect("save test image");

        let loaded = load_rgb_image(&path).expect("load test image");
        let _ = std::fs::remove_file(&path);

        assert_eq!(loaded.dimensions(), (2, 2));
        assert_eq!(*loaded.get_pixel(0, 0), Rgb([1, 2, 3]));
        assert_eq!(*loaded.get_pixel(1, 1), Rgb([10, 11, 12]));
    }

    #[test]
    fn rejects_non_image_files() {
        let path = std::env::temp_dir().join(format!(
            "delta-images-bad-test-{}-{}.png",
            std::process::id(),
            line!(),
        ));
        std::fs::write(&path, b"this is not an image").expect("write bad test file");

        let result = load_rgb_image(&path);
        let _ = std::fs::remove_file(&path);

        assert!(result.is_err());
    }
}

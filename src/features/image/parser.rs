use std::path::Path;

use crate::features::common::parser::traits::{ParseError, PreviewParser};
use crate::features::common::parser::types::ParsedContent;
use crate::features::image::types::{ImageFormat, ImageMetadata};

pub const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "ico"];

pub struct ImageParser;

impl PreviewParser for ImageParser {
    fn supported_extensions(&self) -> &[&str] {
        EXTENSIONS
    }

    fn capabilities(&self) -> kglance_core::ParserCapabilities {
        kglance_core::ParserCapabilities {
            is_slow: false,
            max_file_size: 500 * kglance_core::storage::limit::MB,
            allow_preload: true,
        }
    }

    fn parse(&self, path: &Path) -> Result<ParsedContent, ParseError> {
        let mmap = crate::core::MmapFile::open(path)
            .map_err(|e| ParseError::ParseFailed(e.to_string()))?;

        let (width, height) = image::ImageReader::new(std::io::Cursor::new(mmap.as_bytes()))
            .with_guessed_format()
            .map_err(|e| ParseError::ParseFailed(e.to_string()))?
            .into_dimensions()
            .map_err(|e| ParseError::ParseFailed(e.to_string()))?;

        let format = match path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .as_deref()
        {
            Some("png") => ImageFormat::Png,
            Some("jpg") | Some("jpeg") => ImageFormat::Jpeg,
            Some("webp") => ImageFormat::WebP,
            Some("gif") => ImageFormat::Gif,
            Some("bmp") => ImageFormat::Bmp,
            _ => ImageFormat::Png,
        };

        let exif = extract_exif_from_bytes(mmap.as_bytes());

        Ok(ParsedContent::Image {
            data: mmap.to_vec(),
            width,
            height,
            format,
            exif,
        })
    }
}

pub(crate) fn guess_format_label(bytes: &[u8]) -> Option<&'static str> {
    match image::guess_format(bytes).ok()? {
        image::ImageFormat::Png => Some("PNG"),
        image::ImageFormat::Jpeg => Some("JPEG"),
        image::ImageFormat::WebP => Some("WebP"),
        image::ImageFormat::Gif => Some("GIF"),
        image::ImageFormat::Bmp => Some("BMP"),
        image::ImageFormat::Ico => Some("ICO"),
        image::ImageFormat::Tiff => Some("TIFF"),
        image::ImageFormat::Avif => Some("AVIF"),
        _ => None,
    }
}

pub fn format_image_info(
    format_str: Option<&str>,
    width: u32,
    height: u32,
    bytes: &[u8],
    exif: Option<&ImageMetadata>,
) -> String {
    let mut lines = Vec::new();
    if let Some(fmt) = format_str {
        lines.push(format!("Format: {fmt}"));
    }
    if width > 0 && height > 0 {
        lines.push(format!("Dimensions: {width} × {height}"));

        // Calculate the reduced aspect ratio.
        let (mut a, mut b) = (width, height);
        while b != 0 {
            let remainder = a % b;
            a = b;
            b = remainder;
        }

        let ratio_w = width / a;
        let ratio_h = height / a;

        let ratio = if ratio_w <= 100 && ratio_h <= 100 {
            format!("{ratio_w}:{ratio_h}")
        } else {
            format!("{:.2}:1", width as f64 / height as f64)
        };

        lines.push(format!("Aspect ratio: {ratio}"));

        let megapixels = width as f64 * height as f64 / 1_000_000.0;
        lines.push(format!("Megapixels: {megapixels:.2} MP"));
    }
    lines.push(format!(
        "Size: {}",
        crate::core::utils::human_size(bytes.len() as u64)
    ));

    append_color_metadata(bytes, &mut lines);

    if let Some(exif_data) = exif {
        if let Some(ref title) = exif_data.title {
            lines.push(format!("Title: {title}"));
        }
        if let Some(ref author) = exif_data.author {
            lines.push(format!("Author: {author}"));
        }
        if let Some(ref software) = exif_data.software {
            lines.push(format!("Software: {software}"));
        }
        if let Some(ref date) = exif_data.creation_date {
            lines.push(format!("Created: {date}"));
        }
        if let Some(ref make) = exif_data.camera_make {
            lines.push(format!("Camera Make: {make}"));
        }
        if let Some(ref model) = exif_data.camera_model {
            lines.push(format!("Camera Model: {model}"));
        }
        if let Some(ref lens) = exif_data.lens_model {
            lines.push(format!("Lens: {lens}"));
        }
        if let Some(ref date) = exif_data.date_taken {
            lines.push(format!("Date Taken: {date}"));
        }
        if let Some(ref lat) = exif_data.gps_lat {
            lines.push(format!("GPS Lat: {lat}"));
        }
        if let Some(ref lon) = exif_data.gps_lon {
            lines.push(format!("GPS Lon: {lon}"));
        }
        if let Some(ref exp) = exif_data.exposure {
            lines.push(format!("Exposure: {exp}"));
        }
        if let Some(ref fnumb) = exif_data.f_number {
            lines.push(format!("F-Number: {fnumb}"));
        }
        if let Some(ref iso) = exif_data.iso {
            lines.push(format!("ISO: {iso}"));
        }
        if let Some(ref fl) = exif_data.focal_length {
            lines.push(format!("Focal Length: {fl}"));
        }
    }

    lines.join("\n")
}


/// Read color metadata without decoding the full pixel buffer.
fn append_color_metadata(bytes: &[u8], lines: &mut Vec<String>) {
    use image::{ColorType, ImageDecoder};

    let Ok(reader) = image::ImageReader::new(
        std::io::Cursor::new(bytes)
    ).with_guessed_format() else {
        return;
    };

    let Ok(mut decoder) = reader.into_decoder() else {
        return;
    };

    let color = decoder.color_type();

    let (mut mode, mut depth) = match color {
        ColorType::L8 => ("Grayscale", 8),
        ColorType::La8 => ("Grayscale + Alpha", 8),
        ColorType::Rgb8 => ("RGB", 8),
        ColorType::Rgba8 => ("RGBA", 8),
        ColorType::L16 => ("Grayscale", 16),
        ColorType::La16 => ("Grayscale + Alpha", 16),
        ColorType::Rgb16 => ("RGB", 16),
        ColorType::Rgba16 => ("RGBA", 16),
        ColorType::Rgb32F => ("RGB (float)", 32),
        ColorType::Rgba32F => ("RGBA (float)", 32),
        _ => ("Unknown", 0),
    };

    let mut bits_per_pixel = color.bits_per_pixel();

    // PNG IHDR preserves the original sample depth and color mode.
    if bytes.len() >= 33
        && bytes.starts_with(b"\\x89PNG\\r\\n\\x1a\\n")
        && &bytes[12..16] == b"IHDR"
    {
        let png_depth = bytes[24] as u16;
        let png_color = bytes[25];

        let png_mode = match png_color {
            0 => Some(("Grayscale", 1)),
            2 => Some(("RGB", 3)),
            3 => Some(("Indexed", 1)),
            4 => Some(("Grayscale + Alpha", 2)),
            6 => Some(("RGBA", 4)),
            _ => None,
        };

        if let Some((name, channels)) = png_mode {
            mode = name;
            depth = png_depth;
            bits_per_pixel = png_depth * channels;
        }
    }

    lines.push(format!("Color mode: {mode}"));

    if depth > 0 {
        if mode == "Indexed" {
            lines.push(format!("Color depth: {depth} bits/index"));
        } else {
            lines.push(format!("Color depth: {depth} bits/channel"));
        }
    }

    lines.push(format!("Bits per pixel: {bits_per_pixel}"));

    lines.push(format!(
        "Alpha channel (decoded): {}",
        if color.has_alpha() { "Yes" } else { "No" }
    ));

    match decoder.icc_profile() {
        Ok(Some(profile)) if !profile.is_empty() => {
            lines.push(format!(
                "Color profile: Embedded ICC ({})",
                crate::core::utils::human_size(profile.len() as u64)
            ));
        }
        Ok(_) => {
            lines.push("Color profile: No ICC reported".to_string());
        }
        Err(_) => {
            lines.push("Color profile: Unknown".to_string());
        }
    }
}

pub(crate) fn extract_exif_from_bytes(bytes: &[u8]) -> Option<Box<ImageMetadata>> {
    let exif_reader = exif::Reader::new();
    let mut cursor = std::io::Cursor::new(bytes);
    if let Ok(reader) = exif_reader.read_from_container(&mut cursor) {
        return Some(Box::new(exif_from_reader(&reader)));
    }
    // EXIF metadata is stored in the file header, typically within the
    // first 128 KiB. Limit the fallback buffer to avoid cloning the
    // entire image (which can be tens of megabytes for large files).
    const MAX_EXIF_HEADER: usize = 128 * 1024;
    let header = &bytes[..bytes.len().min(MAX_EXIF_HEADER)];
    if let Ok(reader) = exif_reader.read_raw(header.to_vec()) {
        return Some(Box::new(exif_from_reader(&reader)));
    }
    None
}

fn exif_from_reader(reader: &exif::Exif) -> ImageMetadata {
    let fmt_val = |tag: exif::Tag| {
        reader.get_field(tag, exif::In::PRIMARY).map(|f| {
            let s = f.value.display_as(f.tag).to_string();
            s.trim_matches('"').trim().to_string()
        })
    };

    let gps_val = |tag: exif::Tag| {
        reader.get_field(tag, exif::In::PRIMARY).and_then(|f| {
            let v = f.value.display_as(f.tag).to_string();
            let trimmed = v.trim_matches('"').trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        })
    };

    ImageMetadata {
        title: fmt_val(exif::Tag::ImageDescription),
        author: fmt_val(exif::Tag::Artist),
        software: fmt_val(exif::Tag::Software),
        creation_date: fmt_val(exif::Tag::DateTime),
        camera_make: fmt_val(exif::Tag::Make),
        camera_model: fmt_val(exif::Tag::Model),
        lens_model: fmt_val(exif::Tag::LensModel),
        date_taken: fmt_val(exif::Tag::DateTimeOriginal),
        gps_lat: gps_val(exif::Tag::GPSLatitude),
        gps_lon: gps_val(exif::Tag::GPSLongitude),
        exposure: fmt_val(exif::Tag::ExposureTime),
        f_number: fmt_val(exif::Tag::FNumber),
        iso: fmt_val(exif::Tag::PhotographicSensitivity).or_else(|| fmt_val(exif::Tag::ISOSpeed)),
        focal_length: fmt_val(exif::Tag::FocalLength),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_png() {
        let img = image::DynamicImage::new_rgba8(2, 2);
        let mut tmp = tempfile::Builder::new().suffix(".png").tempfile().unwrap();
        img.write_to(&mut tmp, image::ImageFormat::Png).unwrap();
        let parser = ImageParser;
        let result = parser.parse(tmp.path()).unwrap();
        match result {
            ParsedContent::Image {
                data,
                width,
                height,
                format,
                ..
            } => {
                assert_eq!(width, 2);
                assert_eq!(height, 2);
                assert!(matches!(format, ImageFormat::Png));

                // Assert that the generated data can be decoded back to an image correctly
                let decoded = image::load_from_memory(&data);
                assert!(
                    decoded.is_ok(),
                    "Parsed image data could not be decoded: {:?}",
                    decoded.err()
                );
            }
            _ => panic!("expected Image variant"),
        }
    }

    #[test]
    fn supports_common_image_extensions() {
        let parser = ImageParser;
        assert!(parser.is_supported(Path::new("photo.png")));
        assert!(parser.is_supported(Path::new("photo.jpg")));
        assert!(parser.is_supported(Path::new("photo.jpeg")));
        assert!(parser.is_supported(Path::new("photo.webp")));
        assert!(parser.is_supported(Path::new("photo.gif")));
        assert!(parser.is_supported(Path::new("photo.bmp")));
        assert!(!parser.is_supported(Path::new("file.txt")));
    }
}

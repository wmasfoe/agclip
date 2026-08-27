use std::{env, fs, path::{Path, PathBuf}};
use image::{ColorType, ImageFormat};
use tempfile::NamedTempFile;

use crate::errors::AgClipError;

pub struct ClipboardImage {
    pub file: NamedTempFile,
    pub size_bytes: u64,
    pub width: u32,
    pub height: u32,
}

pub fn read_clipboard_image() -> Result<ClipboardImage, AgClipError> {
    if env::var_os("AGCLIP_FAKE_CLIPBOARD_TEXT").is_some() {
        return Err(AgClipError::ClipboardNotImage);
    }

    if let Some(fake_path) = env::var_os("AGCLIP_FAKE_CLIPBOARD_IMAGE") {
        return materialize_png_from_file(PathBuf::from(fake_path));
    }

    let mut clipboard = arboard::Clipboard::new().map_err(|e| AgClipError::ClipboardUnavailable {
        message: e.to_string(),
    })?;

    // Try reading image directly from clipboard
    match clipboard.get_image() {
        Ok(image) => {
            let file = NamedTempFile::new().map_err(|source| AgClipError::ClipboardIo { source })?;
            let width = image.width as u32;
            let height = image.height as u32;
            let bytes = image.bytes.into_owned();

            image::save_buffer_with_format(
                file.path(),
                &bytes,
                width,
                height,
                ColorType::Rgba8,
                ImageFormat::Png,
            )
            .map_err(|source| AgClipError::ClipboardImageEncoding { source })?;

            let size_bytes = fs::metadata(file.path())
                .map_err(|source| AgClipError::ClipboardIo { source })?
                .len();

            Ok(ClipboardImage {
                file,
                size_bytes,
                width,
                height,
            })
        }
        Err(_) => {
            // Check if clipboard contains a file URL (e.g. copied a file in macOS Finder or Linux File Manager)
            if let Ok(text) = clipboard.get_text() {
                let trimmed = text.trim();
                let file_path = if let Some(path) = trimmed.strip_prefix("file://") {
                    PathBuf::from(path)
                } else if Path::new(trimmed).is_file() {
                    PathBuf::from(trimmed)
                } else {
                    return Err(AgClipError::ClipboardNotImage);
                };

                if is_image_file(&file_path) {
                    return materialize_png_from_file(file_path);
                }
            }
            Err(AgClipError::ClipboardNotImage)
        }
    }
}

pub fn write_clipboard_text(text: &str) -> Result<(), AgClipError> {
    if let Some(fake_path) = env::var_os("AGCLIP_FAKE_CLIPBOARD_WRITE_PATH") {
        fs::write(fake_path, text).map_err(|source| AgClipError::ClipboardIo { source })?;
        return Ok(());
    }

    let mut clipboard = arboard::Clipboard::new().map_err(|e| AgClipError::ClipboardUnavailable {
        message: e.to_string(),
    })?;
    clipboard
        .set_text(text.to_string())
        .map_err(|e| AgClipError::ClipboardUnavailable {
            message: e.to_string(),
        })
}

pub fn is_image_file(path: &Path) -> bool {
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        matches!(
            ext.to_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tiff" | "tif"
        )
    } else {
        false
    }
}

pub fn materialize_png_from_file(path: PathBuf) -> Result<ClipboardImage, AgClipError> {
    let file = NamedTempFile::new().map_err(|source| AgClipError::ClipboardIo { source })?;
    let img = image::open(&path).map_err(|source| AgClipError::ClipboardImageEncoding { source })?;
    let width = img.width();
    let height = img.height();

    img.save_with_format(file.path(), ImageFormat::Png)
        .map_err(|source| AgClipError::ClipboardImageEncoding { source })?;

    let size_bytes = fs::metadata(file.path())
        .map_err(|source| AgClipError::ClipboardIo { source })?
        .len();

    Ok(ClipboardImage {
        file,
        size_bytes,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};
    use tempfile::TempDir;

    #[test]
    fn test_materialize_png_from_file() {
        let temp_dir = TempDir::new().unwrap();
        let src = temp_dir.path().join("test.png");
        let buffer: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_fn(4, 4, |_, _| Rgba([255, 0, 0, 255]));
        buffer.save(&src).unwrap();

        let clip = materialize_png_from_file(src).unwrap();
        assert!(clip.size_bytes > 0);
        assert_eq!(clip.width, 4);
        assert_eq!(clip.height, 4);
    }
}

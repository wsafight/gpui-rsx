//! Deterministic visual regression comparison and baseline management.
//! Compares captured component screenshots under fixed platform/font/scale/window specs,
//! produces pixel-level diff images, and supports explicit human approval of baseline updates.
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VisualSpec {
    pub platform: String,
    pub font: String,
    pub scale_factor: f32,
    pub width: u32,
    pub height: u32,
    pub theme: String,
    pub state: String,
}

impl Default for VisualSpec {
    fn default() -> Self {
        Self {
            platform: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
            font: "system-ui".to_owned(),
            scale_factor: 2.0,
            width: 800,
            height: 600,
            theme: "dark".to_owned(),
            state: "default".to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    /// Row-major RGBA8 bytes (`width * height * 4`).
    pub data: Vec<u8>,
}

impl RgbaImage {
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, String> {
        let expected = (width as usize) * (height as usize) * 4;
        if data.len() != expected {
            return Err(format!(
                "invalid RGBA buffer length {}: expected {expected} for {width}x{height}",
                data.len()
            ));
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    pub fn solid(width: u32, height: u32, rgba: [u8; 4]) -> Self {
        let mut data = Vec::with_capacity((width as usize) * (height as usize) * 4);
        for _ in 0..(width as usize) * (height as usize) {
            data.extend_from_slice(&rgba);
        }
        Self {
            width,
            height,
            data,
        }
    }

    /// Reads a binary PPM (P6) image into RGBA8.
    pub fn decode_ppm(bytes: &[u8]) -> Result<Self, String> {
        let mut idx = 0;
        let mut tokens = Vec::with_capacity(4);
        while tokens.len() < 4 && idx < bytes.len() {
            while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
                idx += 1;
            }
            if idx < bytes.len() && bytes[idx] == b'#' {
                while idx < bytes.len() && bytes[idx] != b'\n' {
                    idx += 1;
                }
                continue;
            }
            let start = idx;
            while idx < bytes.len() && !bytes[idx].is_ascii_whitespace() {
                idx += 1;
            }
            if start < idx {
                tokens.push(std::str::from_utf8(&bytes[start..idx]).map_err(|e| e.to_string())?);
            }
        }
        if tokens.len() < 4 || tokens[0] != "P6" {
            return Err("expected binary PPM (P6) header".into());
        }
        let width: u32 = tokens[1].parse().map_err(|_| "invalid PPM width")?;
        let height: u32 = tokens[2].parse().map_err(|_| "invalid PPM height")?;
        let maxval: u32 = tokens[3].parse().map_err(|_| "invalid PPM maxval")?;
        if maxval != 255 {
            return Err(format!("unsupported PPM maxval {maxval}; expected 255"));
        }
        // Skip the single whitespace byte after maxval.
        if idx >= bytes.len() || !bytes[idx].is_ascii_whitespace() {
            return Err("missing separator after PPM header".into());
        }
        idx += 1;
        let pixel_count = (width as usize) * (height as usize);
        let rgb = bytes
            .get(idx..idx + pixel_count * 3)
            .ok_or("truncated PPM pixel payload")?;
        let mut data = Vec::with_capacity(pixel_count * 4);
        for chunk in rgb.as_chunks::<3>().0 {
            data.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// Encodes as binary PPM (P6).
    pub fn encode_ppm(&self) -> Vec<u8> {
        let header = format!("P6\n{} {}\n255\n", self.width, self.height);
        let mut out =
            Vec::with_capacity(header.len() + (self.width as usize) * (self.height as usize) * 3);
        out.extend_from_slice(header.as_bytes());
        for px in self.data.as_chunks::<4>().0 {
            out.extend_from_slice(&px[..3]);
        }
        out
    }

    /// Encodes as a valid RGBA PNG using uncompressed deflate blocks (zero dependencies).
    pub fn encode_png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        let mut ihdr = Vec::with_capacity(13);
        ihdr.extend_from_slice(&self.width.to_be_bytes());
        ihdr.extend_from_slice(&self.height.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
        write_png_chunk(&mut out, b"IHDR", &ihdr);

        let row_bytes = (self.width as usize) * 4;
        let mut raw = Vec::with_capacity((row_bytes + 1) * (self.height as usize));
        for row in self.data.chunks_exact(row_bytes) {
            raw.push(0); // filter type None
            raw.extend_from_slice(row);
        }
        let zlib = zlib_stored(&raw);
        write_png_chunk(&mut out, b"IDAT", &zlib);
        write_png_chunk(&mut out, b"IEND", &[]);
        out
    }

    pub fn read_file(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if bytes.starts_with(b"P6") {
            Self::decode_ppm(&bytes)
        } else {
            Err(format!(
                "{}: unsupported image format (expected binary PPM P6)",
                path.display()
            ))
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VisualDiffReport {
    pub matched: bool,
    pub width: u32,
    pub height: u32,
    pub diff_pixels: usize,
    pub total_pixels: usize,
    pub diff_ratio: f64,
    pub max_channel_delta: u8,
    pub dimension_mismatch: Option<String>,
}

/// Compares `baseline` against `actual` with per-channel `tolerance` (0 = exact match).
/// Returns the diff summary and a visual diff RGBA image (magenta highlights on changed pixels).
pub fn compare_images(
    baseline: &RgbaImage,
    actual: &RgbaImage,
    tolerance: u8,
) -> (VisualDiffReport, RgbaImage) {
    if baseline.width != actual.width || baseline.height != actual.height {
        let msg = format!(
            "dimension mismatch: baseline {}x{} vs actual {}x{}",
            baseline.width, baseline.height, actual.width, actual.height
        );
        let diff_img = RgbaImage::solid(
            actual.width.max(1),
            actual.height.max(1),
            [255, 0, 127, 255],
        );
        let total = (actual.width as usize) * (actual.height as usize);
        return (
            VisualDiffReport {
                matched: false,
                width: actual.width,
                height: actual.height,
                diff_pixels: total,
                total_pixels: total,
                diff_ratio: 1.0,
                max_channel_delta: 255,
                dimension_mismatch: Some(msg),
            },
            diff_img,
        );
    }

    let total_pixels = (baseline.width as usize) * (baseline.height as usize);
    let mut diff_pixels = 0usize;
    let mut max_delta = 0u8;
    let mut diff_data = Vec::with_capacity(baseline.data.len());

    for (b, a) in baseline
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .zip(actual.data.as_chunks::<4>().0)
    {
        let d = b[0]
            .abs_diff(a[0])
            .max(b[1].abs_diff(a[1]))
            .max(b[2].abs_diff(a[2]))
            .max(b[3].abs_diff(a[3]));
        if d > max_delta {
            max_delta = d;
        }
        if d > tolerance {
            diff_pixels += 1;
            diff_data.extend_from_slice(&[255, 0, 127, 255]);
        } else {
            // Dimmed grayscale context for unchanged pixels.
            let luma = ((a[0] as u16 * 30 + a[1] as u16 * 59 + a[2] as u16 * 11) / 100) as u8;
            let dimmed = luma / 2 + 32;
            diff_data.extend_from_slice(&[dimmed, dimmed, dimmed, 255]);
        }
    }
    let diff_ratio = if total_pixels == 0 {
        0.0
    } else {
        diff_pixels as f64 / total_pixels as f64
    };
    (
        VisualDiffReport {
            matched: diff_pixels == 0,
            width: baseline.width,
            height: baseline.height,
            diff_pixels,
            total_pixels,
            diff_ratio,
            max_channel_delta: max_delta,
            dimension_mismatch: None,
        },
        RgbaImage {
            width: baseline.width,
            height: baseline.height,
            data: diff_data,
        },
    )
}

fn write_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(payload);
    let mut crc = crc32_update(0xffff_ffff, kind);
    crc = crc32_update(crc, payload);
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}

fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + (raw.len() / 65535 + 1) * 5 + 6);
    out.push(0x78);
    out.push(0x01);
    let mut offset = 0;
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    while offset < raw.len() || offset == 0 {
        let remaining = raw.len().saturating_sub(offset);
        let chunk_len = remaining.min(65535);
        let is_final = offset + chunk_len >= raw.len();
        out.push(u8::from(is_final));
        let len = chunk_len as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        let slice = &raw[offset..offset + chunk_len];
        out.extend_from_slice(slice);
        for &b in slice {
            s1 = (s1 + b as u32) % 65521;
            s2 = (s2 + s1) % 65521;
        }
        offset += chunk_len;
        if is_final {
            break;
        }
    }
    let adler = (s2 << 16) | s1;
    out.extend_from_slice(&adler.to_be_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ppm_roundtrip_and_png_encoding_succeed() {
        let img = RgbaImage::solid(4, 3, [0x12, 0x34, 0x56, 0xff]);
        let ppm = img.encode_ppm();
        let decoded = RgbaImage::decode_ppm(&ppm).unwrap();
        assert_eq!(decoded, img);
        let png = img.encode_png();
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(png.ends_with(b"IEND\xaeB`\x82"));
    }

    #[test]
    fn compare_images_detects_color_changes_tolerance_and_dimensions() {
        let base = RgbaImage::solid(4, 4, [10, 20, 30, 255]);
        let mut changed = base.clone();
        changed.data[0] = 200;
        let (report, diff) = compare_images(&base, &changed, 0);
        assert!(!report.matched);
        assert_eq!(report.diff_pixels, 1);
        assert_eq!(report.max_channel_delta, 190);
        assert_eq!(&diff.data[0..4], &[255, 0, 127, 255]);

        // Within tolerance matches cleanly.
        let mut slight = base.clone();
        slight.data[0] = 12;
        let (ok_report, _) = compare_images(&base, &slight, 2);
        assert!(ok_report.matched);

        // Dimension mismatch fails cleanly.
        let other_size = RgbaImage::solid(2, 2, [10, 20, 30, 255]);
        let (mismatch, _) = compare_images(&base, &other_size, 0);
        assert!(!mismatch.matched);
        assert!(mismatch.dimension_mismatch.is_some());
    }
}

//! The inspected link owns the frame sources. The window supplies only cut times.
use crate::gallery::{PhotoAsset, fetch_image_bytes_limited, matching_image};
use base64::{Engine, engine::general_purpose::STANDARD};
use qdlp_core::{
    input::web_url,
    media::TrimRange,
    processing::{Storyboard, slideshow_image_input_options},
};
use serde::Serialize;
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const MAX_SHEET_BYTES: usize = 4_000_000;
const MAX_SHEET_PIXELS: u32 = 24_000_000;
const MAX_FRAME_BYTES: u64 = 512_000;

fn unavailable() -> io::Error {
    io::Error::other("trim_frame_unavailable")
}

pub struct TrimStoryboard {
    address: String,
    proxy: Option<String>,
    duration: i32,
    storyboard: Storyboard,
}

struct FramePoint {
    time: i32,
    fragment: usize,
    column: u32,
    row: u32,
}

#[derive(Serialize)]
pub struct TrimFrame {
    time: String,
    image: String,
}

impl TrimStoryboard {
    pub fn new(
        address: &str,
        proxy: Option<&str>,
        duration: i32,
        value: serde_json::Value,
    ) -> Option<Self> {
        let address = web_url(address)?;
        let storyboard: Storyboard = serde_json::from_value(value).ok()?;
        let pixels = storyboard
            .width
            .checked_mul(storyboard.height)?
            .checked_mul(storyboard.columns)?
            .checked_mul(storyboard.rows)?;
        if duration <= 1 || pixels == 0 || pixels > MAX_SHEET_PIXELS {
            return None;
        }
        storyboard.locate(0., duration as u32)?;
        Some(Self {
            address,
            proxy: proxy.map(str::to_owned),
            duration,
            storyboard,
        })
    }

    fn cuts(&self, start: &str, end: &str) -> io::Result<[FramePoint; 2]> {
        if start.len() > 24 || end.len() > 24 {
            return Err(io::Error::other("invalid_trim_range"));
        }
        // A whole-file range is valid and still has useful endpoint frames.
        let range = TrimRange::from_times(start, end, self.duration)
            .map_err(io::Error::other)?
            .unwrap_or(TrimRange {
                start: 0,
                end: self.duration,
            });
        let locate = |time| -> io::Result<FramePoint> {
            let (fragment, column, row) = self
                .storyboard
                .locate(f64::from(time), self.duration as u32)
                .ok_or_else(unavailable)?;
            Ok(FramePoint {
                time,
                fragment,
                column,
                row,
            })
        };
        Ok([locate(range.start)?, locate(range.end)?])
    }

    async fn sheet(&self, index: usize, directory: &Path) -> io::Result<PathBuf> {
        let fragment = self
            .storyboard
            .fragments
            .get(index)
            .ok_or_else(unavailable)?;
        let url = url::Url::parse(&fragment.url).map_err(|_| unavailable())?;
        if url.scheme() != "https" {
            return Err(unavailable());
        }
        let name = format!("sheet-{index}");
        let asset =
            PhotoAsset::new(&self.address, &fragment.url, &name, "jpg").ok_or_else(unavailable)?;
        let data = fetch_image_bytes_limited(
            &self.address,
            &asset,
            self.proxy.as_deref(),
            MAX_SHEET_BYTES,
            Duration::from_secs(15),
            None,
        )
        .await
        .map_err(|_| unavailable())?;
        save_sheet(directory, &asset.filename, &data)
    }

    pub(crate) async fn render(
        &self,
        start: &str,
        end: &str,
        ffmpeg: &Path,
        ffprobe: &Path,
        scratch: &crate::scratch::ScratchPool,
    ) -> io::Result<Vec<TrimFrame>> {
        let points = self.cuts(start, end)?;
        let directory = scratch.create()?;
        let mut sheets = HashMap::new();
        let mut frames = Vec::with_capacity(points.len());
        for (index, point) in points.into_iter().enumerate() {
            let sheet = match sheets.entry(point.fragment) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let sheet = self.sheet(point.fragment, directory.path()).await?;
                    let (width, height) = crate::conversion::photo_dimensions(
                        ffprobe,
                        sheet.to_str().ok_or_else(unavailable)?,
                        directory.path(),
                    )
                    .await
                    .map_err(|_| unavailable())?;
                    entry.insert((sheet, width, height))
                }
            };
            let (path, width, height) = sheet;
            if (point.column + 1) * self.storyboard.width > *width
                || (point.row + 1) * self.storyboard.height > *height
            {
                return Err(unavailable());
            }
            let image = crop_frame(
                ffmpeg,
                directory.path(),
                path,
                index,
                &self.storyboard,
                &point,
            )
            .await
            .map_err(|_| unavailable())?;
            frames.push(TrimFrame {
                time: TrimRange::format_time(point.time),
                image,
            });
        }
        directory
            .finish()
            .map_err(|_| io::Error::other("probe_cleanup_failed"))?;
        Ok(frames)
    }
}

fn save_sheet(directory: &Path, advertised_name: &str, data: &[u8]) -> io::Result<PathBuf> {
    // A storyboard CDN can serve WebP at a URL ending in .jpg.
    let extension = ["png", "webp", "jpg"]
        .into_iter()
        .find(|extension| matching_image(extension, data))
        .ok_or_else(unavailable)?;
    let path = directory.join(advertised_name).with_extension(extension);
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?
        .write_all(data)?;
    Ok(path)
}

async fn crop_frame(
    ffmpeg: &Path,
    work: &Path,
    sheet: &Path,
    index: usize,
    storyboard: &Storyboard,
    point: &FramePoint,
) -> io::Result<String> {
    let x = point.column * storyboard.width;
    let y = point.row * storyboard.height;
    let filter = format!(
        "crop={}:{}:{x}:{y}:exact=1,scale=384:216:force_original_aspect_ratio=decrease",
        storyboard.width, storyboard.height
    );
    let output = work.join(format!("frame-{index}.png"));
    let mut args = ["-nostdin", "-v", "error", "-n", "-max_pixels"]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    args.push(MAX_SHEET_PIXELS.to_string());
    args.extend(slideshow_image_input_options());
    args.extend([
        "-i".into(),
        sheet.to_str().ok_or_else(unavailable)?.into(),
        "-vf".into(),
        filter,
        "-frames:v".into(),
        "1".into(),
        "-threads".into(),
        "1".into(),
        output.to_str().ok_or_else(unavailable)?.into(),
    ]);
    let (status, _) =
        crate::capture::metadata(ffmpeg, &args, work, Duration::from_secs(8), |_| {}).await?;
    if !status.success() {
        return Err(unavailable());
    }
    let mut bytes = Vec::new();
    File::open(output)?
        .take(MAX_FRAME_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || bytes.len() as u64 > MAX_FRAME_BYTES {
        return Err(unavailable());
    }
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn trim_sheet_uses_the_actual_image_format_and_rejects_non_images() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data");
        let directory = crate::storage::temporary(&root, "trim-sheet-type");
        std::fs::create_dir_all(&directory).unwrap();
        let webp = b"RIFF\x22\x00\x00\x00WEBPVP8 ";
        let sheet = save_sheet(&directory, "sheet-0.jpg", webp).unwrap();
        assert_eq!(sheet.extension().unwrap(), "webp");
        assert_eq!(std::fs::read(&sheet).unwrap(), webp);
        assert!(save_sheet(&directory, "sheet-1.jpg", b"<html>not an image</html>").is_err());
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 1);
    }

    #[test]
    fn trim_preview_resolves_the_selected_times_from_the_inspected_video() {
        let sheet = json!({
            "width": 160, "height": 90, "columns": 2, "rows": 2,
            "fragments": [
                {"url":"https://media.example.test/first.jpg", "duration":4.0},
                {"url":"https://media.example.test/second.jpg", "duration":4.0}
            ]
        });
        let preview = TrimStoryboard::new("https://example.test/video", None, 8, sheet).unwrap();
        let [start, end] = preview.cuts("0:01", "0:08").unwrap();
        assert_eq!((start.fragment, start.column, start.row), (0, 1, 0));
        assert_eq!((end.fragment, end.column, end.row), (1, 1, 1));
        assert!(preview.cuts("2", "1").is_err());
        assert!(preview.cuts("0", "9").is_err());
    }

    #[cfg(windows)]
    #[tokio::test]
    #[ignore = "uses the project's verified FFmpeg binary on generated frames"]
    async fn trim_preview_crops_the_expected_cells_with_the_packaged_engine() {
        use std::process::Command;

        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
        let ffmpeg = crate::engines::VerifiedBinary::open(
            &root.join("app/src-tauri/resources/engines/ffmpeg.exe"),
            manifest["ffmpeg.exe"]["sha256"].as_str().unwrap(),
        )
        .unwrap();
        let fixture = crate::storage::temporary(&root.join("test-data"), "trim-frames");
        let scratch = crate::scratch::ScratchPool::open(fixture.clone()).unwrap();
        let directory = scratch.create().unwrap();
        let sheet = directory.path().join("sheet.png");
        let result = Command::new(ffmpeg.path())
            .args([
                "-nostdin",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=c=red:s=96x64:d=0.04,drawbox=x=48:y=0:w=48:h=32:color=blue:t=fill",
                "-frames:v",
                "1",
                "-threads",
                "1",
            ])
            .arg(&sheet)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let storyboard = Storyboard {
            width: 48,
            height: 32,
            columns: 2,
            rows: 2,
            fragments: vec![],
        };
        for (column, dominant) in [(0, 0), (1, 2)] {
            let point = FramePoint {
                time: 0,
                fragment: 0,
                column,
                row: 0,
            };
            let image = crop_frame(
                ffmpeg.path(),
                directory.path(),
                &sheet,
                column as usize,
                &storyboard,
                &point,
            )
            .await
            .unwrap();
            let encoded = image.strip_prefix("data:image/png;base64,").unwrap();
            let frame = STANDARD.decode(encoded).unwrap();
            assert_eq!(
                frame,
                std::fs::read(directory.path().join(format!("frame-{column}.png"))).unwrap()
            );
            let pixel = Command::new(ffmpeg.path())
                .args(["-nostdin", "-v", "error", "-i"])
                .arg(directory.path().join(format!("frame-{column}.png")))
                .args([
                    "-vf",
                    "scale=1:1",
                    "-pix_fmt",
                    "rgb24",
                    "-f",
                    "rawvideo",
                    "-threads",
                    "1",
                    "pipe:1",
                ])
                .output()
                .unwrap();
            assert!(
                pixel.status.success(),
                "{}",
                String::from_utf8_lossy(&pixel.stderr)
            );
            assert_eq!(pixel.stdout.len(), 3);
            assert!(pixel.stdout[dominant] > 180, "{:?}", pixel.stdout);
        }
        directory.finish().unwrap();
        assert_eq!(std::fs::read_dir(fixture).unwrap().count(), 0);
    }
}

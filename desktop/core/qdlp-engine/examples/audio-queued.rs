//! Eleven real audio presets, restricted to a fresh local fixture and loopback source.
use qdlp_core::{
    media::{Kind, Quality, TrimRange},
    selection::audio_options,
};
use qdlp_engine::{
    engines::VerifiedBinary,
    queue::{Queue, State},
};
use std::{collections::HashMap, io, path::PathBuf, time::Duration};

#[tokio::main]
async fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !(args.len() == 3
        || (args.len() == 5 && args[3] == "proxy")
        || (args.len() == 4
            && (args[3] == "trim"
                || args[3] == "music"
                || args[3] == "music-defaults"
                || args[3] == "video-options"
                || args[3] == "group"
                || args[3] == "parallel"
                || args[3] == "playlist"
                || args[3] == "speed"
                || args[3] == "speed-unlimited"
                || args[3] == "filename")))
    {
        return Err(io::Error::other(
            "expected engine directory, fresh fixture directory and loopback URL",
        ));
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-data")
        .canonicalize()?;
    let data = PathBuf::from(&args[1]).canonicalize()?;
    if data == root || !data.starts_with(&root) || data.join("state").exists() {
        return Err(io::Error::other("fresh fixture directory required"));
    }
    let address = args[2]
        .to_str()
        .ok_or_else(|| io::Error::other("invalid fixture URL"))?;
    let music = args.get(3).is_some_and(|value| value == "music");
    let music_defaults = args.get(3).is_some_and(|value| value == "music-defaults");
    let filename = args.get(3).is_some_and(|value| value == "filename");
    let parallel = args.get(3).is_some_and(|value| value == "parallel");
    let group = parallel || args.get(3).is_some_and(|value| value == "group");
    let group_size = if parallel { 5 } else { 3 };
    let proxy_mode = args.get(3).is_some_and(|value| value == "proxy");
    let fixture_proxy = if proxy_mode {
        let proxy = args[4]
            .to_str()
            .ok_or_else(|| io::Error::other("invalid fixture proxy"))?;
        let port = proxy
            .strip_prefix("http://127.0.0.1:")
            .and_then(|p| p.strip_suffix('/'))
            .and_then(|p| p.parse::<u16>().ok());
        if !port.is_some_and(|p| p > 0) {
            return Err(io::Error::other("loopback fixture proxy required"));
        }
        Some(proxy)
    } else {
        None
    };
    let speed = args
        .get(3)
        .is_some_and(|value| value == "speed" || value == "speed-unlimited");
    let playlist_mode = args.get(3).is_some_and(|value| value == "playlist");
    let video_options = args.get(3).is_some_and(|value| value == "video-options");
    let port = address
        .strip_prefix("http://127.0.0.1:")
        .and_then(|value| {
            value.strip_suffix(if music || music_defaults || video_options {
                "/page.html"
            } else {
                "/original.mp4"
            })
        })
        .and_then(|value| value.parse::<u16>().ok());
    if !port.is_some_and(|port| port > 0) {
        return Err(io::Error::other("loopback fixture source required"));
    }
    let spec: serde_json::Value =
        serde_json::from_str(include_str!("../../../spec/engines.json")).unwrap();
    let engines = PathBuf::from(&args[0]);
    let names = [
        "yt-dlp.exe",
        "ffmpeg.exe",
        "ffprobe.exe",
        "gallery-dl.exe",
        "qjs.exe",
    ];
    let binaries = names
        .iter()
        .map(|name| {
            VerifiedBinary::open(&engines.join(name), spec[name]["sha256"].as_str().unwrap())
        })
        .collect::<io::Result<Vec<_>>>()?;
    let playlist_address = address.replace("/original.mp4", "/list.html");
    let probe = if video_options || playlist_mode || proxy_mode {
        Some(
            qdlp_engine::probe::ProbeService::open(binaries[0].path().into(), data.join("probe"))?
                .inspect_with_proxy(
                    if playlist_mode {
                        &playlist_address
                    } else {
                        address
                    },
                    if playlist_mode {
                        qdlp_engine::probe::ProbeMode::Playlist
                    } else {
                        qdlp_engine::probe::ProbeMode::Single
                    },
                    fixture_proxy,
                )
                .await?,
        )
    } else {
        None
    };
    let open = || {
        Queue::open(
            data.join("state"),
            data.join("outputs"),
            binaries[0].path().into(),
            group_size,
        )
    };
    let chapter_address = address.replace("/page.html", "/chapters.html");
    let chapter_probe = if video_options {
        Some(
            qdlp_engine::probe::ProbeService::open(
                binaries[0].path().into(),
                data.join("chapter-probe"),
            )?
            .inspect(&chapter_address, qdlp_engine::probe::ProbeMode::Single)
            .await?,
        )
    } else {
        None
    };
    let queue = open()?;
    let mut events = queue.subscribe();
    let mut ids = Vec::new();
    let mut states: HashMap<String, Vec<String>> = HashMap::new();
    let choices: Vec<_> = if music {
        vec![
            (
                Quality {
                    kind: Kind::Audio,
                    audio_format: "mp3".into(),
                    audio_bitrate: 192,
                    ..Default::default()
                },
                None,
            ),
            (Quality::default(), None),
        ]
    } else if speed || proxy_mode {
        vec![(Quality::default(), None)]
    } else if music_defaults {
        vec![(
            Quality {
                kind: Kind::Audio,
                ..Default::default()
            },
            None,
        )]
    } else if args.len() == 4 {
        vec![
            (Quality::default(), Some(TrimRange { start: 2, end: 5 })),
            (
                Quality {
                    kind: Kind::Audio,
                    audio_format: "mp3".into(),
                    audio_bitrate: 192,
                    ..Default::default()
                },
                Some(TrimRange { start: 2, end: 5 }),
            ),
        ]
    } else {
        audio_options()
            .into_iter()
            .map(|option| {
                (
                    Quality {
                        kind: Kind::Audio,
                        audio_format: option.format.into(),
                        audio_bitrate: option.bitrate,
                        ..Default::default()
                    },
                    None,
                )
            })
            .collect()
    };
    let mut choices = if video_options || group || playlist_mode {
        vec![(Quality::default(), None); group_size]
    } else {
        choices
    };
    if filename {
        choices.push((Quality::default(), Some(TrimRange { start: 2, end: 5 })));
    }
    let expected_count = choices.len();
    let mut grouped = Vec::new();
    for (index, (quality, trim)) in choices.into_iter().enumerate() {
        let processing = if video_options {
            qdlp_core::options::DownloadOptions {
                subtitles: (index < 2).then(|| qdlp_core::options::SubtitleChoice {
                    codes: vec!["es".into(), "en".into()],
                    mode: if index == 0 { "inside" } else { "mkv" }.into(),
                    include_auto: false,
                }),
                embed_chapters: index == 2,
                ..Default::default()
            }
        } else if proxy_mode {
            qdlp_core::settings::Settings::default()
                .updated(&serde_json::json!({"win_proxy":fixture_proxy}))
                .map_err(io::Error::other)?
                .processing_defaults(&quality)
        } else if speed {
            qdlp_core::settings::Settings::default()
                .updated(&serde_json::json!({"win_speed_kib":if args[3] == "speed" {64} else {0}}))
                .map_err(io::Error::other)?
                .processing_defaults(&quality)
        } else if music_defaults {
            qdlp_core::settings::Settings::default().processing_defaults(&quality)
        } else if filename && index != 1 {
            qdlp_core::settings::Settings::default()
                .updated(
                    &serde_json::json!({"advanced":true,"name_template":"..Preview(exec)s{title}"}),
                )
                .map_err(io::Error::other)?
                .processing_for_download(&quality, Some(Default::default()))
        } else {
            qdlp_core::options::DownloadOptions {
                cover: music,
                music_tags: music && quality.kind == Kind::Audio,
                filename: filename.then(|| "../Preview\\%(exec)s{title}".to_owned()),
                ..Default::default()
            }
        };
        let source = if video_options && index == 2 {
            &chapter_address
        } else {
            address
        };
        if playlist_mode {
            let list = probe
                .as_ref()
                .and_then(|probe| probe.playlist.as_ref())
                .ok_or_else(|| io::Error::other("fixture playlist missing"))?;
            let entry = list
                .entries
                .get(index)
                .ok_or_else(|| io::Error::other("fixture playlist missing entry"))?;
            grouped.push(qdlp_engine::queue::GroupEntry {
                url: entry.url.clone(),
                title: entry.title.clone(),
                quality,
                processing: Default::default(),
            });
        } else if group {
            grouped.push(qdlp_engine::queue::GroupEntry {
                url: format!("{source}?item={index}"),
                title: format!("Synthetic entry {}", index + 1),
                quality,
                processing: qdlp_core::options::DownloadOptions::default(),
            });
        } else {
            ids.push(queue.enqueue_configured(source, quality, trim, processing)?);
        }
    }
    if group || playlist_mode {
        let accepted = queue.enqueue_group(grouped, "Synthetic group".into())?;
        if accepted.warning.is_some() {
            return Err(io::Error::other("group fixture did not start"));
        }
        ids = accepted.ids;
    }
    let result = tokio::time::timeout(Duration::from_secs(180), async {
        while !ids.iter().all(|id| {
            queue
                .items()
                .iter()
                .any(|row| &row.id == id && matches!(row.state, State::Done | State::Failed))
        }) {
            let event = events.recv().await.map_err(io::Error::other)?;
            states.entry(event.item.id).or_default().push(
                serde_json::to_value(event.item.state)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .into(),
            );
        }
        Ok::<_, io::Error>(())
    })
    .await;
    queue.shutdown_checked().await?;
    result.map_err(io::Error::other)??;
    let rows = queue.items();
    for row in &rows {
        if row.state != State::Done {
            return Err(io::Error::other(
                row.message
                    .clone()
                    .unwrap_or_else(|| "audio fixture failed".into()),
            ));
        }
        if !row
            .output
            .as_ref()
            .is_some_and(|output| output.strong_matches().unwrap_or(false))
        {
            return Err(io::Error::other("output identity mismatch"));
        }
    }
    drop(queue);
    let reopened = open()?;
    if reopened.items().len() != expected_count
        || reopened.items().iter().any(|row| row.state != State::Done)
    {
        return Err(io::Error::other("audio history did not reopen"));
    }
    println!(
        "{}",
        serde_json::json!({"rows":rows,"states":states,"historyReopened":true,"probe":probe,"chapterProbe":chapter_probe})
    );
    Ok(())
}

//! The packaged yt-dlp and FFmpeg, started the way the queue starts a phone download, against
//! loopback fixtures. "media.test" resolves to an invented public address that is dialled to the
//! fixture; the "canary" is a local port the engines must never reach.
use super::*;
use crate::process::ManagedProcess;
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicUsize,
};

type Pages = Arc<HashMap<String, Page>>;

enum Page {
    File(Vec<u8>),
    Redirect(String),
}

/// Minimal origin with byte ranges, one request per connection.
async fn serve_pages(pages: Pages) -> (SocketAddr, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let pages = pages.clone();
            tokio::spawn(async move {
                let Ok((head, _)) = read_head(&mut socket, Vec::new(), MAX_REQUEST_HEAD).await
                else {
                    return;
                };
                let head = parse_request(&head).unwrap();
                let (status, extra, body) = match pages.get(&head.target) {
                    None => ("404 Not Found".into(), String::new(), Vec::new()),
                    Some(Page::Redirect(to)) => (
                        "302 Found".into(),
                        format!("Location: {to}\r\n"),
                        Vec::new(),
                    ),
                    Some(Page::File(bytes)) => {
                        let kind = if head.target.ends_with(".m3u8") {
                            "application/vnd.apple.mpegurl"
                        } else if head.target.ends_with(".ts") {
                            "video/mp2t"
                        } else {
                            "video/mp4"
                        };
                        let range = head
                            .values("range")
                            .next()
                            .and_then(|value| std::str::from_utf8(value).ok())
                            .and_then(|value| value.strip_prefix("bytes="))
                            .and_then(|value| value.split_once('-'))
                            .and_then(|(start, end)| {
                                let start: usize = start.parse().ok()?;
                                let end = end.parse().unwrap_or(bytes.len().saturating_sub(1));
                                (start <= end && start < bytes.len())
                                    .then(|| (start, end.min(bytes.len() - 1)))
                            });
                        match range {
                            Some((start, end)) => (
                                "206 Partial Content".into(),
                                format!(
                                    "Content-Type: {kind}\r\nContent-Range: bytes {start}-{end}/{}\r\n",
                                    bytes.len()
                                ),
                                bytes[start..=end].to_vec(),
                            ),
                            None => (
                                String::from("200 OK"),
                                format!("Content-Type: {kind}\r\nAccept-Ranges: bytes\r\n"),
                                bytes.clone(),
                            ),
                        }
                    }
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
                if head.method != "HEAD" {
                    let _ = socket.write_all(&body).await;
                }
                let _ = socket.shutdown().await;
            });
        }
    });
    (address, server)
}

struct Run {
    succeeded: bool,
    refused: bool,
    output: Vec<String>,
    files: Vec<(String, Vec<u8>)>,
    dialled: Vec<SocketAddr>,
}

async fn download(
    engines: &Path,
    work: PathBuf,
    origin: SocketAddr,
    url: &str,
    extra: &[&str],
    restricted: bool,
) -> Run {
    std::fs::create_dir_all(&work).unwrap();
    let (gate, dialled) = gate(None, &[("media.test", &[PUBLIC])], origin).await;
    let engine = engines.join("yt-dlp.exe");
    let mut args = crate::probe::media_arguments(&engine);
    args.extend(
        [
            "--no-playlist",
            "--newline",
            "--retries",
            "0",
            "--fragment-retries",
            "0",
            "--socket-timeout",
            "10",
            "-o",
            "result.%(ext)s",
        ]
        .map(str::to_owned),
    );
    args.extend(extra.iter().map(|arg| (*arg).to_owned()));
    let mut gate_arguments = gate.engine_arguments().to_vec();
    if !restricted {
        // Only the proxy: shows what the other restrictions are there for.
        gate_arguments.truncate(2);
    }
    args.extend(gate_arguments);
    if url.ends_with(".info.json") {
        // Stands for an extractor that hands the engine this media address.
        args.extend(["--load-info-json".into(), url.into()]);
    } else {
        args.extend(["--".into(), url.into()]);
    }
    let (lines, mut received) = tokio::sync::mpsc::channel(1024);
    let collect = tokio::spawn(async move {
        let mut output = Vec::new();
        while let Some(line) = received.recv().await {
            output.push(line);
        }
        output
    });
    let mut child = ManagedProcess::spawn_download(
        &engine,
        &args,
        &work,
        lines,
        Some(crate::process::PhoneRoute {
            proxy: gate.proxy_url(),
            tools: engines,
        }),
    )
    .unwrap();
    let status = tokio::time::timeout(Duration::from_secs(90), child.wait()).await;
    let succeeded = match status {
        Ok(status) => status.unwrap().success(),
        Err(_) => {
            child.cancel().await.unwrap();
            false
        }
    };
    drop(child);
    let output = collect
        .await
        .unwrap()
        .into_iter()
        .map(|line| gate.redact(&line))
        .collect();
    let files = std::fs::read_dir(&work)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                std::fs::read(entry.path()).unwrap(),
            )
        })
        .collect();
    let dialled = dialled.lock().unwrap().clone();
    Run {
        succeeded,
        refused: gate.refused(),
        output,
        files,
        dialled,
    }
}

fn playlist(segment: &str) -> Page {
    Page::File(
        format!(
            "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:3\n#EXT-X-MEDIA-SEQUENCE:0\n\
             #EXTINF:2.0,\n{segment}\n#EXT-X-ENDLIST\n"
        )
        .into_bytes(),
    )
}

#[tokio::test]
#[ignore = "requires the packaged engines and explicit loopback sockets"]
async fn the_packaged_engines_stay_behind_the_gate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let engines = root
        .join("app/src-tauri/resources/engines")
        .canonicalize()
        .unwrap();
    let data = root.join("test-data").join(format!(
        "phone-gate-engines-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    ));
    std::fs::create_dir_all(&data).unwrap();
    for (name, extra) in [
        ("clip.mp4", &["-movflags", "+faststart"][..]),
        ("segment.ts", &["-f", "mpegts"][..]),
    ] {
        let status = Command::new(engines.join("ffmpeg.exe"))
            .args([
                "-hide_banner",
                "-nostdin",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=2:size=320x180:rate=15",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
            ])
            .args(extra)
            .arg(data.join(name))
            .status()
            .unwrap();
        assert!(status.success());
    }
    let clip = std::fs::read(data.join("clip.mp4")).unwrap();
    let segment = std::fs::read(data.join("segment.ts")).unwrap();

    let canary = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let canary_address = canary.local_addr().unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let canary = tokio::spawn(async move {
        while let Ok((socket, _)) = canary.accept().await {
            counter.fetch_add(1, Ordering::SeqCst);
            drop(socket);
        }
    });
    let local = format!("http://{canary_address}/secret.ts");
    let pages: Pages = Arc::new(HashMap::from([
        ("/clip.mp4".into(), Page::File(clip.clone())),
        ("/segment.ts".into(), Page::File(segment)),
        ("/good.m3u8".into(), playlist("segment.ts")),
        ("/redirect.mp4".into(), Page::Redirect(local.clone())),
        ("/hop.ts".into(), Page::Redirect(local.clone())),
        ("/hop.m3u8".into(), playlist("hop.ts")),
        ("/local.m3u8".into(), playlist(&local)),
        (
            "/socket.m3u8".into(),
            playlist(&format!("tcp://{canary_address}")),
        ),
    ]));
    let (origin, server) = serve_pages(pages).await;
    let public: SocketAddr = format!("{PUBLIC}:80").parse().unwrap();
    const FFMPEG: &[&str] = &["--downloader", "m3u8:ffmpeg"];

    // Ordinary downloads work, and every connection was made by the gate.
    for (case, path, extra) in [
        ("direct", "clip.mp4", &[][..]),
        ("hls-native", "good.m3u8", &[][..]),
        ("hls-ffmpeg", "good.m3u8", FFMPEG),
    ] {
        let run = download(
            &engines,
            data.join(case),
            origin,
            &format!("http://media.test/{path}"),
            extra,
            true,
        )
        .await;
        println!("{case}: ok={} dials={}", run.succeeded, run.dialled.len());
        assert!(run.succeeded, "{case}: {:#?}", run.output);
        assert!(!run.refused, "{case}");
        assert!(
            run.dialled.iter().all(|address| *address == public),
            "{case}"
        );
        let media: Vec<_> = run
            .files
            .iter()
            .filter(|(name, _)| name.starts_with("result."))
            .collect();
        assert_eq!(media.len(), 1, "{case}");
        assert!(!media[0].1.is_empty(), "{case}");
        if case == "direct" {
            assert_eq!(media[0].1, clip);
        }
        if case == "hls-ffmpeg" {
            assert!(
                run.output
                    .iter()
                    .any(|line| line.starts_with("Stream mapping")),
                "{:#?}",
                run.output
            );
        }
    }

    // A tunnel request also arrives with the credential (the fixture does not speak TLS).
    let run = download(
        &engines,
        data.join("tunnel"),
        origin,
        "https://media.test/clip.mp4",
        &[],
        true,
    )
    .await;
    println!("tunnel: ok={} dials={}", run.succeeded, run.dialled.len());
    assert!(!run.succeeded);
    assert!(
        run.dialled
            .contains(&format!("{PUBLIC}:443").parse().unwrap()),
        "{:#?}",
        run.output
    );

    // Local destinations, by redirect or written in a playlist, are refused by the gate.
    for (case, path, extra) in [
        ("redirect-native", "redirect.mp4", &[][..]),
        ("segment-redirect-native", "hop.m3u8", &[][..]),
        ("segment-redirect-ffmpeg", "hop.m3u8", FFMPEG),
        ("segment-local-native", "local.m3u8", &[][..]),
        ("segment-local-ffmpeg", "local.m3u8", FFMPEG),
    ] {
        let run = download(
            &engines,
            data.join(case),
            origin,
            &format!("http://media.test/{path}"),
            extra,
            true,
        )
        .await;
        println!(
            "{case}: ok={} refused={} canary={}",
            run.succeeded,
            run.refused,
            hits.load(Ordering::SeqCst)
        );
        assert!(run.refused, "{case}: {:#?}", run.output);
        assert_eq!(hits.load(Ordering::SeqCst), 0, "{case}");
    }

    // A raw socket address in a playlist never reaches the network from FFmpeg.
    for (case, restricted) in [("socket-restricted", true), ("socket-unrestricted", false)] {
        let before = hits.load(Ordering::SeqCst);
        let run = download(
            &engines,
            data.join(case),
            origin,
            "http://media.test/socket.m3u8",
            FFMPEG,
            restricted,
        )
        .await;
        let reached = hits.load(Ordering::SeqCst) - before;
        println!(
            "{case}: ok={} refused={} canary={reached}",
            run.succeeded, run.refused
        );
        for line in run.output.iter().filter(|line| line.contains("whitelist")) {
            println!("  {line}");
        }
        if restricted {
            assert_eq!(reached, 0, "{:#?}", run.output);
            assert!(!run.succeeded);
        }
    }

    // A media address that is not a web address, as a hostile extractor result would give it.
    for (case, address, protocol) in [
        (
            "raw-socket",
            format!("tcp://{canary_address}/x.m3u8"),
            "m3u8",
        ),
        ("player", format!("rtsp://{canary_address}/x"), "rtsp"),
    ] {
        let info = data.join(format!("{case}.info.json"));
        std::fs::write(
            &info,
            serde_json::to_vec(&serde_json::json!({
                "id": case, "title": case, "url": address, "ext": "mp4", "protocol": protocol,
                "is_live": true, "extractor": "generic", "extractor_key": "Generic"
            }))
            .unwrap(),
        )
        .unwrap();
        for restricted in [true, false] {
            let before = hits.load(Ordering::SeqCst);
            let run = download(
                &engines,
                data.join(format!("{case}-{restricted}")),
                origin,
                info.to_str().unwrap(),
                &[],
                restricted,
            )
            .await;
            let reached = hits.load(Ordering::SeqCst) - before;
            println!(
                "{case} restricted={restricted}: ok={} canary={reached}",
                run.succeeded
            );
            for line in run.output.iter().filter(|line| {
                line.contains("filter") || line.contains("mpv") || line.starts_with("ERROR:")
            }) {
                println!("  {line}");
            }
            assert!(
                run.files
                    .iter()
                    .all(|(name, _)| !name.starts_with("result."))
            );
            if restricted {
                assert_eq!(reached, 0, "{case}: {:#?}", run.output);
                assert!(
                    run.output
                        .iter()
                        .any(|line| line.contains("does not pass filter")),
                    "{case}: {:#?}",
                    run.output
                );
            }
        }
    }

    server.abort();
    canary.abort();
    std::fs::remove_dir_all(&data).unwrap();
}

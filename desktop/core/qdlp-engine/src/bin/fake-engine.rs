use std::{
    env,
    io::{self, Write},
    process::Command,
    thread,
    time::Duration,
};

fn write_line_and_end(mut output: impl Write, line: impl std::fmt::Display) {
    if let Err(error) = writeln!(output, "{line}\nEND") {
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe, "{error}");
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args == ["--ignore-config", "--no-plugin-dirs", "--version"] {
        println!("2026.10.26");
        return;
    }
    if let Some(selection) = args
        .last()
        .and_then(|url| url.strip_prefix("https://fixture.invalid/subtitle-selection/"))
    {
        if !args.windows(2).any(|pair| pair == ["--encoding", "utf-8"]) {
            io::stdout().lock().write_all(b"Subt\xedtulos\n").unwrap();
        } else {
            println!("Subtítulos");
        }
        if args.windows(2).any(|pair| {
            pair == [
                "--print",
                "before_dl:qdlp-subtitles:%(requested_subtitles.es.ext&1|0)s%(requested_subtitles.en.ext&1|0)s",
            ]
        }) {
            println!("qdlp-subtitles:{selection}");
        }
        std::fs::write("Synthetic.mp4", b"subtitle fixture").unwrap();
        if args.iter().any(|argument| argument == "--write-subs") {
            assert!(
                args.windows(2)
                    .any(|pair| pair == ["--convert-subs", "srt"])
            );
            for ((name, body), bit) in [
                ("Synthetic.es.srt", &b"Spanish fixture"[..]),
                ("Synthetic.en.srt", &b"English fixture"[..]),
            ]
            .into_iter()
            .zip(selection.bytes())
            {
                if bit == b'1' {
                    std::fs::write(name, body).unwrap();
                }
            }
        }
        return;
    }
    if args
        .last()
        .is_some_and(|arg| arg == "https://fixture.invalid/private-diagnostics")
    {
        eprintln!("{{'Cookie': 'synthetic-private-header'}}");
        eprintln!("Authorization: Bearer");
        eprintln!(" synthetic-folded-header");
        eprintln!("WARNING: safe diagnostic after header");
    }
    if let Some(url) = args.last().filter(|url| {
        url.starts_with("https://fixture.invalid/group-first")
            || url.as_str() == "https://fixture.invalid/group-fast"
    }) {
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        if url.contains("group-first") {
            std::fs::write("group-ready.json", b"ready").unwrap();
            while !std::path::Path::new("release-group.json").exists() {
                assert!(
                    std::time::Instant::now() < deadline,
                    "group fixture was not released"
                );
                thread::sleep(Duration::from_millis(10));
            }
            if url.ends_with("-fail") {
                eprintln!("ERROR: HTTP Error 404: Not Found");
                std::process::exit(2);
            }
            if url.ends_with("-retry") {
                eprintln!("ERROR: Connection timed out");
                std::process::exit(2);
            }
            std::fs::write("shared.bin", b"first").unwrap();
        } else {
            while !std::fs::read_dir("..")
                .unwrap()
                .flatten()
                .any(|entry| entry.path().join("group-ready.json").is_file())
            {
                assert!(
                    std::time::Instant::now() < deadline,
                    "first fixture worker did not start"
                );
                thread::sleep(Duration::from_millis(10));
            }
            std::fs::write("shared.bin", b"second").unwrap();
            std::fs::write("fast-ready.json", b"ready").unwrap();
        }
        return;
    }
    if args
        .last()
        .is_some_and(|arg| arg == "https://fixture.invalid/network-retry")
    {
        let attempts = std::fs::read_to_string("attempts.json")
            .ok()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0)
            + 1;
        std::fs::write("attempts.json", attempts.to_string()).unwrap();
        if attempts == 1 {
            std::fs::write("Synthetic.part", b"synthetic retried partial").unwrap();
            eprintln!("ERROR: Connection reset by peer");
            std::process::exit(2);
        }
        assert!(args.iter().any(|arg| arg == "--continue"));
        std::fs::rename("Synthetic.part", "Synthetic.media").unwrap();
        return;
    }
    if args.last().is_some_and(|arg| {
        arg == "https://fixture.invalid/policy-active"
            || arg == "https://93.184.216.34/policy-active"
    }) {
        let marker = std::path::Path::new("attempts.json");
        let attempts = std::fs::read_to_string(marker)
            .ok()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0)
            + 1;
        std::fs::write(marker, attempts.to_string()).unwrap();
        if attempts == 1 {
            std::fs::write("Synthetic.part", b"synthetic retained partial").unwrap();
            thread::sleep(Duration::from_secs(60));
        } else {
            std::fs::rename("Synthetic.part", "Synthetic.media").unwrap();
        }
        return;
    }
    if args
        .last()
        .is_some_and(|arg| arg.starts_with("https://fixture.invalid/final-error/"))
    {
        let text =
            "WARNING: synthetic diagnostic\n".repeat(4096) + "ERROR: Connection reset by peer\n";
        io::stderr().lock().write_all(text.as_bytes()).unwrap();
        std::process::exit(2);
    }
    if args.last().is_some_and(|arg| {
        matches!(
            arg.as_str(),
            "https://fixture.invalid/trim"
                | "https://93.184.216.34/trim"
                | "http://127.0.0.1:9/trim"
                | "https://www.youtube.com/watch?v=synthetic"
        )
    }) {
        std::fs::write("Synthetic.media", serde_json::to_vec(&args).unwrap()).unwrap();
        return;
    }
    #[cfg(windows)]
    if let Some(outcome) = args
        .last()
        .and_then(|arg| arg.strip_prefix("https://93.184.216.34/gate-refusal/"))
    {
        // Behaves like an engine that is refused a local destination and carries on: some of
        // them end with code zero and a file anyway.
        use base64::Engine as _;
        use std::io::Read;
        let proxy = args
            .windows(2)
            .find(|pair| pair[0] == "--proxy")
            .map(|pair| pair[1].clone())
            .unwrap();
        let (credential, address) = proxy
            .strip_prefix("http://")
            .unwrap()
            .split_once('@')
            .unwrap();
        let mut gate = std::net::TcpStream::connect(address).unwrap();
        write!(
            gate,
            "CONNECT 127.0.0.1:9 HTTP/1.1\r\nProxy-Authorization: Basic {}\r\n\r\n",
            base64::engine::general_purpose::STANDARD.encode(credential)
        )
        .unwrap();
        let mut answer = [0; 12];
        gate.read_exact(&mut answer).unwrap();
        assert_eq!(&answer, b"HTTP/1.1 403");
        std::fs::write("Synthetic.media", b"must not be published").unwrap();
        if outcome == "failure" {
            eprintln!("ERROR: Unable to connect to proxy {proxy}");
            std::process::exit(1);
        }
        return;
    }
    if args
        .last()
        .is_some_and(|arg| arg == "https://93.184.216.34/engine-network-settings")
    {
        let proxy = args
            .windows(2)
            .find(|pair| pair[0] == "--proxy")
            .map(|pair| pair[1].as_str())
            .unwrap_or_default();
        let mut inherited = Vec::new();
        let mut gated = Vec::new();
        for (key, value) in env::vars_os() {
            let Some(key) = key.to_str().map(str::to_ascii_uppercase) else {
                continue;
            };
            if [
                "HTTP_PROXY",
                "HTTPS_PROXY",
                "ALL_PROXY",
                "NO_PROXY",
                "FTP_PROXY",
                "SOCKS_PROXY",
            ]
            .contains(&key.as_str())
            {
                if value.to_str() == Some(proxy) {
                    gated.push(key);
                } else {
                    inherited.push(key);
                }
            }
        }
        gated.sort();
        let own = env::current_exe().unwrap();
        let system = std::path::PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32");
        let search = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>();
        let observations = serde_json::json!({
            "helpers_only_from_package_and_system": search == [own.parent().unwrap().to_path_buf(), system]
                && env::var_os("NoDefaultCurrentDirectoryInExePath").is_some(),
            "http_only_format": args.windows(2).any(|pair| pair == ["--match-filters", "url~=?^(?i:https?)://"]),
            "inherited_proxy_keys": inherited,
            "gated_proxy_keys": gated,
            "proxy_is_loopback_gate": proxy.starts_with("http://qdlp:") && proxy.contains("@127.0.0.1:"),
            "restricted_ffmpeg_input": args.windows(2).any(|pair| pair == [
                "--downloader-args",
                "ffmpeg_i:-protocol_whitelist http,https,tls,tcp,crypto,httpproxy",
            ]),
        });
        std::fs::write(
            "Synthetic.media",
            serde_json::to_vec(&observations).unwrap(),
        )
        .unwrap();
        return;
    }
    if args.iter().any(|arg| arg == "-format_whitelist") {
        let input = &args[args.iter().position(|arg| arg == "-i").unwrap() + 1];
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(input).unwrap()).unwrap();
        if args.iter().any(|arg| arg == "-show_format") {
            println!(
                "{}",
                if value["video"].is_object() {
                    &value["video"]
                } else {
                    &value
                }
            );
        } else {
            println!("out_time_us=2000000");
            io::stdout().flush().unwrap();
            if value["hold"].as_bool().unwrap_or(false) {
                thread::sleep(Duration::from_secs(60));
            }
            std::fs::write(args.last().unwrap(), serde_json::to_vec(&args).unwrap()).unwrap();
        }
        return;
    }
    if args.iter().any(|a| a == "--print")
        && let Some(url) = args.last()
        && let Ok(profiles) = serde_json::from_str::<serde_json::Value>(include_str!(
            "../../../../spec/vectors/sites.json"
        ))
        && let Some(name) = profiles["profiles"].as_array().and_then(|rows| {
            rows.iter().find_map(|row| {
                if row[3].as_str() == Some(url) {
                    Some("profile-photo")
                } else if row[4].as_str() == Some(url) {
                    Some("profile-banner")
                } else {
                    None
                }
            })
        })
    {
        assert!(args.windows(2).any(|pair| pair == ["--range", "1-1"]));
        let address = format!("http://fixture.invalid/{name}.png");
        println!("{}", serde_json::json!([address, name, "png"]));
        println!(
            "{}",
            serde_json::json!(["https://fixture.invalid/extra.png", "extra", "png"])
        );
        return;
    }
    if args.iter().any(|a| a == "--print")
        && let Some(url) = args.last().filter(|url| {
            url.starts_with("https://fixture.invalid/photo-post")
                || (url.starts_with("http://127.0.0.1:") && url.ends_with("/photo-post-refresh"))
        })
    {
        assert!(args.iter().any(|arg| arg == "--no-download"));
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--cache-file", ":memory:"])
        );
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--child-filter", "False"])
        );
        if url.ends_with("/photo-post-embedded-videos")
            || url.ends_with("/photo-post-gallery-videos")
        {
            if args.windows(2).any(|pair| {
                pair[0] == "--proxy" && pair[1].trim_end_matches('/').ends_with(":3003")
            }) {
                std::process::exit(2);
            }
            if url.ends_with("/photo-post-embedded-videos") {
                println!(
                    "{}",
                    serde_json::json!([
                        "https://fixture.invalid/cover.png",
                        "Cover",
                        "png",
                        "fixture",
                        "3333333333333333333333333333333333333333"
                    ])
                );
            }
            for (address, title, extension) in [
                (
                    "https://fixture.invalid/original123.webm",
                    "First video",
                    "webm",
                ),
                (
                    "https://fixture.invalid/newvideo456.mp4",
                    "New video",
                    "mp4",
                ),
                ("https://fixture.invalid/document.txt", "Document", "webm"),
                (
                    "https://fixture.invalid/private.mp4?expires=123",
                    "Temporary",
                    "mp4",
                ),
                ("https://localhost/local123.mp4", "Local", "mp4"),
            ]
            .into_iter()
            .take(if args.iter().any(|arg| arg == "--proxy") {
                5
            } else {
                1
            }) {
                println!("{}", serde_json::json!([address, title, extension]));
            }
            return;
        }
        if url.ends_with("/photo-post-incomplete") || url.ends_with("/photo-post-mixed-automatic") {
            if let Some(proxy) = args.windows(2).find(|pair| pair[0] == "--proxy") {
                if proxy[1].trim_end_matches('/').ends_with(":3003") {
                    std::process::exit(2);
                }
                println!(
                    "{}",
                    serde_json::json!([
                        "https://fixture.invalid/first.gif",
                        "first",
                        "gif",
                        "fixture",
                        "1111111111111111111111111111111111111111"
                    ])
                );
                let extension = if proxy[1].trim_end_matches('/').ends_with(":3002") {
                    "mp4"
                } else {
                    "gif"
                };
                println!(
                    "{}",
                    serde_json::json!([
                        "https://fixture.invalid/second.gif",
                        "second",
                        extension,
                        "fixture",
                        "2222222222222222222222222222222222222222"
                    ])
                );
            }
            return;
        }
        if let Some(origin) = url.strip_suffix("/photo-post-refresh") {
            let stale = args.iter().any(|arg| arg == "--proxy");
            let digest = "1111111111111111111111111111111111111111";
            let path = if stale { "old.gif" } else { "fresh.gif" };
            println!(
                "{}",
                serde_json::json!([format!("{origin}/{path}"), "test", "gif", "fixture", digest])
            );
            if stale {
                println!(
                    "{}",
                    serde_json::json!([
                        format!("{origin}/removed.gif"),
                        "removed",
                        "gif",
                        "fixture",
                        "2222222222222222222222222222222222222222"
                    ])
                );
            }
            return;
        }
        if url.ends_with("/photo-post-bulk") || url.ends_with("/photo-post-over-limit") {
            let count = if url.ends_with("/photo-post-bulk") {
                501
            } else {
                1001
            };
            for index in 1..=count {
                println!(
                    "{}",
                    serde_json::json!([
                        format!("https://fixture.invalid/gallery/item-{index}.gif"),
                        format!("Item {index}"),
                        "gif",
                        "fixture",
                        format!("{index:040x}")
                    ])
                );
            }
            return;
        }
        if url.ends_with("/photo-post-reused-address") {
            let first = args.iter().any(|arg| arg == "--proxy");
            let (name, digest) = if first {
                ("First photo", "1111111111111111111111111111111111111111")
            } else {
                ("Second photo", "2222222222222222222222222222222222222222")
            };
            println!(
                "{}",
                serde_json::json!([
                    "https://fixture.invalid/cover2026.gif",
                    name,
                    "gif",
                    "fixture",
                    digest
                ])
            );
            return;
        }
        if url.ends_with("-rotating") {
            let phase = args
                .windows(2)
                .find(|pair| pair[0] == "--proxy")
                .and_then(|pair| pair[1].trim_end_matches('/').rsplit_once(':'))
                .map(|(_, port)| port)
                .unwrap();
            let prints_identity = args
                .windows(2)
                .any(|pair| pair[0] == "--print" && pair[1].contains("{sha1!j}"));
            let entries = [
                ("cover", "1111111111111111111111111111111111111111"),
                ("detail", "2222222222222222222222222222222222222222"),
            ];
            for (name, digest) in entries
                .into_iter()
                .take(if phase == "3001" { 1 } else { 2 })
            {
                let address = format!("https://cdn.fixture.invalid/{phase}/{name}.png?token=dated");
                let mut fields = vec![address, name.to_owned(), "png".to_owned()];
                if prints_identity {
                    fields.extend(["fixture".to_owned(), digest.to_owned()]);
                }
                println!("{}", serde_json::json!(fields));
            }
            return;
        }
        if !url.ends_with("-unavailable") {
            println!(
                "{}",
                serde_json::json!([
                    "https://fixture.invalid/photo-post.png",
                    "photo-post",
                    "png"
                ])
            );
        }
        return;
    }
    if args.iter().any(|a| a == "--dump-single-json") {
        std::fs::write("arguments.json", serde_json::to_vec(&args).unwrap()).unwrap();
        match args.last().map(String::as_str) {
            Some("https://fixture.invalid/wait") => thread::sleep(Duration::from_secs(60)),
            Some("https://fixture.invalid/fail") => {
                eprintln!("ERROR: Connection timed out");
                std::process::exit(2);
            }
            Some("https://fixture.invalid/photo-post") => {
                eprintln!("ERROR: No video formats found");
                std::process::exit(2);
            }
            Some("https://fixture.invalid/photo-post-unavailable") => {
                eprintln!("ERROR: Unsupported URL");
                std::process::exit(2);
            }
            Some("https://fixture.invalid/photo-post-auth") => {
                eprintln!("ERROR: Sign in to check the link: no video formats available");
                std::process::exit(2);
            }
            Some("https://fixture.invalid/photo-post-timeout") => {
                eprintln!("ERROR: Connection timed out while checking for video");
                std::process::exit(2);
            }
            Some("https://fixture.invalid/photo-post-mixed-automatic")
            | Some("https://fixture.invalid/photo-post-over-limit") => println!(
                "{}",
                serde_json::json!({"_type":"playlist","title":"Synthetic mixed page","entries":[{"url":"https://fixture.invalid/one"}]})
            ),
            Some("https://fixture.invalid/photo-post-embedded-videos") => println!(
                "{}",
                serde_json::json!({"_type":"playlist","entries":[
                    {"webpage_url":"https://fixture.invalid/photo-post-embedded-videos","extractor":"html5","title":"First video"},
                    {"webpage_url":"https://fixture.invalid/photo-post-embedded-videos","extractor":"html5","title":"Second video"}
                ]})
            ),
            Some("https://fixture.invalid/photo-post-gallery-videos") => {
                eprintln!("ERROR: Unsupported URL");
                std::process::exit(2);
            }
            Some("https://fixture.invalid/broken") => println!("not json"),
            Some("https://fixture.invalid/playlist") => println!(
                "{}",
                serde_json::json!({"_type":"playlist","title":"Synthetic playlist","entries":(0..1001).map(|n|serde_json::json!({"url":format!("https://example.test/{n}"),"title":format!("Item {n}")})).collect::<Vec<_>>()})
            ),
            Some("https://fixture.invalid/playlist-repeated") => println!(
                "{}",
                serde_json::json!({"_type":"playlist","entries":vec![serde_json::json!({"url":"https://fixture.invalid/one"}); 1001]})
            ),
            Some("https://fixture.invalid/carousel") => println!(
                "{}",
                serde_json::json!({"_type":"playlist","title":"Synthetic carousel","entries":[{"url":"https://fixture.invalid/carousel?item=1"},{"url":"https://fixture.invalid/carousel?item=2"}]})
            ),
            Some("https://fixture.invalid/one-entry") => println!(
                "{}",
                serde_json::json!({"_type":"playlist","title":"Synthetic single","entries":[{"url":"https://fixture.invalid/one"}]})
            ),
            _ => {
                eprintln!("{{\"title\":\"stderr poison\"}}");
                eprintln!("WARNING: fetch https://example.test/x?token=test-secret");
                eprintln!("WARNING: cache C:\\private\\sample");
                println!(
                    "{}",
                    serde_json::json!({"id":"synthetic","title":"Synthetic media","padding":"x".repeat(200000),"formats":[{"vcodec":"h264","width":1080,"height":1920},{"vcodec":"h264","width":1280,"height":720}]})
                );
            }
        }
        return;
    }
    if args.first().is_some_and(|s| s == "tree") {
        let mut child = Command::new(env::current_exe().unwrap())
            .arg("hold")
            .spawn()
            .unwrap();
        println!("CHILD:{}", child.id());
        io::stdout().flush().unwrap();
        let _ = child.wait();
    } else if args.first().is_some_and(|s| s == "hold") {
        thread::sleep(Duration::from_secs(60));
    } else if args.first().is_some_and(|s| s == "args") {
        println!("{}", serde_json::to_string(&args[1..]).unwrap());
    } else if args.first().is_some_and(|s| s == "long-diagnostic") {
        write_line_and_end(
            io::stderr().lock(),
            "雪".repeat(args[1].parse::<usize>().unwrap()),
        );
    } else if args.first().is_some_and(|s| s == "large-line") {
        let length = args[1].parse::<usize>().unwrap();
        write_line_and_end(
            io::stdout().lock(),
            serde_json::json!({"payload":"x".repeat(length)}),
        );
    } else if args
        .first()
        .is_some_and(|s| s == "temp" || s == "temp-hold")
    {
        std::fs::write(
            std::path::PathBuf::from(env::var_os("TEMP").unwrap()).join("engine-synthetic.tmp"),
            b"synthetic",
        )
        .unwrap();
        println!(
            "{}",
            serde_json::json!({"temp":env::var("TEMP").unwrap_or_default(),"tmp":env::var("TMP").unwrap_or_default()})
        );
        io::stdout().flush().unwrap();
        if args[0] == "temp-hold" {
            thread::sleep(Duration::from_secs(60));
        }
    } else {
        for n in 0..=100 {
            println!("{{\"percent\":{n}}}");
            io::stdout().flush().unwrap();
            thread::sleep(Duration::from_millis(5));
        }
    }
}

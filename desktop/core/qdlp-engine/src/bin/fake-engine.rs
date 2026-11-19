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
    if args
        .last()
        .is_some_and(|arg| arg == "https://fixture.invalid/policy-active")
    {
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
        arg == "https://fixture.invalid/trim" || arg == "https://www.youtube.com/watch?v=synthetic"
    }) {
        std::fs::write("Synthetic.media", serde_json::to_vec(&args).unwrap()).unwrap();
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
    if args.iter().any(|a| a == "--dump-single-json") {
        std::fs::write("arguments.json", serde_json::to_vec(&args).unwrap()).unwrap();
        match args.last().map(String::as_str) {
            Some("https://fixture.invalid/wait") => thread::sleep(Duration::from_secs(60)),
            Some("https://fixture.invalid/fail") => {
                eprintln!("ERROR: Connection timed out");
                std::process::exit(2);
            }
            Some("https://fixture.invalid/broken") => println!("not json"),
            Some("https://fixture.invalid/playlist") => println!(
                "{}",
                serde_json::json!({"_type":"playlist","title":"Synthetic playlist","entries":(0..1001).map(|n|serde_json::json!({"url":format!("https://example.test/{n}"),"title":format!("Item {n}")})).collect::<Vec<_>>()})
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

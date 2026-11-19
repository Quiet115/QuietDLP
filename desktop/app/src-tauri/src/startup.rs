use std::{
    ffi::OsString,
    io::{self, Read, Write},
    path::PathBuf,
    sync::Mutex,
};
fn prepare_data(path: PathBuf, production: &str) -> io::Result<PathBuf> {
    qdlp_engine::roots::DataRoots::isolated(&path)?;
    std::fs::create_dir_all(&path)?;
    let path = path.canonicalize()?;
    let marker = path.join("quietdlp-fixture.json");
    match std::fs::symlink_metadata(&marker) {
        Ok(metadata) => {
            if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > 256 {
                return Err(io::Error::other("invalid_isolated_data"));
            }
            let mut bytes = Vec::new();
            std::fs::File::open(&marker)?
                .take(257)
                .read_to_end(&mut bytes)?;
            let value: serde_json::Value = serde_json::from_slice(&bytes)
                .map_err(|_| io::Error::other("invalid_isolated_data"))?;
            if value["app"] != "QuietDLP-test"
                || value["format"].as_u64() != Some(2)
                || value["identifier"] != production
            {
                return Err(io::Error::other("invalid_isolated_data"));
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if std::fs::read_dir(&path)?.next().is_some() {
                return Err(io::Error::other("isolated_data_not_empty"));
            }
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(marker)?;
            file.write_all(
                serde_json::json!({"app":"QuietDLP-test","format":2,"identifier":production})
                    .to_string()
                    .as_bytes(),
            )?;
            file.sync_all()?;
        }
        Err(error) => return Err(error),
    }
    Ok(path)
}
pub struct Startup {
    pub data: Option<PathBuf>,
    pub identifier: String,
    pub links: Result<Vec<String>, &'static str>,
}
impl Startup {
    pub fn parse(
        arguments: impl IntoIterator<Item = OsString>,
        production: &str,
    ) -> io::Result<Self> {
        let arguments = arguments
            .into_iter()
            .map(|value| {
                value
                    .into_string()
                    .map_err(|_| io::Error::other("invalid_startup_arguments"))
            })
            .collect::<io::Result<Vec<_>>>()?;
        if arguments.first().is_some_and(|value| value == "--protocol") {
            if arguments.len() != 2
                || !arguments[1]
                    .get(..9)
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case("quietdlp:"))
            {
                return Err(io::Error::other("invalid_startup_arguments"));
            }
            return Ok(Self {
                data: None,
                identifier: production.to_owned(),
                links: qdlp_core::launch::incoming_links([arguments[1].as_str()]),
            });
        }
        let mut iterator = arguments.iter();
        let mut data = None;
        let mut links = Vec::new();
        while let Some(argument) = iterator.next() {
            let directory = if argument == "--data-dir" {
                Some(
                    iterator
                        .next()
                        .ok_or_else(|| io::Error::other("invalid_startup_arguments"))?
                        .as_str(),
                )
            } else if let Some(value) = argument.strip_prefix("--data-dir=") {
                Some(value)
            } else {
                if argument.starts_with("--data-dir") {
                    return Err(io::Error::other("invalid_startup_arguments"));
                }
                None
            };
            if let Some(directory) = directory {
                if directory.is_empty() || data.is_some() {
                    return Err(io::Error::other("invalid_startup_arguments"));
                }
                data = Some(PathBuf::from(directory));
            } else {
                links.push(argument.as_str());
            }
        }
        let data = data
            .map(|path| prepare_data(path, production))
            .transpose()?;
        let identifier = if let Some(data) = &data {
            qdlp_engine::instance::fixture_identifier(production, data)?
        } else {
            production.to_owned()
        };
        Ok(Self {
            data,
            identifier,
            links: qdlp_core::launch::incoming_links(links),
        })
    }
    pub fn configure<R: tauri::Runtime>(
        &self,
        context: &mut tauri::Context<R>,
        roots: &qdlp_engine::roots::DataRoots,
    ) -> io::Result<()> {
        context.config_mut().identifier = self.identifier.clone();
        for window in &mut context.config_mut().app.windows {
            if !qdlp_core::follow::safe_id(&window.label) {
                return Err(io::Error::other("invalid_webview_location"));
            }
            window.data_directory = Some(roots.work_dir(&format!("webview/{}", window.label))?);
        }
        Ok(())
    }
}
pub struct LaunchState(Mutex<qdlp_core::launch::LaunchInbox>);
impl LaunchState {
    pub fn new(initial: Result<Vec<String>, &'static str>) -> Self {
        let mut inbox = qdlp_core::launch::LaunchInbox::default();
        inbox.offer(initial);
        Self(Mutex::new(inbox))
    }
    pub fn offer(&self, arguments: &[String]) -> bool {
        self.0
            .lock()
            .map(|mut inbox| {
                inbox.offer(qdlp_core::launch::incoming_links(
                    arguments.iter().skip(1).map(String::as_str),
                ))
            })
            .unwrap_or(true)
    }
    pub fn snapshot(&self) -> Result<qdlp_core::launch::IncomingBatch, String> {
        self.0
            .lock()
            .map(|inbox| inbox.snapshot())
            .map_err(|_| "incoming_unavailable".into())
    }
    pub fn acknowledge(
        &self,
        url: Option<&str>,
    ) -> Result<qdlp_core::launch::IncomingBatch, String> {
        let mut inbox = self
            .0
            .lock()
            .map_err(|_| "incoming_unavailable".to_owned())?;
        inbox.acknowledge(url);
        Ok(inbox.snapshot())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn production_namespace_uses_injected_work_for_webviews_without_identifier_data_directory() {
        let root = directory();
        let roots = qdlp_engine::roots::DataRoots::from_known_folders(
            &root.join("Roaming"),
            &root.join("Local"),
        )
        .unwrap()
        .prepare()
        .unwrap();
        let startup = Startup::parse(Vec::<OsString>::new(), "app.quietdlp.desktop").unwrap();
        let mut context: tauri::Context<tauri::test::MockRuntime> =
            tauri::test::mock_context(tauri::test::noop_assets());
        context.config_mut().app.windows.push(Default::default());
        startup.configure(&mut context, &roots).unwrap();
        assert_eq!(context.config().identifier, "app.quietdlp.desktop");
        assert_eq!(
            context.config().app.windows[0]
                .data_directory
                .as_ref()
                .unwrap(),
            &roots.work_root.join("webview/main")
        );
        assert!(!root.join("app.quietdlp.desktop").exists());
    }
    #[test]
    fn old_fixture_layout_is_rejected_without_creating_new_roots_or_migrating_it() {
        let data = directory();
        let marker = data.join("quietdlp-fixture.json");
        let bytes = br#"{"app":"QuietDLP-test","format":1,"identifier":"app.quietdlp.desktop"}"#;
        std::fs::write(&marker, bytes).unwrap();
        std::fs::write(data.join("settings.json"), b"preserve old synthetic layout").unwrap();
        assert!(
            Startup::parse(
                ["--data-dir".into(), data.as_os_str().to_owned()],
                "app.quietdlp.desktop"
            )
            .is_err()
        );
        assert_eq!(std::fs::read(marker).unwrap(), bytes);
        assert!(!data.join("state").exists());
        assert!(!data.join("work").exists());
    }
    fn directory() -> std::path::PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test-data");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join(format!(
            "startup-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        path.canonicalize().unwrap()
    }
    #[test]
    fn protocol_entry_accepts_one_link_without_interpreting_console_options() {
        let startup = Startup::parse(
            [
                "--protocol".into(),
                "quietdlp://add?url=https%3A%2F%2Fexample.test%2F%F0%9F%8E%B5".into(),
            ],
            "app.quietdlp.fixture",
        )
        .unwrap();
        assert_eq!(
            startup.links.unwrap(),
            ["https://example.test/%F0%9F%8E%B5"]
        );
        assert!(startup.data.is_none());
        assert_eq!(startup.identifier, "app.quietdlp.fixture");
        for value in ["https://example.test/plain", "file:///synthetic"] {
            assert!(
                Startup::parse(["--protocol".into(), value.into()], "app.quietdlp.fixture")
                    .is_err()
            );
        }
    }
    #[test]
    fn extra_protocol_arguments_cannot_create_or_adopt_a_fixture_directory() {
        let root = directory();
        let attempted = root.join("not-created");
        let result = Startup::parse(
            [
                "--protocol".into(),
                "quietdlp://add?url=https%3A%2F%2Fexample.test".into(),
                "--data-dir".into(),
                attempted.as_os_str().to_owned(),
            ],
            "app.quietdlp.fixture",
        );
        assert!(result.is_err());
        assert!(!attempted.exists());
        assert!(Startup::parse(["--protocol".into()], "app.quietdlp.fixture").is_err());
    }
    #[test]
    fn isolated_data_always_changes_identifier_and_keeps_webview_data_inside_it() {
        let data = directory();
        let mut context: tauri::Context<tauri::test::MockRuntime> =
            tauri::test::mock_context(tauri::test::noop_assets());
        context.config_mut().identifier = "app.quietdlp.desktop".into();
        context.config_mut().app.windows.push(Default::default());
        let startup = Startup::parse(
            [
                "--data-dir".into(),
                data.as_os_str().to_owned(),
                "https://example.test/a".into(),
            ],
            &context.config().identifier,
        )
        .unwrap();
        assert_ne!(startup.identifier, "app.quietdlp.desktop");
        assert_eq!(startup.links.as_ref().unwrap(), &["https://example.test/a"]);
        let roots = qdlp_engine::roots::DataRoots::isolated(&data)
            .unwrap()
            .prepare()
            .unwrap();
        startup.configure(&mut context, &roots).unwrap();
        assert_eq!(context.config().identifier, startup.identifier);
        assert!(
            context.config().app.windows[0]
                .data_directory
                .as_ref()
                .unwrap()
                .starts_with(roots.work_root.join("webview"))
        );
        let equals = Startup::parse(
            [format!("--data-dir={}", data.display()).into()],
            "app.quietdlp.desktop",
        )
        .unwrap();
        assert_eq!(equals.identifier, startup.identifier);
    }
    #[test]
    fn malformed_test_overrides_fail_before_any_production_instance_is_contacted() {
        for args in [
            vec!["--data-dir"],
            vec!["--data-dir="],
            vec!["--data-directory"],
            vec!["--data-dir", "", "--data-dir", "other"],
        ] {
            assert!(
                Startup::parse(
                    args.into_iter().map(std::ffi::OsString::from),
                    "app.quietdlp.desktop"
                )
                .is_err()
            );
        }
        let normal =
            Startup::parse(["https://example.test/a".into()], "app.quietdlp.desktop").unwrap();
        assert_eq!(normal.identifier, "app.quietdlp.desktop");
        assert!(normal.data.is_none());
    }
    #[test]
    fn nonempty_foreign_or_future_fixture_data_is_not_adopted_or_overwritten() {
        let data = directory();
        let foreign = data.join("settings.json");
        std::fs::write(&foreign, b"preserve").unwrap();
        assert!(
            Startup::parse(
                ["--data-dir".into(), data.as_os_str().to_owned()],
                "app.quietdlp.desktop"
            )
            .is_err()
        );
        assert_eq!(std::fs::read(foreign).unwrap(), b"preserve");
        assert!(!data.join("quietdlp-fixture.json").exists());
        let data = directory();
        let marker = data.join("quietdlp-fixture.json");
        let bytes = b"{\"app\":\"QuietDLP-test\",\"format\":99}";
        std::fs::write(&marker, bytes).unwrap();
        assert!(
            Startup::parse(
                ["--data-dir".into(), data.as_os_str().to_owned()],
                "app.quietdlp.desktop"
            )
            .is_err()
        );
        assert_eq!(std::fs::read(marker).unwrap(), bytes);
    }
}

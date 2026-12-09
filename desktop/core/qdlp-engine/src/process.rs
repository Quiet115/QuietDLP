use std::{io, path::Path, process::Stdio};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::{Child, Command},
    sync::mpsc,
};

/// How a download requested by a phone reaches the network.
pub(crate) struct PhoneRoute<'a> {
    /// Proxy address of the gate of this download.
    pub(crate) proxy: &'a str,
    /// Folder of the packaged engines, the only programs the engine may start by name.
    pub(crate) tools: &'a Path,
}

pub struct ManagedProcess {
    child: Child,
    readers: [Option<tokio::task::JoinHandle<io::Result<()>>>; 2],
    failures: mpsc::UnboundedReceiver<()>,
    #[cfg(windows)]
    job: std::sync::Arc<Job>,
    temporary: Option<crate::scratch::ScratchDirectory>,
}

impl ManagedProcess {
    pub fn spawn(
        exe: &Path,
        args: &[String],
        cwd: &Path,
        lines: mpsc::Sender<String>,
    ) -> io::Result<Self> {
        Self::spawn_mode(Command::new(exe), args, cwd, lines.clone(), lines, false)
    }

    /// `phone` is set for a download requested by a phone; None for downloads started on the PC.
    pub(crate) fn spawn_download(
        exe: &Path,
        args: &[String],
        cwd: &Path,
        lines: mpsc::Sender<String>,
        phone: Option<PhoneRoute<'_>>,
    ) -> io::Result<Self> {
        let Some(phone) = phone else {
            return Self::spawn(exe, args, cwd, lines);
        };
        let mut command = Command::new(exe);
        // The explicit route is selected by the queue. Helpers must not inherit
        // an unrelated proxy or bypass list from the parent process.
        for name in [
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "NO_PROXY",
            "FTP_PROXY",
            "SOCKS_PROXY",
        ] {
            command.env_remove(name);
        }
        // A helper that reads the environment instead of the arguments uses the same gate.
        for name in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
            command.env(name, phone.proxy);
        }
        // yt-dlp starts players and streaming tools it finds installed, and those would connect on
        // their own. It only finds the packaged engines and Windows here.
        let system = std::env::var_os("SystemRoot")
            .ok_or_else(|| io::Error::other("system folder unavailable"))?;
        let search = std::env::join_paths([
            phone.tools.to_path_buf(),
            Path::new(&system).join("System32"),
        ])
        .map_err(io::Error::other)?;
        command
            .env("PATH", search)
            .env("NoDefaultCurrentDirectoryInExePath", "1");
        Self::spawn_mode(command, args, cwd, lines.clone(), lines, false)
    }
    /// Metadata may be one large JSON record. The caller must drain both channels
    /// concurrently with wait. Budgets: stdout 8 MiB total, stderr 512 KiB total.
    pub fn spawn_metadata(
        exe: &Path,
        args: &[String],
        cwd: &Path,
        lines: mpsc::Sender<String>,
        diagnostics: mpsc::Sender<String>,
    ) -> io::Result<Self> {
        Self::spawn_mode(Command::new(exe), args, cwd, lines, diagnostics, true)
    }
    fn spawn_mode(
        mut command: Command,
        args: &[String],
        cwd: &Path,
        lines: mpsc::Sender<String>,
        diagnostics: mpsc::Sender<String>,
        metadata: bool,
    ) -> io::Result<Self> {
        let cwd = cwd.canonicalize()?;
        let temporary = cwd.join(".engine-temp");
        std::fs::create_dir_all(&temporary)?;
        if std::fs::symlink_metadata(&temporary)?
            .file_type()
            .is_symlink()
            || temporary.canonicalize()?.parent() != Some(cwd.as_path())
        {
            return Err(io::Error::other(
                "invalid private engine temporary directory",
            ));
        }
        let pool = crate::scratch::ScratchPool::open(temporary)?;
        if pool.cleanup_pending() {
            return Err(io::Error::other("probe_cleanup_failed"));
        }
        let temporary = pool.create()?;
        #[cfg(windows)]
        {
            use std::borrow::Cow;

            let cwd = engine_launch_path(&cwd)?;
            let temp =
                engine_launch_path(temporary.path()).unwrap_or(Cow::Borrowed(temporary.path()));
            command
                .current_dir(cwd.as_ref())
                .env("TEMP", temp.as_ref())
                .env("TMP", temp.as_ref());
        }
        #[cfg(not(windows))]
        command
            .current_dir(&cwd)
            .env("TEMP", temporary.path())
            .env("TMP", temporary.path());
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(0x08000000 | 0x00000004);
        let mut child = command.spawn()?;
        #[cfg(windows)]
        let job = match Job::attach_and_resume(&child) {
            Ok(job) => job,
            Err(error) => {
                let _ = child.start_kill();
                return Err(error);
            }
        };
        let (errors, failures) = mpsc::unbounded_channel();
        let stdout = child.stdout.take().map(|stream| {
            pipe(
                stream,
                lines,
                errors.clone(),
                if metadata { 8 * 1024 * 1024 } else { 65536 },
                metadata.then_some(8 * 1024 * 1024),
            )
        });
        let stderr = child.stderr.take().map(|stream| {
            pipe(
                stream,
                diagnostics,
                errors,
                65536,
                metadata.then_some(512 * 1024),
            )
        });
        Ok(Self {
            child,
            readers: [stdout, stderr],
            failures,
            #[cfg(windows)]
            job: std::sync::Arc::new(job),
            temporary: Some(temporary),
        })
    }
    pub fn id(&self) -> Option<u32> {
        self.child.id()
    }
    #[cfg(windows)]
    pub(crate) fn private_input_client(
        &self,
    ) -> impl Fn(u32) -> bool + Send + Sync + 'static + use<> {
        let job = self.job.clone();
        move |id| job.contains(id)
    }
    pub async fn wait(&mut self) -> io::Result<std::process::ExitStatus> {
        let status = tokio::select! {
            status=self.child.wait()=>status?,
            signal=self.failures.recv()=>{
                if signal.is_some(){self.terminate_tree()?;}
                self.child.wait().await?
            }
        };
        for reader in &mut self.readers {
            if let Some(handle) = reader {
                // Await by reference: a canceled select must not detach a reader
                // or lose its error when wait is polled again.
                let result = handle.await.map_err(io::Error::other)?;
                *reader = None;
                result?;
            }
        }
        self.clean_temporary()?;
        Ok(status)
    }
    fn clean_temporary(&mut self) -> io::Result<()> {
        if let Some(temporary) = self.temporary.take() {
            temporary
                .finish()
                .map_err(|_| io::Error::other("probe_cleanup_failed"))?;
        }
        Ok(())
    }
    fn terminate_tree(&mut self) -> io::Result<()> {
        #[cfg(windows)]
        self.job.terminate()?;
        #[cfg(not(windows))]
        self.child.start_kill()?;
        Ok(())
    }
    pub async fn cancel(&mut self) -> io::Result<()> {
        self.terminate_tree()?;
        for handle in self.readers.iter_mut().filter_map(Option::take) {
            handle.abort();
        }
        self.child.wait().await?;
        self.clean_temporary()
    }
}

#[cfg(windows)]
fn engine_launch_path(path: &Path) -> io::Result<std::borrow::Cow<'_, Path>> {
    use std::{
        borrow::Cow,
        ffi::OsString,
        os::windows::ffi::{OsStrExt, OsStringExt},
        path::PathBuf,
    };
    use windows::{Win32::Storage::FileSystem::GetShortPathNameW, core::PCWSTR};

    const MAX_PATH: usize = 260;
    if path.as_os_str().encode_wide().count() < MAX_PATH {
        return Ok(Cow::Borrowed(path));
    }
    let source = path
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    let mut buffer = [0; MAX_PATH];
    let length = unsafe { GetShortPathNameW(PCWSTR(source.as_ptr()), Some(&mut buffer)) } as usize;
    let unavailable = || io::Error::other("engine_work_path_too_long");
    if length == 0 || length >= buffer.len() {
        return Err(unavailable());
    }
    let shorter = PathBuf::from(OsString::from_wide(&buffer[..length]));
    if shorter.canonicalize().ok().as_deref() != Some(path) {
        return Err(unavailable());
    }
    Ok(Cow::Owned(shorter))
}
impl Drop for ManagedProcess {
    fn drop(&mut self) {
        let _ = self.terminate_tree();
        for handle in self.readers.iter().flatten() {
            handle.abort();
        }
    }
}
fn pipe<T: tokio::io::AsyncRead + Unpin + Send + 'static>(
    stream: T,
    sender: mpsc::Sender<String>,
    errors: mpsc::UnboundedSender<()>,
    line_limit: usize,
    total_limit: Option<usize>,
) -> tokio::task::JoinHandle<io::Result<()>> {
    tokio::spawn(async move {
        let result = forward(stream, sender, line_limit, total_limit).await;
        if result.is_err() {
            let _ = errors.send(());
        }
        result
    })
}
async fn forward<T: tokio::io::AsyncRead + Unpin>(
    stream: T,
    sender: mpsc::Sender<String>,
    line_limit: usize,
    total_limit: Option<usize>,
) -> io::Result<()> {
    let mut stream = BufReader::new(stream);
    let mut total = 0_usize;
    loop {
        let mut line = Vec::new();
        let read = tokio::io::AsyncReadExt::take(&mut stream, (line_limit + 1) as u64)
            .read_until(b'\n', &mut line)
            .await?;
        if read == 0 {
            return Ok(());
        }
        total = total
            .checked_add(read)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "engine_output_too_large"))?;
        let truncated = line.len() > line_limit;
        if total_limit.is_some_and(|limit| total > limit || truncated) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "engine_output_too_large",
            ));
        }
        if truncated {
            let ended = line.last() == Some(&b'\n');
            line.truncate(line_limit);
            if !ended {
                loop {
                    let bytes = stream.fill_buf().await?;
                    if bytes.is_empty() {
                        break;
                    }
                    let newline = bytes.iter().position(|byte| *byte == b'\n');
                    let consumed = newline.map_or(bytes.len(), |index| index + 1);
                    stream.consume(consumed);
                    if newline.is_some() {
                        break;
                    }
                }
            }
            if let Err(error) = std::str::from_utf8(&line)
                && error.error_len().is_none()
            {
                line.truncate(error.valid_up_to());
            }
        }
        let text = String::from_utf8(line).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "engine_output_invalid_utf8")
        })?;
        if sender.send(text.trim_end().into()).await.is_err() {
            return Ok(());
        }
    }
}

#[cfg(windows)]
struct Job(windows::Win32::Foundation::HANDLE);
#[cfg(windows)]
unsafe impl Send for Job {}
#[cfg(windows)]
// The handle stays open until the last owner drops it. Job queries and termination
// are Windows operations that may use the same handle from different threads.
unsafe impl Sync for Job {}
#[cfg(windows)]
impl Job {
    fn contains(&self, id: u32) -> bool {
        use windows::Win32::{
            Foundation::CloseHandle,
            System::{JobObjects::IsProcessInJob, Threading::*},
        };
        unsafe {
            let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) else {
                return false;
            };
            let mut member = windows::core::BOOL::default();
            let verified = IsProcessInJob(process, Some(self.0), &mut member);
            let _ = CloseHandle(process);
            verified.is_ok() && member.as_bool()
        }
    }

    fn attach_and_resume(child: &Child) -> io::Result<Self> {
        use windows::{
            Win32::{
                Foundation::{CloseHandle, HANDLE},
                System::{Diagnostics::ToolHelp::*, JobObjects::*, Threading::*},
            },
            core::PCWSTR,
        };
        unsafe {
            let job = Self(CreateJobObjectW(None, PCWSTR::null()).map_err(io::Error::other)?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                &limits as *const _ as _,
                std::mem::size_of_val(&limits) as u32,
            )
            .map_err(io::Error::other)?;
            let handle = HANDLE(
                child
                    .raw_handle()
                    .ok_or_else(|| io::Error::other("process handle missing"))?,
            );
            AssignProcessToJobObject(job.0, handle).map_err(io::Error::other)?;
            let snapshot =
                CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0).map_err(io::Error::other)?;
            let mut entry = THREADENTRY32 {
                dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
                ..Default::default()
            };
            let mut valid = Thread32First(snapshot, &mut entry).is_ok();
            let mut resumed = false;
            while valid {
                if Some(entry.th32OwnerProcessID) == child.id()
                    && let Ok(thread) = OpenThread(THREAD_SUSPEND_RESUME, false, entry.th32ThreadID)
                {
                    resumed = ResumeThread(thread) != u32::MAX;
                    let _ = CloseHandle(thread);
                    if resumed {
                        break;
                    }
                }
                valid = Thread32Next(snapshot, &mut entry).is_ok();
            }
            let _ = CloseHandle(snapshot);
            if !resumed {
                return Err(io::Error::other("cannot resume attached process"));
            }
            Ok(job)
        }
    }
    fn terminate(&self) -> io::Result<()> {
        unsafe {
            windows::Win32::System::JobObjects::TerminateJobObject(self.0, 1)
                .map_err(io::Error::other)
        }
    }
}
#[cfg(windows)]
impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

use std::{io, path::Path, process::Stdio};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::{Child, Command},
    sync::mpsc,
};

pub struct ManagedProcess {
    child: Child,
    #[cfg(windows)]
    _job: Job,
}

impl ManagedProcess {
    pub fn spawn(
        exe: &Path,
        args: &[String],
        cwd: &Path,
        lines: mpsc::Sender<String>,
    ) -> io::Result<Self> {
        let mut command = Command::new(exe);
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
        command
            .args(args)
            .current_dir(&cwd)
            .env("TEMP", &temporary)
            .env("TMP", &temporary)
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
        if let Some(stdout) = child.stdout.take() {
            pipe(stdout, lines.clone());
        }
        if let Some(stderr) = child.stderr.take() {
            pipe(stderr, lines);
        }
        Ok(Self {
            child,
            #[cfg(windows)]
            _job: job,
        })
    }
    pub fn id(&self) -> Option<u32> {
        self.child.id()
    }
    pub async fn wait(&mut self) -> io::Result<std::process::ExitStatus> {
        self.child.wait().await
    }
    pub async fn cancel(&mut self) -> io::Result<()> {
        #[cfg(windows)]
        self._job.terminate()?;
        #[cfg(not(windows))]
        self.child.start_kill()?;
        self.child.wait().await.map(|_| ())
    }
}

fn pipe<T: tokio::io::AsyncRead + Unpin + Send + 'static>(stream: T, sender: mpsc::Sender<String>) {
    tokio::spawn(async move {
        let mut stream = BufReader::new(stream);
        loop {
            let mut line = Vec::new();
            // Drain overlong lines without allowing a child to grow memory without bound.
            let read = tokio::io::AsyncReadExt::take(&mut stream, 65537)
                .read_until(b'\n', &mut line)
                .await;
            match read {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if line.len() > 65536 {
                        break;
                    }
                }
            }
            if sender
                .send(String::from_utf8_lossy(&line).trim_end().to_owned())
                .await
                .is_err()
            {
                break;
            }
        }
    });
}

#[cfg(windows)]
struct Job(windows::Win32::Foundation::HANDLE);
#[cfg(windows)]
unsafe impl Send for Job {}
#[cfg(windows)]
impl Job {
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

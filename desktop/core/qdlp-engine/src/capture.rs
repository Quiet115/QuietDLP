use crate::process::ManagedProcess;
use std::{io, path::Path, process::ExitStatus, time::Duration};
use tokio::sync::mpsc;

/// Bounded UTF-8 metadata, with diagnostics on a separate channel.
pub(crate) async fn metadata(
    engine: &Path,
    args: &[String],
    work: &Path,
    budget: Duration,
    mut diagnostic: impl FnMut(&str),
) -> io::Result<(ExitStatus, String)> {
    let (out, mut stdout) = mpsc::channel(8);
    let (err, mut stderr) = mpsc::channel(16);
    let mut child = ManagedProcess::spawn_metadata(engine, args, work, out, err)?;
    let operation = async {
        let mut text = String::new();
        let mut reading_out = true;
        let mut reading_err = true;
        let status = loop {
            tokio::select! {
                line=stdout.recv(),if reading_out=>if let Some(line)=line{text.push_str(&line);text.push('\n');}else{reading_out=false;},
                line=stderr.recv(),if reading_err=>if let Some(line)=line{diagnostic(&line);}else{reading_err=false;},
                result=child.wait()=>break result?,
            }
        };
        while let Ok(line) = stdout.try_recv() {
            text.push_str(&line);
            text.push('\n');
        }
        while let Ok(line) = stderr.try_recv() {
            diagnostic(&line);
        }
        Ok((status, text))
    };
    match tokio::time::timeout(budget, operation).await {
        Ok(result) => result,
        Err(_) => {
            child.cancel().await?;
            Err(io::Error::new(io::ErrorKind::TimedOut, "metadata_timeout"))
        }
    }
}

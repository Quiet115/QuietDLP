use crate::process::ManagedProcess;
use std::{io, path::Path, process::ExitStatus, time::Duration};
use tokio::sync::mpsc;

/// Bounded UTF-8 metadata, with diagnostics on a separate channel.
pub(crate) async fn metadata(
    engine: &Path,
    args: &[String],
    work: &Path,
    budget: Duration,
    diagnostic: impl FnMut(&str),
) -> io::Result<(ExitStatus, String)> {
    run(
        engine,
        args,
        work,
        budget,
        diagnostic,
        (true, |_| async { Ok(()) }),
    )
    .await
}

#[cfg(windows)]
pub(crate) async fn private_metadata(
    engine: &Path,
    args: &[String],
    work: &Path,
    budget: Duration,
    (input, cookies): (
        crate::private_input::PrivateInput,
        Option<crate::private_input::PrivateInput>,
    ),
    diagnostic: impl FnMut(&str),
) -> io::Result<(ExitStatus, String)> {
    run(
        engine,
        args,
        work,
        budget,
        diagnostic,
        (true, |child: &ManagedProcess| {
            let allowed = child.private_input_client();
            async move {
                let cookie_delivery = async {
                    if let Some(cookies) = cookies {
                        cookies.deliver(&allowed).await?;
                    }
                    Ok(())
                };
                tokio::try_join!(input.deliver(&allowed), cookie_delivery)?;
                Ok(())
            }
        }),
    )
    .await
}

#[cfg(windows)]
pub(crate) async fn video_metadata(
    engine: &Path,
    args: &[String],
    work: &Path,
    budget: Duration,
    input: crate::private_input::PrivateInput,
    diagnostic: impl FnMut(&str),
) -> io::Result<(ExitStatus, String)> {
    run(
        engine,
        args,
        work,
        budget,
        diagnostic,
        (false, |child: &ManagedProcess| {
            input.deliver_repeated(child.private_input_client())
        }),
    )
    .await
}

async fn run<Input: std::future::Future<Output = io::Result<()>>>(
    engine: &Path,
    args: &[String],
    work: &Path,
    budget: Duration,
    mut diagnostic: impl FnMut(&str),
    (finish_input, prepare_input): (bool, impl FnOnce(&ManagedProcess) -> Input),
) -> io::Result<(ExitStatus, String)> {
    let (out, mut stdout) = mpsc::channel(8);
    let (err, mut stderr) = mpsc::channel(16);
    let mut child = ManagedProcess::spawn_metadata(engine, args, work, out, err)?;
    let input = prepare_input(&child);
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
    let combined = async {
        tokio::pin!(operation, input);
        tokio::select! {
            biased;
            result = &mut input => {
                result?;
                if !finish_input {
                    return Err(io::Error::other("session_transport_unavailable"));
                }
                operation.await
            }
            result = &mut operation => {
                let (status, text) = result?;
                if finish_input && status.success() {
                    return Err(io::Error::other("session_transport_unavailable"));
                }
                Ok((status, text))
            }
        }
    };
    match tokio::time::timeout(budget, combined).await {
        Ok(Ok(result)) => Ok(result),
        Ok(Err(error)) => {
            child.cancel().await?;
            Err(error)
        }
        Err(_) => {
            child.cancel().await?;
            Err(io::Error::new(io::ErrorKind::TimedOut, "metadata_timeout"))
        }
    }
}

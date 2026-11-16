use qdlp_engine::process::ManagedProcess;
use std::path::Path;
use tokio::sync::mpsc;
#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        eprintln!("run-engine <engine> <working-directory> <arguments...>");
        std::process::exit(2);
    }
    let (tx, mut rx) = mpsc::channel(128);
    let pump = tokio::spawn(async move {
        while let Some(line) = rx.recv().await {
            println!("{line}");
        }
    });
    let mut child =
        ManagedProcess::spawn(Path::new(&args[0]), &args[2..], Path::new(&args[1]), tx).unwrap();
    if let Ok(after) = std::env::var("QDLP_CANCEL_AFTER_MS") {
        tokio::select! {
            result = child.wait() => { assert!(result.unwrap().success()); },
            () = tokio::time::sleep(std::time::Duration::from_millis(after.parse().unwrap())) => { child.cancel().await.unwrap(); }
        }
    } else {
        assert!(child.wait().await.unwrap().success());
    }
    pump.await.unwrap();
}

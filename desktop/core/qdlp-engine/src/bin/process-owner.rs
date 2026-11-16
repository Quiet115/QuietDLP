use qdlp_engine::process::ManagedProcess;
use std::{
    io::{self, Write},
    path::Path,
};
#[tokio::main]
async fn main() {
    let engine = std::env::args().nth(1).expect("test engine path");
    let (tx, mut rx) = tokio::sync::mpsc::channel(16);
    let mut child = ManagedProcess::spawn(
        Path::new(&engine),
        &["tree".into()],
        &std::env::current_dir().unwrap(),
        tx,
    )
    .unwrap();
    println!("ENGINE:{}", child.id().unwrap());
    io::stdout().flush().unwrap();
    if let Some(line) = rx.recv().await {
        println!("{line}");
        io::stdout().flush().unwrap();
    }
    let _ = child.wait().await;
}

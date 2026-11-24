use qdlp_core::media::Quality;
use qdlp_engine::queue::{Queue, State};
use std::{path::PathBuf, time::Duration};
#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    assert!(
        (3..=4).contains(&args.len()),
        "queue-run <engine> <isolated-data> <url> [output-directory]"
    );
    let data = PathBuf::from(&args[1]);
    let destination = args
        .get(3)
        .map(PathBuf::from)
        .unwrap_or_else(|| data.join("outputs"));
    let queue = Queue::open(
        data.join("state"),
        destination.clone(),
        PathBuf::from(&args[0]),
        1,
    )
    .unwrap();
    let id = queue.enqueue(&args[2], Quality::default()).unwrap();
    for _ in 0..600 {
        if let Some(item) = queue.items().iter().find(|item| item.id == id)
            && matches!(item.state, State::Done | State::Failed)
        {
            println!("{}", serde_json::to_string(item).unwrap());
            assert_eq!(item.state, State::Done, "queue error: {:?}", item.message);
            queue.shutdown().await;
            let reopened =
                Queue::open(data.join("state"), destination, PathBuf::from(&args[0]), 1).unwrap();
            assert!(
                reopened
                    .items()
                    .iter()
                    .any(|row| row.id == id && row.state == State::Done)
            );
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    queue.shutdown().await;
    panic!("queue verification timed out");
}

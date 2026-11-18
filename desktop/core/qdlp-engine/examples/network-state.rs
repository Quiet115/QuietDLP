//! Read-only adapter exercise. Never print connection names, interface IDs or addresses.
fn main() -> std::io::Result<()> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let monitor = qdlp_engine::network::NetworkMonitor::start(move |state| {
        let _ = sender.send(state);
    })?;
    let state = receiver
        .recv_timeout(std::time::Duration::from_secs(10))
        .map_err(|_| std::io::Error::other("network_monitor_timeout"))?;
    monitor.shutdown()?;
    println!(
        "{}",
        serde_json::json!({"state":state,"initialEventObserved":true,"subscriptionStopped":true})
    );
    Ok(())
}

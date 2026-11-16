use std::{
    env,
    io::{self, Write},
    process::Command,
    thread,
    time::Duration,
};
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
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
    } else if args.first().is_some_and(|s| s == "large-line") {
        let length = args[1].parse::<usize>().unwrap();
        println!("{}", serde_json::json!({"payload":"x".repeat(length)}));
        println!("END");
    } else if args.first().is_some_and(|s| s == "temp") {
        println!(
            "{}",
            serde_json::json!({"temp":env::var("TEMP").unwrap_or_default(),"tmp":env::var("TMP").unwrap_or_default()})
        );
    } else {
        for n in 0..=100 {
            println!("{{\"percent\":{n}}}");
            io::stdout().flush().unwrap();
            thread::sleep(Duration::from_millis(5));
        }
    }
}

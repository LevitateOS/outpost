use std::{thread, time::Duration};

fn main() {
    if std::env::var_os("OUTPOST_EXAMPLE_CRASH").is_some() {
        std::process::exit(42);
    }
    loop {
        thread::sleep(Duration::from_secs(3600));
    }
}

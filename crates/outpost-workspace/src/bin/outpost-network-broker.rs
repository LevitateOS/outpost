use std::env;

fn main() {
    if let Err(error) = run() {
        eprintln!("outpost-network-broker: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let expected_uid = env::var("OUTPOST_NETWORK_BROKER_UID")
        .map_err(|_| "missing expected broker UID")?
        .parse::<u32>()?;
    outpost_workspace::network::serve(expected_uid)?;
    Ok(())
}

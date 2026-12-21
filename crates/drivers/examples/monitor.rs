//! Prints every event of a driver, to check a keyboard without the app.
//! Run it with `cargo run -p keyglance-drivers --example monitor -- [driver]`, where the driver is `zsa` unless
//! you name another. Set `RUST_LOG=debug` for more detail.

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let name = std::env::args().nth(1).unwrap_or_else(|| "zsa".to_owned());
    let Some(events) = keyglance_drivers::start(&name) else {
        let names: Vec<_> = keyglance_drivers::names().collect();
        eprintln!("There is no driver {name}. The drivers are {}.", names.join(", "));
        std::process::exit(1);
    };
    for event in events {
        println!("{event:?}");
    }
}

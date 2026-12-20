//! Prints every event of the ZSA driver, to check a keyboard without the app.
//! Run it with `cargo run -p keyglance-drivers --example monitor`, and set `RUST_LOG=debug` for more detail.

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let events = keyglance_drivers::start("zsa").expect("the zsa driver is registered");
    for event in events {
        println!("{event:?}");
    }
}

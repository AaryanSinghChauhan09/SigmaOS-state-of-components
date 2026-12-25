//! SigmaOS-state-of-components — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

use sigmaos_state_of_components_lib::{Component, ComponentLifecycle};

fn main() {
    let mut component = Component::new();
    if let Err(e) = component.init().and_then(|_| component.run()) {
        eprintln!("SigmaOS-state-of-components: {e}");
        std::process::exit(1);
    }
    println!("SigmaOS-state-of-components: ok");
}

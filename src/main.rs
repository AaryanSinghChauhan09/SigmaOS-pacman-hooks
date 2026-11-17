//! SigmaOS-pacman-hooks — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

use sigmaos_pacman_hooks_lib::Component;

fn main() {
    let mut component = Component::new();
    if let Err(e) = component.init().and_then(|_| component.run()) {
        eprintln!("SigmaOS-pacman-hooks: {e}");
        std::process::exit(1);
    }
    println!("SigmaOS-pacman-hooks: ok");
}

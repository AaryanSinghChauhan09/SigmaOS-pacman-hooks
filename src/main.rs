//! pacman-hooks — pacman hook runner CLI.

use pacman_hooks::{parse_hook_text, plan_execution, Operation, TransactionEvent};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("parse") => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("hook.hook");
            match std::fs::read_to_string(path) {
                Ok(t) => match parse_hook_text(&t, path) {
                    Ok(h) => println!(
                        "hook: {} ops={:?} exec={:?}",
                        h.name, h.trigger.operations, h.action.exec
                    ),
                    Err(e) => {
                        eprintln!("hooks: {e}");
                        std::process::exit(1);
                    }
                },
                Err(e) => {
                    eprintln!("hooks: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("plan") => {
            let text = "[Trigger]\nOperation = PreTransaction\n\n[Action]\nExec = /bin/echo $1\n";
            let h = parse_hook_text(text, "demo.hook").unwrap();
            let ev = TransactionEvent::PreTransaction {
                packages: vec!["linux".into()],
            };
            let plans = plan_execution(&[h], &ev);
            for p in plans {
                println!("{}: {}", p.hook, p.argv.join(" "));
            }
        }
        _ => eprintln!("usage: pacman-hooks <parse <file>|plan>"),
    }
    let _ = Operation::PreTransaction;
}

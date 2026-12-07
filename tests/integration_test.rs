//! Integration tests for sigmaos-pacman-hooks.

use pacman_hooks::*;

#[test]
fn test_hook_lifecycle() {
    let text = "[Trigger]\nOperation = PostInstall\nType = Target\nTarget = usr/lib/\n\n[Action]\nDescription = ldconfig\nExec = /sbin/ldconfig\n";
    let h = parse_hook_text(text, "ldconfig.hook").unwrap();
    let ev = TransactionEvent::Install {
        pkgname: "foo".into(),
        files: vec!["usr/lib/libfoo.so".into()],
    };
    assert!(matches_trigger(&h, &ev));
    let plans = plan_execution(&[h], &ev);
    assert_eq!(plans.len(), 1);
    assert!(plans[0].argv[0].contains("ldconfig"));
}

#[test]
fn test_scan_dir() {
    let dir = std::env::temp_dir().join("pacman-hooks-test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.hook"),
        "[Trigger]\nOperation = PreTransaction\n\n[Action]\nExec = /bin/true\n",
    )
    .unwrap();
    let hooks = scan_hooks_dir(&dir).unwrap();
    assert_eq!(hooks.len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

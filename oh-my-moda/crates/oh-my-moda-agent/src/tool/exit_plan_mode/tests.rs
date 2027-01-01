//! SA-203：計畫檔只建立新檔。

use super::*;

/// 舊的 `-1.md` 與指向別處的 `-2.md` 都不動，新計畫寫到 `-3.md`。
#[cfg(unix)]
#[test]
fn existing_names_are_never_reused() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_str().unwrap();
    std::fs::write(tmp.path().join("victim"), "keep").unwrap();
    std::fs::write(tmp.path().join("s-1.md"), "old").unwrap();
    std::os::unix::fs::symlink(tmp.path().join("victim"), tmp.path().join("s-2.md")).unwrap();
    let state = PlanModeState::new(PermissionMode::Plan);
    let tool = ExitPlanMode::new(Arc::new(Settings::default()), state, "s".into(), PlanSeq::default());
    let written = tool.write_plan_file(dir, "new").unwrap();
    assert_eq!(written, format!("{dir}/s-3.md"));
    let read = |name: &str| std::fs::read_to_string(tmp.path().join(name)).unwrap();
    assert_eq!([read("s-1.md"), read("victim"), read("s-3.md")], ["old", "keep", "new"]);
}

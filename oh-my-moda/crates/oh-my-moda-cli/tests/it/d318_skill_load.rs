//! D-318：互動模式的 `/skill load`、`/skill remove` 對之後的命令仍有效。

use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::json;

/// 送出一行輸入，等到 `shown` 第 `n` 次出現。
fn enter(tui: &mut Tui, input: &str, shown: &str, n: usize) {
    tui.send(&format!("{input}\r"));
    tui.wait_count(shown, n);
}

#[test]
fn d318_loaded_skills_last_for_the_session() {
    let sb = Sandbox::new();
    for name in ["note-a", "note-b"] {
        let dir = sb.path("home/more").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), format!("---\nname: {name}\ndescription: d\n---\nBODY-{name}\n")).unwrap();
    }
    sb.settings(json!({"skills": {"paths": [sb.path("home/more")]}}));
    let (_stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);

    // 對照：載入前清單是空的
    enter(&mut tui, "/skill list", "No skills loaded", 1);
    enter(&mut tui, "/skill load note-a", "Skill 'note-a' loaded successfully", 1);
    enter(&mut tui, "/skill load note-b", "Skill 'note-b' loaded successfully", 1);
    enter(&mut tui, "/skill list", "Loaded skills: note-a, note-b", 1);
    enter(&mut tui, "/skill load note-a", "Skill 'note-a' is already loaded", 1);
    enter(&mut tui, "/skill note-a", "BODY-note-a", 1);

    enter(&mut tui, "/skill remove note-a", "Skill 'note-a' unloaded successfully", 1);
    enter(&mut tui, "/skill list", "Loaded skills: note-b", 1);
    enter(&mut tui, "/skill remove note-a", "Skill 'note-a' is not loaded", 1);
    enter(&mut tui, "/skill remove note-b", "Skill 'note-b' unloaded successfully", 1);
    enter(&mut tui, "/skill list", "No skills loaded", 2);
}

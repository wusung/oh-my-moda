//! SA-344 第 2 批（REQ-069 FR-069-17、AC-069-18）：`ommd purge` 刪除會話的工具輸出存檔。
#![cfg(unix)]

use crate::sa344_support::{can_write_anyway, shown, Sandbox, SESSIONS};
use std::fs::{self, Permissions};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;

/// `<id>/tool-results/` 內的一份存檔。
fn save(sb: &Sandbox, id: &str) -> PathBuf {
    sb.write(&format!("{SESSIONS}/{id}/tool-results/bash-{id}.txt"), "OUTPUT")
}

fn session_dir(sb: &Sandbox, id: &str) -> PathBuf {
    sb.path(SESSIONS).join(id)
}

fn has_record(sb: &Sandbox, id: &str) -> bool {
    sb.path(SESSIONS).join(format!("{id}.json")).exists()
}

/// AC-069-18：存檔與連結刪除，連結的目標與其他專案的存檔不變；預覽與實際刪除一致。
#[test]
fn ac_069_18_saved_output_goes_with_its_session() {
    let sb = Sandbox::new();
    let [a, sub, other] = [(1, "work/app"), (2, "work/app/sub"), (3, "work/app-2")].map(|(n, cwd)| sb.seed_session(n, cwd));
    let saved = [&a, &sub, &other].map(|id| save(&sb, id));
    let outside = sb.write("outside/secret.txt", "KEEP");
    symlink(&outside, session_dir(&sb, &a).join("tool-results/link.txt")).unwrap();
    symlink(sb.path("outside"), session_dir(&sb, &a).join("tool-results/dir")).unwrap();
    let (app, before) = (sb.text("work/app"), sb.snapshot());

    let dry = sb.purge(&[&app, "--dry-run"]);
    assert_eq!(sb.snapshot(), before);
    for (id, listed) in [(&a, true), (&sub, true), (&other, false)] {
        assert_eq!(dry.contains(session_dir(&sb, id).join("tool-results").to_str().unwrap()), listed, "{id}：{dry}");
    }
    assert!(dry.contains("2 item(s) would be deleted"), "與會話同屬一個項目：{dry}");

    let out = sb.purge(&[&app, "-y"]);
    assert!(out.contains("2/2 item(s) deleted") && !out.contains("did not create"), "{out}");
    assert!([&a, &sub].iter().all(|id| !session_dir(&sb, id).exists() && !has_record(&sb, id)));
    assert_eq!(fs::read_to_string(&outside).unwrap(), "KEEP");
    assert_eq!(fs::read_to_string(&saved[2]).unwrap(), "OUTPUT");
    assert!(has_record(&sb, &other));
}

/// 不是 ommd 建立的檔案保留並列出位置；`<id>` 是符號連結時不進入。
#[test]
fn other_files_are_kept_and_named() {
    let sb = Sandbox::new();
    let (mixed, linked) = (sb.seed_session(1, "work/app"), sb.seed_session(2, "work/app"));
    let saved = save(&sb, &mixed);
    let notes = sb.write(&format!("{SESSIONS}/{mixed}/tool-results/notes.md"), "mine");
    let mine = sb.write(&format!("{SESSIONS}/{mixed}/mine.txt"), "mine");
    let elsewhere = sb.write(&format!("elsewhere/tool-results/bash-{linked}.txt"), "KEEP");
    symlink(sb.path("elsewhere"), session_dir(&sb, &linked)).unwrap();
    let app = sb.text("work/app");
    for args in [[app.as_str(), "--dry-run"], [&app, "-y"]] {
        let out = sb.purge(&args);
        for id in [&mixed, &linked] {
            let line = format!("Not deleted: files that ommd did not create in {}", session_dir(&sb, id).display());
            assert_eq!(out.matches(&line).count(), 1, "{args:?}：{out}");
        }
    }
    assert!(!saved.exists() && !has_record(&sb, &mixed) && !has_record(&sb, &linked));
    assert!(notes.exists() && mine.exists() && elsewhere.exists());
}

/// 沒有會話紀錄的存檔：`purge <path>` 保留並計數，`--all` 刪除。只有使用者檔案的目錄一律不動。
#[test]
fn output_without_a_session_needs_all() {
    let sb = Sandbox::new();
    let orphan = "00000001-0000-4000-8000-000000000000";
    let saved = save(&sb, orphan);
    let mine = sb.write(&format!("{SESSIONS}/00000002-0000-4000-8000-000000000000/mine.txt"), "mine");
    let named = sb.write(&format!("{SESSIONS}/notes/tool-results/bash-{orphan}.txt"), "mine");

    // 沒有可刪除的項目（孤兒會話只有輸出，無紀錄檔；只能由 --all 刪除）→ 結束碼 1（SA-069）。
    let out = sb.run(&[&sb.text("work/app"), "-y"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        shown(&out).contains("Kept 1 session(s)") && shown(&out).contains("1 without a record"),
        "{out:?}"
    );
    assert!(saved.exists());

    let out = sb.purge(&["--all", "-y"]);
    assert!(out.contains("1/1 item(s) deleted"), "{out}");
    assert!(!session_dir(&sb, orphan).exists());
    assert!(mine.exists() && named.exists());
}

/// 會話同時有 `tool-results` 與 `subagents`：`--dry-run` 兩個位置都列出且不改檔案，
/// `-y` 之後 `<id>` 目錄不存在；另一個專案的會話不變。
#[test]
fn subagents_and_tool_results_are_purged_together() {
    let sb = Sandbox::new();
    let [a, other] = [(1, "work/app"), (2, "work/app-2")].map(|(n, cwd)| sb.seed_session(n, cwd));
    save(&sb, &a);
    sb.write(&format!("{SESSIONS}/{a}/subagents/agent-{a}.jsonl"), "SUB");
    let other_tool = save(&sb, &other);
    let app = sb.text("work/app");
    let before = sb.snapshot();

    let dry = sb.purge(&[&app, "--dry-run"]);
    assert_eq!(sb.snapshot(), before, "dry-run 不改檔案");
    assert!(
        dry.contains(session_dir(&sb, &a).join("tool-results").to_str().unwrap()),
        "{dry}"
    );
    assert!(
        dry.contains(session_dir(&sb, &a).join("subagents").to_str().unwrap()),
        "{dry}"
    );
    assert!(!dry.contains(session_dir(&sb, &other).join("tool-results").to_str().unwrap()), "{dry}");

    let out = sb.purge(&[&app, "-y"]);
    assert!(out.contains("1/1 item(s) deleted"), "與會話同屬一個項目：{out}");
    assert!(!session_dir(&sb, &a).exists(), "{out}");
    assert!(!has_record(&sb, &a));
    // other project unchanged
    assert!(session_dir(&sb, &other).exists());
    assert_eq!(fs::read_to_string(&other_tool).unwrap(), "OUTPUT");
    assert!(has_record(&sb, &other));
}

/// 存檔刪不掉時保留紀錄檔，下次 purge 仍找得到。
#[test]
fn failed_removal_keeps_the_record() {
    let sb = Sandbox::new();
    let (bad, good) = (sb.seed_session(1, "work/app"), sb.seed_session(2, "work/app"));
    let saved = save(&sb, &bad);
    let dir = saved.parent().unwrap();
    fs::set_permissions(dir, Permissions::from_mode(0o555)).unwrap();
    let skip = can_write_anyway(dir);
    let app = sb.text("work/app");
    let out = sb.run(&[&app, "-y"]);
    fs::set_permissions(dir, Permissions::from_mode(0o700)).unwrap();
    if skip {
        return;
    }
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains(dir.to_str().unwrap()), "{out:?}");
    assert!(saved.exists() && has_record(&sb, &bad) && !has_record(&sb, &good));

    sb.purge(&[&app, "-y"]);
    assert!(!session_dir(&sb, &bad).exists() && !has_record(&sb, &bad));
}

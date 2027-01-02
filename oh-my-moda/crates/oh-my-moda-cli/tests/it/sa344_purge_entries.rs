//! SA-344 第 2 批（REQ-069 FR-069-16、AC-069-17）：`ommd purge` 移除 `~/.ommd.json` 的專案條目與信任紀錄。
#![cfg(unix)]

use crate::sa344_support::{can_write_anyway, mode, shown, Sandbox, SECRET, STATE, TRUST};
use serde_json::{json, Value};
use std::fs::{self, File, Permissions};
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const BACKUP: &str = "home/.ommd.json.purge.bak";
const ASKS_AGAIN: &str = "asks again whether to trust";
const STAYS_TRUSTED: &str = "so this folder stays trusted";

/// 等到 `done`；逾時就失敗。
fn wait_for(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !done() {
        assert!(Instant::now() < deadline, "逾時：{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// 上層、本身、下層、名稱相近的資料夾，加上註解、空行與相對路徑。
fn seed_trust(sb: &Sandbox) -> String {
    let [work, app, sub, app2] = ["work", "work/app", "work/app/sub", "work/app-2"].map(|p| sb.text(p));
    let list = format!("# {SECRET} {app}\n\n{work}\n{app}\n{sub}\nwork/app\n{app2}");
    sb.write(TRUST, &list);
    fs::set_permissions(sb.path(TRUST), Permissions::from_mode(0o644)).unwrap();
    list
}

/// AC-069-17：兩個檔案都只少了 `app`；專案路徑帶結尾斜線、`..` 或經由符號連結時相同。
#[test]
fn ac_069_17_only_the_project_itself_is_removed() {
    for target in ["work/app", "work/app/", "work/app-2/../app", "link"] {
        let sb = Sandbox::new();
        symlink(sb.path("work/app"), sb.path("link")).unwrap();
        let mut state = sb.seed_state(&["work", "work/app", "work/app/sub", "work/app-2"]);
        let list = seed_trust(&sb);
        let original = fs::read(sb.path(STATE)).unwrap();
        let before = sb.snapshot();
        let (target, app) = (sb.text(target), sb.text("work/app"));

        let dry = sb.purge(&[&target, "--dry-run"]);
        assert_eq!(sb.snapshot(), before, "--dry-run 不得改動檔案");
        for item in ["(~/.ommd.json entry)", "(trusted folder)", "2 item(s) would be deleted", STAYS_TRUSTED, "1 project entry in ~/.ommd.json"] {
            assert!(dry.contains(item), "{target} 缺 {item:?}：{dry}");
        }

        let out = sb.purge(&[&target, "-y"]);
        assert!(out.contains("2/2 item(s) deleted"), "{out}");
        state["projects"].as_object_mut().unwrap().remove(&app).unwrap();
        assert_eq!(sb.state(), state, "{target}");
        assert_eq!(fs::read_to_string(sb.path(TRUST)).unwrap(), list.replacen(&format!("\n{app}\n"), "\n", 1), "{target}");
        assert_eq!(fs::read(sb.path(BACKUP)).unwrap(), original);
        assert_eq!([STATE, BACKUP, TRUST].map(|f| mode(&sb.path(f))), [0o600; 3]);
        assert!(out.contains(&format!("Backup of ~/.ommd.json: {}", sb.text(BACKUP))), "{out}");

        // 再執行一次：沒有可刪除的項目 → 結束碼 1、完整訊息，檔案與備份都不變（SA-069）。
        let after = sb.snapshot();
        let out = sb.run(&[&target, "-y"]);
        assert_eq!(out.status.code(), Some(1), "{target}：{out:?}");
        let text = shown(&out);
        assert!(text.contains("No ommd project data found"), "{target}：{text}");
        assert_eq!(sb.snapshot(), after);
        assert!(!sb.path("home/.ommd.json.purge.bak.1").exists());
    }
}

/// `--all`：清空 `projects`，移除所有絕對路徑的行；其他鍵、註解與其他行不變。
#[test]
fn all_removes_every_entry_and_folder() {
    let sb = Sandbox::new();
    let mut state = sb.seed_state(&["work/app", "work/app-2", "gone"]);
    seed_trust(&sb);
    let before = sb.snapshot();
    let dry = sb.purge(&["--all", "--dry-run"]);
    assert_eq!(sb.snapshot(), before);
    assert!(dry.contains("7 item(s) would be deleted") && dry.contains(ASKS_AGAIN), "{dry}");
    let gone = sb.text("gone");
    assert!(dry.contains(&format!("Would remove .ommd.json entry from ~/.ommd.json for {gone}")), "{dry}");

    let out = sb.purge(&["--all", "-y"]);
    assert!(out.contains("2/2 item(s) deleted"), "{out}");
    state["projects"] = json!({});
    assert_eq!(sb.state(), state);
    assert_eq!(fs::read_to_string(sb.path(TRUST)).unwrap(), format!("# {SECRET} {}\n\nwork/app\n", sb.text("work/app")));
}

/// `-i` 逐項詢問：只移除答 y 的；`--all -i` 對每個條目與資料夾各問一次。
#[test]
fn interactive_removes_only_what_was_approved() {
    let ask = |sb: &Sandbox, args: &[&str], answers: &str| {
        let mut child = sb.command(".", args).stdin(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(answers.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success() && !shown(&out).contains(SECRET), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let sb = Sandbox::new();
    sb.seed_state(&["work/app", "work/app-2"]);
    let app = sb.text("work/app");
    sb.write(TRUST, &format!("{app}\n"));
    let state = fs::read(sb.path(STATE)).unwrap();
    let out = ask(&sb, &["purge", &app, "-i"], "n\ny\n");
    assert_eq!(out.matches("[y/N]").count(), 2, "{out}");
    assert_eq!(fs::read(sb.path(STATE)).unwrap(), state, "答 n：逐位元組不變");
    assert!(!sb.path(BACKUP).exists());
    assert_eq!(fs::read_to_string(sb.path(TRUST)).unwrap(), "");

    let app2 = sb.text("work/app-2");
    sb.write(TRUST, &format!("{app}\n{app2}\n"));
    let out = ask(&sb, &["purge", "--all", "-i"], "y\nn\nn\ny\n");
    assert_eq!(out.matches("[y/N]").count(), 4, "{out}");
    assert!(out.contains("2/4 item(s) deleted"), "{out}");
    assert_eq!(sb.state_projects(), ["work/app-2"]);
    assert_eq!(fs::read_to_string(sb.path(TRUST)).unwrap(), format!("{app}\n"));
}

/// AC-069-17、FR-069-10：檔案無法解析時整個命令停止，什麼都不刪；修好後照常刪除。
#[test]
fn unusable_files_stop_before_anything_is_deleted() {
    let sb = Sandbox::new();
    let app = sb.text("work/app");
    let good = sb.seed_state(&["work/app"]).to_string();
    seed_trust(&sb);
    sb.seed_session(1, "work/app");
    sb.write("home/.claude.json", &json!({"projects": {&app: {}}}).to_string());
    let id = "00000002-0000-4000-8000-000000000000";
    let job = json!({"id": id, "short_id": &id[..8], "status": "stopped", "created_unix": 1, "cwd": app, "agent_type": "default", "argv": []});
    sb.write(&format!("home/.moda/background-sessions/{id}.json"), &job.to_string());
    for content in ["{ bad", "", "[]", r#"{"projects": []}"#] {
        sb.write(STATE, content);
        let before = sb.snapshot();
        for args in [[app.as_str(), "-y"], [&app, "--dry-run"], ["--all", "-y"]] {
            let out = sb.run(&args);
            assert_eq!(out.status.code(), Some(1), "{content:?} {args:?}：{out:?}");
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stderr.contains(&sb.text(STATE)) && stderr.contains("nothing was deleted"), "{stderr}");
            assert_eq!(sb.snapshot(), before, "{content:?} {args:?}");
        }
        assert!(!sb.path(BACKUP).exists());
    }

    sb.write(STATE, &good);
    fs::rename(sb.path(TRUST), sb.path("list")).unwrap();
    fs::create_dir(sb.path(TRUST)).unwrap();
    let before = sb.snapshot();
    assert_eq!(sb.run(&[&app, "-y"]).status.code(), Some(1), "信任清單無法讀取");
    assert_eq!(sb.snapshot(), before);

    fs::remove_dir(sb.path(TRUST)).unwrap();
    fs::rename(sb.path("list"), sb.path(TRUST)).unwrap();
    let out = sb.purge(&[&app, "-y"]);
    assert!(out.contains("5/5 item(s) deleted"), "{out}");
}

/// 寫不進去時原檔不變、結束碼 1，其他項目照常處理。
#[test]
fn a_failed_write_keeps_the_file() {
    let sb = Sandbox::new();
    sb.seed_state(&["work/app"]);
    let app = sb.text("work/app");
    sb.write(TRUST, &format!("{app}\n"));
    let real = sb.path("ro/state.json");
    fs::create_dir(sb.path("ro")).unwrap();
    fs::rename(sb.path(STATE), &real).unwrap();
    symlink(&real, sb.path(STATE)).unwrap();
    let before = fs::read(&real).unwrap();
    fs::set_permissions(sb.path("ro"), Permissions::from_mode(0o555)).unwrap();
    let skip = can_write_anyway(&sb.path("ro"));
    let out = sb.run(&[&app, "-y"]);
    fs::set_permissions(sb.path("ro"), Permissions::from_mode(0o755)).unwrap();
    if skip {
        return;
    }
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(fs::read(&real).unwrap(), before);
    assert!(!sb.path(BACKUP).exists(), "沒有改動就不留備份");
    assert_eq!(fs::read_to_string(sb.path(TRUST)).unwrap(), "");

    // 對照：可以寫入時更新目標，連結仍在。
    sb.purge(&[&app, "-y"]);
    assert_eq!(fs::read_link(sb.path(STATE)).unwrap(), real);
    assert!(sb.state_projects().is_empty());
}

/// 專案目錄已不存在：以原路徑清除（照 CC）。沒有資料的路徑與空字串都是錯誤，不得改成清除目前目錄。
#[test]
fn a_removed_project_directory_can_still_be_purged() {
    let sb = Sandbox::new();
    sb.seed_state(&["work/gone", "work/gone-2", "work/app"]);
    let gone = sb.text("work/gone");
    sb.write(TRUST, &format!("{gone}\n{gone}-2\n"));
    let (own, other) = (sb.seed_session(1, "work/gone/sub"), sb.seed_session(2, "work/gone-2"));
    let record = |id: &str| sb.path(&format!("home/.moda/sessions/{id}.json"));

    let before = sb.snapshot();
    for path in [sb.text("work/none"), String::new()] {
        let out = sb.command("work/app", &["purge", &path, "-y"]).output().unwrap();
        assert!(!out.status.success(), "{path:?}：{out:?}");
        assert!(path.is_empty() || String::from_utf8_lossy(&out.stderr).contains("No ommd project data found"), "{out:?}");
        assert_eq!(sb.snapshot(), before);
    }

    let out = sb.purge(&[&gone, "-y"]);
    assert!(out.contains("3/3 item(s) deleted"), "{out}");
    assert_eq!(sb.state_projects(), ["work/app", "work/gone-2"]);
    assert_eq!(fs::read_to_string(sb.path(TRUST)).unwrap(), format!("{gone}-2\n"));
    assert!(!record(&own).exists() && record(&other).exists());

    // 對照：不給路徑時才是目前目錄。
    assert!(sb.command("work/app", &["purge", "-y"]).output().unwrap().status.success());
    assert_eq!(sb.state_projects(), ["work/gone-2"]);
}

/// git worktree：只移除它自己的條目；信任記在主 checkout，保留並說明。
#[test]
fn a_worktree_does_not_affect_its_main_checkout() {
    let sb = Sandbox::new();
    let git = |args: &[&str]| {
        let mut cmd = Command::new("git");
        cmd.current_dir(sb.path("work/app")).args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"]).args(args);
        cmd.env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1");
        assert!(cmd.output().unwrap().status.success(), "{args:?}");
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "init"]);
    git(&["worktree", "add", "-q", "-b", "side", "../wt"]);
    sb.seed_state(&["work/app", "work/wt"]);
    let (app, wt) = (sb.text("work/app"), sb.text("work/wt"));
    sb.write(TRUST, &format!("{app}\n"));

    let out = sb.purge(&[&wt, "-y"]);
    assert!(out.contains("1/1 item(s) deleted") && out.contains(STAYS_TRUSTED) && !out.contains(ASKS_AGAIN), "{out}");
    assert_eq!(sb.state_projects(), ["work/app"]);
    assert_eq!(fs::read_to_string(sb.path(TRUST)).unwrap(), format!("{app}\n"));

    let out = sb.purge(&[&app, "-y"]);
    assert!(out.contains(ASKS_AGAIN) && !out.contains(STAYS_TRUSTED), "{out}");
    assert!(sb.state_projects().is_empty() && fs::read_to_string(sb.path(TRUST)).unwrap().is_empty());
}

/// 其他行程持有鎖、正在改寫時，purge 等待並保留對方的更新。
#[test]
fn purge_keeps_updates_made_while_it_waits() {
    let sb = Sandbox::new();
    let mut state = sb.seed_state(&["work/app"]);
    let (app, app2) = (sb.text("work/app"), sb.text("work/app-2"));
    sb.write(TRUST, &format!("{app}\n"));
    let id = sb.seed_session(1, "work/app");
    let (home, config) = (File::open(sb.path("home")).unwrap(), File::open(sb.path("home/.config/ommd")).unwrap());
    home.lock().unwrap();
    config.lock().unwrap();

    let child = sb.command(".", &["purge", &app, "-y"]).spawn().unwrap();
    // 會話先刪除；刪完之後 purge 已讀過兩個檔案，正在等鎖。
    wait_for("刪除會話", || !sb.path(&format!("home/.moda/sessions/{id}.json")).exists());
    assert_eq!(sb.state(), state, "等鎖期間不得改寫");
    state["projects"][&app2] = json!({"mcpServers": {"theirs": {"command": "x"}}});
    fs::write(sb.path(STATE), state.to_string()).unwrap();
    home.unlock().unwrap();
    wait_for("移除 ~/.ommd.json 的條目", || !sb.state_projects().contains(&"work/app".to_string()));
    fs::OpenOptions::new().append(true).open(sb.path(TRUST)).unwrap().write_all(format!("{app2}\n").as_bytes()).unwrap();
    config.unlock().unwrap();

    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    state["projects"].as_object_mut().unwrap().remove(&app);
    assert_eq!(sb.state(), state);
    assert_eq!(fs::read_to_string(sb.path(TRUST)).unwrap(), format!("{app2}\n"));
}

/// 多個 `ommd mcp add` 與 purge 同時改寫 `~/.ommd.json`：每一筆都在，只少了被清除的專案。
#[test]
fn concurrent_mcp_add_and_purge_lose_nothing() {
    let sb = Sandbox::new();
    sb.seed_state(&["work/app"]);
    let app = sb.text("work/app");
    let names: Vec<String> = (0..8).map(|n| format!("srv{n}")).collect();
    let mut children = Vec::new();
    for (n, name) in names.iter().enumerate() {
        children.push(sb.command("work/app-2", &["mcp", "add", name, "true"]).spawn().unwrap());
        if n == 3 {
            children.push(sb.command(".", &["purge", &app, "-y"]).spawn().unwrap());
        }
    }
    for child in children {
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    assert_eq!(sb.state_projects(), ["work/app-2"]);
    let state: Value = sb.state();
    let added: Vec<&String> = state["projects"][sb.text("work/app-2")]["mcpServers"].as_object().unwrap().keys().collect();
    assert_eq!(added, names.iter().collect::<Vec<_>>());
}

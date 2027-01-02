//! SA-089（REQ-069 FR-069-12～14、AC-069-10～13）：purge 刪除 ommd 自己的會話與計畫檔；
//! D-170：`--all -i` 逐一詢問 `~/.claude.json` 的專案條目。
//!
//! purge 會刪除使用者資料：一律經 [`Sandbox::command`] 執行，環境清空，HOME 與會話目錄都在暫存目錄。
#![cfg(unix)]

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::time::Duration;
use crate::common;

const REMINDER: &str = "still running";

struct Sandbox {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    port: u16,
}

impl Sandbox {
    fn new() -> Self {
        let tmp = tempfile::Builder::new().prefix("ommd-sa089-").tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        for dir in ["home/.moda/sessions", "home/.moda/plans", "app/sub", "app-2"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("managed.json"), "{}").unwrap();
        Self { _tmp: tmp, root, port: common::start_echo_mock() }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    fn sessions(&self) -> PathBuf {
        self.path("home/.moda/sessions")
    }

    fn command(&self, cwd: &str, args: &[&str]) -> Command {
        let home = self.path("home").canonicalize().unwrap();
        let tmp = std::env::temp_dir().canonicalize().unwrap();
        assert!(home.starts_with(&tmp) && home != tmp, "HOME 不在暫存目錄：{}", home.display());
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.path(cwd))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", home)
            .env("OMMD_SESSIONS_DIR", self.sessions())
            .env("OMMD_MEMORY_DIR", self.path("memory"))
            .env("OMMD_TMPDIR", "/dev/null")
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "stub")
            .env("NO_PROXY", "127.0.0.1")
            .env("LC_ALL", "C.UTF-8")
            .args(args);
        cmd
    }

    fn run(&self, cwd: &str, args: &[&str], input: &str) -> Output {
        let mut cmd = self.command(cwd, args);
        let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        child.wait_with_output().unwrap()
    }

    /// 執行 purge 並要求成功，回傳 stdout。
    fn purge(&self, args: &[&str], input: &str) -> String {
        let out = self.run(".", &[&["purge"], args].concat(), input);
        assert!(out.status.success(), "{args:?}：{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn write(&self, rel: &str, content: &str) -> PathBuf {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }

    /// 直接寫入一個會話（紀錄檔與逐字稿），回傳 id。
    fn seed(&self, n: u32, cwd: &Path) -> String {
        let id = uuid(n);
        let record = json!({"id": id, "created_unix": 1, "last_used_unix": 1, "runs": 1, "cwd": cwd});
        self.write(&format!("home/.moda/sessions/{id}.json"), &record.to_string());
        self.write(&format!("home/.moda/sessions/{id}.messages.jsonl"), "{}\n");
        id
    }

    /// 會話目錄的檔名與內容。
    fn session_files(&self) -> BTreeMap<String, Vec<u8>> {
        files_in(&self.sessions())
    }

    fn has_session(&self, id: &str) -> bool {
        let files = self.session_files();
        let found = [".json", ".messages.jsonl"].map(|ext| files.contains_key(&format!("{id}{ext}")));
        assert_eq!(found[0], found[1], "紀錄檔與逐字稿應一起保留或刪除：{id}");
        found[0]
    }
}

fn uuid(n: u32) -> String {
    format!("{n:08x}-0000-4000-8000-000000000000")
}

fn files_in(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let entries = fs::read_dir(dir).unwrap().flatten();
    entries.map(|e| (e.file_name().into_string().unwrap(), fs::read(e.path()).unwrap())).collect()
}

fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// `--dry-run` 列出的檔案（每行一個絕對路徑）。
fn listed(out: &str, dir: &Path) -> Vec<String> {
    let prefix = format!("{}/", dir.display());
    let mut names: Vec<String> =
        out.lines().filter_map(|l| l.trim().strip_prefix(&prefix)).filter(|n| !n.contains(' ')).map(str::to_string).collect();
    names.sort();
    names
}

// AC-069-10、FR-069-12 (a)：含子目錄，不含名稱相近的專案。
#[test]
fn ac_069_10_deletes_real_sessions_of_the_project_only() {
    let sb = Sandbox::new();
    for (cwd, prompt) in [("app", "SECRET-ONE"), ("app/sub", "SECRET-TWO"), ("app-2", "OTHER")] {
        let out = sb.run(cwd, &["-p", prompt], "");
        assert!(out.status.success(), "{out:?}");
    }
    let before = sb.session_files();
    assert_eq!(before.len(), 6, "{:?}", before.keys());
    let is_other = |name: &str| {
        let id = name.split('.').next().unwrap();
        String::from_utf8_lossy(&before[&format!("{id}.messages.jsonl")]).contains("OTHER")
    };
    let expected: BTreeMap<_, _> = before.clone().into_iter().filter(|(name, _)| is_other(name)).collect();
    assert_eq!(expected.len(), 2);

    let app = sb.path("app");
    let dry = sb.purge(&[text(&app), "--dry-run"], "");
    assert_eq!(sb.session_files(), before, "--dry-run 不得刪除");
    let deleted: Vec<String> = before.keys().filter(|n| !expected.contains_key(*n)).cloned().collect();
    assert_eq!(listed(&dry, &sb.sessions()), deleted, "清單與實際刪除一致：{dry}");
    assert!(dry.contains("Dry-run: 2 item(s)") && dry.contains(REMINDER) && dry.contains("scratchpad"), "{dry}");

    let out = sb.purge(&[text(&app), "-y"], "");
    assert!(out.contains("2/2 item(s) deleted") && out.contains(REMINDER), "{out}");
    assert_eq!(sb.session_files(), expected);
}

// FR-069-12 (a)：cwd 目錄已不存在時以字面正規化比對；經符號連結記錄的 cwd 解析後比對。
#[test]
fn sessions_match_by_normalized_cwd() {
    let sb = Sandbox::new();
    std::os::unix::fs::symlink(sb.path("app"), sb.path("link")).unwrap();
    let root = &sb.root;
    let inside = ["app", "app/", "app/gone", "app-2/../app/gone", "link/sub"].map(|p| root.join(p));
    let outside = ["app-2", "app-gone", "app/../app-2/gone", "app/gone/../../other", "."].map(|p| root.join(p));
    let seed = |cwds: &[PathBuf], from: u32| -> Vec<String> {
        cwds.iter().zip(from..).map(|(cwd, n)| sb.seed(n, cwd)).collect()
    };
    let (inside, outside) = (seed(&inside, 1), seed(&outside, 100));

    sb.purge(&[text(&sb.path("link")), "-y"], "");

    assert!(inside.iter().all(|id| !sb.has_session(id)), "{:?}", sb.session_files().keys());
    assert!(outside.iter().all(|id| sb.has_session(id)), "{:?}", sb.session_files().keys());
}

/// 四種無法判定歸屬的會話檔，加上不是會話的檔案。
fn seed_undetermined(sb: &Sandbox) {
    for (name, content) in [
        (format!("{}.json", uuid(1)), json!({"id": uuid(1), "runs": 1}).to_string()),
        (format!("{}.messages.jsonl", uuid(1)), "{}\n".into()),
        (format!("{}.json", uuid(2)), "{ bad".into()),
        (format!("{}.messages.jsonl", uuid(3)), "{}\n".into()),
        (format!("{}.json", uuid(4)), json!({"cwd": "relative/app"}).to_string()),
        ("notes.txt".into(), "mine".into()),
        ("usage-snapshot.json".into(), "{}".into()),
    ] {
        sb.write(&format!("home/.moda/sessions/{name}"), &content);
    }
}

// AC-069-11、FR-069-12 (b)(c)。
#[test]
fn ac_069_11_undetermined_sessions_are_kept_unless_all() {
    let sb = Sandbox::new();
    seed_undetermined(&sb);
    let own = sb.seed(9, &sb.path("app"));
    let mut expected = sb.session_files();
    expected.retain(|name, _| !name.starts_with(&own));

    for mode in ["--dry-run", "-y"] {
        let out = sb.purge(&[text(&sb.path("app")), mode], "");
        for line in ["Kept 4 session(s)", "2 without a usable working directory", "1 with an unreadable record", "1 without a record"] {
            assert!(out.contains(line), "{mode} 缺 {line:?}：{out}");
        }
    }
    assert_eq!(sb.session_files(), expected);
    // 沒有可刪除的項目時仍要說明保留了什麼，並以結束碼 1 結束（SA-069）。
    let out = sb.run(".", &["purge", text(&sb.path("app")), "-y"], "");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let shown = [&out.stdout, &out.stderr]
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .concat();
    assert!(shown.contains("No ommd project data found") && shown.contains("Kept 4 session(s)"), "{out:?}");

    let dry = sb.purge(&["--all", "--dry-run"], "");
    assert_eq!(sb.session_files(), expected);
    assert_eq!(listed(&dry, &sb.sessions()).len(), 5, "{dry}");
    let out = sb.purge(&["--all", "-y"], "");
    assert!(out.contains("4/4 item(s) deleted") && !out.contains("Kept "), "{out}");
    assert_eq!(sb.session_files().into_keys().collect::<Vec<_>>(), ["notes.txt", "usage-snapshot.json"]);
}

// FR-069-12 (f)：`-i` 每個會話詢問一次；答 n 的會話連同計畫檔都保留。
#[test]
fn interactive_asks_once_per_session() {
    for all in [false, true] {
        let sb = Sandbox::new();
        let ids = [1, 2, 3].map(|n| sb.seed(n, &sb.path("app")));
        for id in &ids {
            sb.write(&format!("home/.moda/plans/{id}-1.md"), "plan");
        }
        let app = sb.path("app");
        let target = if all { "--all" } else { text(&app) };

        let out = sb.purge(&[target, "-i"], "n\ny\n\n");

        assert_eq!(out.matches("[y/N]").count(), 3, "{out}");
        assert!(out.contains("1/3 item(s) deleted"), "{out}");
        assert_eq!(ids.each_ref().map(|id| sb.has_session(id)), [true, false, true], "all={all}");
        let plans: Vec<String> = files_in(&sb.path("home/.moda/plans")).into_keys().collect();
        assert_eq!(plans, [format!("{}-1.md", ids[0]), format!("{}-1.md", ids[2])]);
    }
}

// 逐字稿刪不掉時保留紀錄檔（下次 purge 仍找得到），其餘照常處理，結束碼非零。
#[test]
fn failed_transcript_keeps_the_record() {
    let sb = Sandbox::new();
    let (bad, good) = (sb.seed(1, &sb.path("app")), sb.seed(2, &sb.path("app")));
    let transcript = sb.sessions().join(format!("{bad}.messages.jsonl"));
    fs::remove_file(&transcript).unwrap();
    fs::create_dir(&transcript).unwrap();

    let out = sb.run(".", &["purge", text(&sb.path("app")), "-y"], "");

    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains(text(&transcript)), "{out:?}");
    assert!(sb.sessions().join(format!("{bad}.json")).exists());
    assert!(!sb.sessions().join(format!("{good}.json")).exists());
}

// 會話目錄讀不到時不得回報成功，也不刪除其他資料。
#[test]
fn unreadable_sessions_dir_stops_before_deleting() {
    let sb = Sandbox::new();
    fs::remove_dir(sb.sessions()).unwrap();
    sb.write("home/.moda/sessions", "not a directory");
    let app = sb.path("app");
    let registry = sb.write("home/.claude.json", &json!({"projects": {text(&app): {}}}).to_string());
    let before = fs::read(&registry).unwrap();
    for args in [vec!["purge", text(&app), "-y"], vec!["purge", "--all", "-y"]] {
        let out = sb.run(".", &args, "");
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("nothing was deleted"), "{out:?}");
        assert_eq!(fs::read(&registry).unwrap(), before);
    }
}

// AC-069-12、FR-069-12 (d)(e)：執行中的會話一併刪除；會話繼續後重建含 cwd 的紀錄檔。
#[test]
fn ac_069_12_running_session_recreates_its_record() {
    let sb = Sandbox::new();
    let mut child = sb
        .command("app", &["--interactive", "--prompt-suggestions", "false"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().unwrap();
    std::thread::spawn(move || BufReader::new(stdout).split(b'\n').flatten().try_for_each(|l| tx.send(l)));
    // stub 回覆收到的訊息；逐字稿有助手回覆＝這一輪已結束。
    let transcript_with = |needle: &str| {
        (0..600).any(|_| {
            std::thread::sleep(Duration::from_millis(50));
            sb.session_files().iter().any(|(name, data)| {
                let data = String::from_utf8_lossy(data);
                name.ends_with(".jsonl") && data.lines().any(|l| l.contains("assistant") && l.contains(needle))
            })
        })
    };

    writeln!(stdin, "FIRST-MESSAGE").unwrap();
    assert!(transcript_with("FIRST-MESSAGE"), "第一輪沒有完成");
    let names: Vec<String> = sb.session_files().into_keys().collect();
    let app = sb.path("app");
    let out = sb.purge(&[text(&app), "-y"], "");
    assert!(out.contains(REMINDER), "{out}");
    assert!(sb.session_files().is_empty(), "{:?}", sb.session_files().keys());

    writeln!(stdin, "SECOND-MESSAGE").unwrap();
    assert!(transcript_with("SECOND-MESSAGE"), "purge 後會話應可繼續");
    let files = sb.session_files();
    assert_eq!(files.keys().cloned().collect::<Vec<_>>(), names, "同一個會話");
    let record: Value = serde_json::from_slice(&files[&names[0]]).unwrap();
    assert_eq!(record["cwd"], text(&app));
    assert!(!String::from_utf8_lossy(&files[&names[1]]).contains("FIRST-MESSAGE"), "不得寫回已清除的內容");

    drop(stdin);
    assert!(child.wait().unwrap().success());
    let screen: Vec<Vec<u8>> = rx.iter().collect();
    assert!(String::from_utf8_lossy(&screen.concat()).contains("SECOND-MESSAGE"));
    sb.purge(&[text(&app), "-y"], "");
    assert!(sb.session_files().is_empty());
}

// AC-069-13、FR-069-14。
#[test]
fn ac_069_13_plan_files_follow_their_session() {
    let sb = Sandbox::new();
    let (a, b) = (sb.seed(1, &sb.path("app")), sb.seed(2, &sb.path("app-2")));
    let kept = [format!("{b}-1.md"), format!("{a}-notes.md"), format!("{a}.md"), format!("{}-1.md", uuid(3)), "notes-1.md".into()];
    for name in kept.iter().chain(&[format!("{a}-1.md"), format!("{a}-12.md")]) {
        sb.write(&format!("home/.moda/plans/{name}"), "plan");
    }
    let checkpoint = sb.write("home/.moda/checkpoints/c.json", "{}");
    let mut kept = kept.to_vec();
    kept.sort();

    let dry = sb.purge(&[text(&sb.path("app")), "--dry-run"], "");
    assert_eq!(listed(&dry, &sb.path("home/.moda/plans")), [format!("{a}-1.md"), format!("{a}-12.md")], "{dry}");
    let out = sb.purge(&[text(&sb.path("app")), "-y"], "");

    assert_eq!(files_in(&sb.path("home/.moda/plans")).into_keys().collect::<Vec<_>>(), kept);
    assert!(checkpoint.exists());
    for text in [&dry, &out] {
        assert!(text.contains(".moda/checkpoints") && text.contains(".moda/paste-cache"), "{text}");
        assert!(!text.contains("plansDirectory"), "沒有自訂目錄時不提：{text}");
    }
}

// FR-069-14 (b)：自訂 plansDirectory 的檔案不刪，只說明位置；設定取自被清除的專案。
#[test]
fn ac_069_13_custom_plans_directory_is_kept() {
    let sb = Sandbox::new();
    let id = sb.seed(1, &sb.path("app"));
    sb.write("app/.claude/settings.json", &json!({"permissions": {"plansDirectory": "my-plans"}}).to_string());
    let plan = sb.write(&format!("app/my-plans/{id}-1.md"), "plan");

    for mode in ["--dry-run", "-y"] {
        let out = sb.purge(&[text(&sb.path("app")), mode], "");
        assert!(out.contains("plansDirectory") && out.contains(text(&sb.path("app/my-plans"))), "{mode}：{out}");
        assert!(plan.exists());
    }
    assert!(!sb.has_session(&id));
}

// FR-069-14 (c)：說明仍留在本機的使用資料，不動檔案；任何檔案的內容都不印出。
#[test]
fn remaining_user_files_are_named_but_not_shown() {
    const MARKER: &str = "FAKE-KEY-MARKER";
    for all in [false, true] {
        let sb = Sandbox::new();
        let app = sb.path("app");
        sb.seed(1, &app);
        let server = json!({"command": "srv", "env": {"API_KEY": MARKER}});
        let state = json!({"projects": {text(&app): {"mcpServers": {"srv": server}}}});
        sb.write("home/.ommd.json", &state.to_string());
        sb.write("home/.config/ommd/trusted-folders", &format!("# {MARKER}\n{}\n", app.display()));
        let report = sb.write("home/.claude/usage-data/report.html", MARKER);
        let target = if all { "--all" } else { text(&app) };

        // 依序為：預覽、摘要、沒有可刪除的項目。計畫需要終端機，見 d155_subcommand_typeahead.rs。
        for (i, mode) in ["--dry-run", "-y", "-y"].iter().enumerate() {
            let args = ["purge", target, mode];
            let out = sb.run(".", &args, "");
            if i == 2 {
                // 第二個 -y：已無可刪除的項目。
                // 單一路徑 → 結束碼 1（SA-069）；--all 全無資料維持 0。
                if all {
                    assert!(out.status.success(), "{args:?}：{out:?}");
                    assert!(
                        String::from_utf8_lossy(&out.stdout).contains("No purgeable data found for any project."),
                        "{args:?}: {out:?}"
                    );
                } else {
                    assert_eq!(out.status.code(), Some(1), "{args:?}：{out:?}");
                    assert!(
                        String::from_utf8_lossy(&out.stderr).contains("No ommd project data found"),
                        "{args:?}: {out:?}"
                    );
                }
            } else {
                assert!(out.status.success(), "{args:?}：{out:?}");
            }
            let shown = [out.stdout, out.stderr].map(|b| String::from_utf8(b).unwrap()).concat();
            if i == 2 && !all {
                // Single path, no data, exit 1: print_remaining skipped to keep stdout empty (AC-069-05).
                for place in ["~/.claude/usage-data", "OMMD_USAGE_DATA_DIR"] {
                    assert_eq!(shown.matches(place).count(), 0, "{args:?} should not list {place}: {shown}");
                }
            } else {
                for place in ["~/.claude/usage-data", "OMMD_USAGE_DATA_DIR"] {
                    assert_eq!(shown.matches(place).count(), 1, "{args:?} should list {place} once: {shown}");
                }
            }
            assert!(!shown.contains(MARKER), "不得印出檔案內容：{shown}");
            assert_eq!(fs::read_to_string(&report).unwrap(), MARKER);
        }
    }
}

// D-170：`--all -i` 對每個條目各問一次，只移除答 y 的。
#[test]
fn d170_all_interactive_asks_for_each_project_entry() {
    for (answers, removed) in [("n\n\nn\n", 0), ("y\ny\ny\n", 3), ("n\ny\n\n", 1)] {
        let sb = Sandbox::new();
        let registry = json!({"numStartups": 7, "projects": {"/gone/a": {"x": 1}, "/gone/b": {"x": 2}, "/gone/c": {"x": 3}}});
        let path = sb.write("home/.claude.json", &registry.to_string());
        let before = fs::read(&path).unwrap();

        let out = sb.purge(&["--all", "-i"], answers);

        assert_eq!(out.matches("[y/N]").count(), 3, "{out}");
        assert!(out.contains(&format!("{removed}/3 item(s) deleted")), "{out}");
        let backup = sb.path("home/.claude.json.purge.bak");
        assert_eq!(backup.exists(), removed > 0, "{answers:?}");
        let mut expected = registry.clone();
        match removed {
            0 => assert_eq!(fs::read(&path).unwrap(), before, "逐位元組不變"),
            1 => drop(expected["projects"].as_object_mut().unwrap().remove("/gone/b")),
            _ => expected["projects"] = json!({}),
        }
        assert_eq!(serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap(), expected);
    }
}

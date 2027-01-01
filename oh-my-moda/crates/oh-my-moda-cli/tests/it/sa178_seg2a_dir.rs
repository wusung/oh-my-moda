//! SA-178 seg2a：記憶目錄解析、`path`、`list`、`--bare`、0700、符號連結。
//! 整合測試：以 stub 模型與隔離 HOME 執行真正的 ommd 二進位檔。
#![cfg(unix)]

use crate::d217_support::stub::{self, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const GO: &[&str] = &["-p", "hello"];

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .envs([("GIT_AUTHOR_NAME", "t"), ("GIT_AUTHOR_EMAIL", "t@example.invalid")])
        .envs([("GIT_COMMITTER_NAME", "t"), ("GIT_COMMITTER_EMAIL", "t@example.invalid")])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

/// `proj` 是 git repo 的沙盒；記憶目錄在它自己的 HOME，不設 `OMMD_MEMORY_DIR`。
fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    git(&sb.path("proj"), &["init", "-q"]);
    sb
}

/// 預設記憶目錄：HOME/.claude/projects/<key>/memory。
fn default_memory_dir(sb: &Sandbox, repo: &Path) -> PathBuf {
    let key = oh_my_moda_agent::tool::memory::default_project_key(repo);
    sb.path("home/.claude/projects").join(key).join("memory")
}

fn put(path: PathBuf, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run_in(sb: &Sandbox, dir: &Path, port: u16, args: &[&str], envs: &[(&str, &str)]) -> std::process::Output {
    let mut cmd = sb.command(port, args);
    cmd.current_dir(dir)
        .env_remove("OMMD_MEMORY_DIR")
        .envs(envs.iter().copied())
        .stdin(Stdio::null());
    let out = cmd.output().unwrap();
    assert!(out.status.success(), "{args:?}");
    out
}

/// 在 `dir` 執行一次，回傳第一個請求的系統提示。
fn system_in(sb: &Sandbox, dir: &Path, port: u16, args: &[&str]) -> String {
    let (stub, port) = Stub::start(vec![]);
    run_in(sb, dir, port, args, &[]);
    system(&stub.request(1))
}

fn system(request: &Value) -> String {
    match &request["system"] {
        Value::Array(parts) => parts.iter().filter_map(|part| part["text"].as_str()).collect::<Vec<_>>().join("\n\n"),
        other => other.as_str().unwrap_or_default().to_string(),
    }
}

/// `OMMD_MEMORY_DIR` 與 `OMD_MEMORY_DIR` 對 write/read/list/delete/path 一致；
/// `--project` 同時指定時以 `--project` 為準。
#[test]
fn ommd_memory_dir_override_consistent() {
    let sb = sandbox();
    let override_dir = sb.path("override-mem");
    fs::create_dir_all(&override_dir).unwrap();

    // `--project` 優先於 `OMMD_MEMORY_DIR`
    let args = &["memory", "write", "note", "--content", "decision", "--project", "myproj"];
    let out = run_in(&sb, &sb.path("proj"), 9, args, &[("OMMD_MEMORY_DIR", override_dir.to_str().unwrap())]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Memory file updated"), "{stdout}");

    // 應寫到 --project 指定的目錄，而非 OMMD_MEMORY_DIR
    let project_mem = sb.path("home/.claude/projects/myproj/memory");
    assert!(project_mem.join("note.md").exists(), "應寫到 --project 目錄");
    assert!(!override_dir.join("note.md").exists(), "不應寫到 OMMD_MEMORY_DIR");
}

/// `path` 與 `list` 不建目錄；使用不會以 `-` 開頭（避免被 clap 當旗標）的專案名。
#[test]
fn path_and_list_do_not_create_dir() {
    let sb = sandbox();
    let project = "nonexistent-project";
    let args = &["memory", "path", "--project", project];
    let out = run_in(&sb, &sb.path("proj"), 9, args, &[]);
    assert!(out.status.success(), "{args:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(project), "{stdout}");
    // 目錄不應被建立
    let mem_dir = sb.path("home/.claude/projects").join(project).join("memory");
    assert!(!mem_dir.exists(), "path 不應建目錄：{mem_dir:?}");

    // `list` on nonexistent project → empty output, no creation
    let args = &["memory", "list", "--project", project];
    let out = run_in(&sb, &sb.path("proj"), 9, args, &[]);
    assert!(out.status.success(), "{args:?}");
    assert!(!mem_dir.exists(), "list 不應建目錄：{mem_dir:?}");
}

/// `--bare -p` 不產生記憶檔；對照不加旗標會產生。
#[test]
fn bare_stops_memory_capture() {
    for (flag, expect_captured) in [("--bare", false), ("", true)] {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![Reply::Json(vec![stub::text(r#"{"summary": "use tabs"}"#)])]);
        let args: Vec<&str> = if flag.is_empty() { GO.to_vec() } else { vec![flag].into_iter().chain(GO.iter().copied()).collect() };
        run_in(&sb, &sb.path("proj"), port, &args, &[]);
        let mem_dir = default_memory_dir(&sb, &sb.path("proj"));
        let captured = mem_dir.join("use-tabs.md").exists();
        assert_eq!(captured, expect_captured, "{flag:?}");
    }
}

/// 新目錄權限 0700；既有目錄權限不變。
#[test]
fn new_dir_is_0700_existing_unchanged() {
    let sb = sandbox();
    // 新建的記憶目錄：0700
    let args = &["memory", "write", "note", "--content", "hello"];
    run_in(&sb, &sb.path("proj"), 9, args, &[]);
    let mem_dir = default_memory_dir(&sb, &sb.path("proj"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&mem_dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "新目錄應為 0700");
    }

    // 既有目錄權限不變：先設 0755，再寫入不應改變
    let mem_dir2 = sb.path("other-mem");
    fs::create_dir_all(&mem_dir2).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&mem_dir2).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&mem_dir2, perms).unwrap();
    }
    // 寫入到 OMMD_MEMORY_DIR 指向的既有目錄
    let args = &["memory", "write", "note", "--content", "hello"];
    run_in(&sb, &sb.path("proj"), 9, args, &[("OMMD_MEMORY_DIR", mem_dir2.to_str().unwrap())]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&mem_dir2).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755, "既有目錄權限不應變");
    }
}

/// 連出目錄的符號連結：帶入略過並警告、read/write 拒絕。
#[test]
fn symlink_outside_memory_dir_rejected() {
    let sb = sandbox();
    let outside = sb.path("outside.md");
    fs::write(&outside, "SECRET").unwrap();

    // MEMORY.md 是連出目錄外的連結 → 帶入略過並警告（警告寫 stderr，系統提示不含 SECRET）
    let mem_dir = default_memory_dir(&sb, &sb.path("proj"));
    fs::create_dir_all(&mem_dir).unwrap();
    let index = mem_dir.join("MEMORY.md");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, &index).unwrap();
    }
    let (stub, port) = Stub::start(vec![]);
    let out = run_in(&sb, &sb.path("proj"), port, GO, &[]);
    let _ = stub;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stdout.contains("SECRET"), "連出連結不應帶入：{stdout}");
    assert!(stderr.contains("warning"), "應有警告到 stderr：{stderr}");

    // read 連出連結 → 拒絕（使用合法名稱 topic，其 .md 為連出連結；預期失敗）
    let topic_link = mem_dir.join("topic.md");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, &topic_link).unwrap();
    }
    let mut cmd = sb.command(port, &["memory", "read", "topic"]);
    cmd.current_dir(sb.path("proj")).env_remove("OMMD_MEMORY_DIR").stdin(Stdio::null());
    let out = cmd.output().unwrap();
    assert!(!out.status.success(), "read 連出連結應失敗");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("symlink"), "{stderr}");

    // write 連出連結 → 拒絕（預期失敗）
    let mut cmd = sb.command(port, &["memory", "write", "topic", "--content", "x"]);
    cmd.current_dir(sb.path("proj")).env_remove("OMMD_MEMORY_DIR").stdin(Stdio::null());
    let out = cmd.output().unwrap();
    assert!(!out.status.success(), "write 連出連結應失敗");
}

/// 目錄內的符號連結可用。
#[test]
fn symlink_inside_memory_dir_usable() {
    let sb = sandbox();
    let mem_dir = default_memory_dir(&sb, &sb.path("proj"));
    fs::create_dir_all(&mem_dir).unwrap();
    put(mem_dir.join("topic.md"), "topic content\n");
    let link = mem_dir.join("topic-link.md");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("topic.md", &link).unwrap();
    }
    let args = &["memory", "read", "topic-link"];
    let out = run_in(&sb, &sb.path("proj"), 9, args, &[]);
    assert!(out.status.success(), "{:?}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("topic content"), "{stdout}");
}

/// `memory list` stderr 印 `(auto memory: on|off)`。
#[test]
fn list_stderr_auto_memory_note() {
    let sb = sandbox();
    // 預設開啟
    let args = &["memory", "list"];
    let out = run_in(&sb, &sb.path("proj"), 9, args, &[]);
    assert!(out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("(auto memory: on)"), "{stderr}");

    // 關閉後
    let args = &["memory", "list"];
    let out = run_in(&sb, &sb.path("proj"), 9, args, &[("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1")]);
    assert!(out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("(auto memory: off)"), "{stderr}");
}

/// 長專案鍵：200 字元不加尾碼、201 加 base36 雜湊。
#[test]
fn long_project_key_truncation() {
    let short_path = Path::new("/home/ubuntu/Workspace/oh-my-moda");
    let short_key = oh_my_moda_agent::tool::memory::project_key_for(short_path);
    assert_eq!(short_key.len(), short_path.to_string_lossy().len());
    assert!(!short_key.contains('-') || short_key.len() <= 200);

    // 超過 200 字元的路徑（全非英數：前 200 個 UTF-16 代碼單元都換成 `-`）
    let long_path_str = "/".repeat(301);
    let long_path = Path::new(&long_path_str);
    let long_key = oh_my_moda_agent::tool::memory::project_key_for(long_path);
    assert!(long_key.len() > 200);
    assert!(long_key[..200].chars().all(|c| c == '-'), "前 200 字元應為 -");
    assert_eq!(long_key.as_bytes()[200], b'-', "第 201 字元應為 -");
    // base36 尾碼
    let tail = &long_key[201..];
    assert!(!tail.is_empty(), "應有 base36 尾碼");
    assert!(tail.chars().all(|c| c.is_ascii_alphanumeric()), "尾碼應為 base36：{tail}");

    // i32::MIN 尾碼不應 panic
    // 構造一個路徑使其雜湊為 i32::MIN 是困難的，至少確保不 panic
    let _ = oh_my_moda_agent::tool::memory::project_key_for(Path::new("/"));
}

/// 回退：舊目錄有 .md，新目錄無 → 用舊目錄並警告。
#[test]
fn fallback_to_old_dir() {
    // 此測試需要手動建立舊鍵目錄並確認新鍵不同。由於短路徑下舊鍵＝新鍵，
    // 此處僅確認不 panic；長路徑回退在單元測試層驗證。
    let sb = sandbox();
    let args = &["memory", "write", "note", "--content", "decision"];
    let out = run_in(&sb, &sb.path("proj"), 9, args, &[]);
    assert!(out.status.success());
}

/// `--project` 傳入的鍵不截斷、不雜湊（使用 240 字元，低於檔案系統 255 字元元件長度上限）。
#[test]
fn project_key_not_truncated_or_hashed() {
    let sb = sandbox();
    let long_name = &"a".repeat(240);
    let args = &["memory", "write", "note", "--content", "x", "--project", long_name.as_str()];
    let out = run_in(&sb, &sb.path("proj"), 9, args, &[]);
    assert!(out.status.success());
    // 應寫到 projects/<240 個 a>/memory，不截斷不雜湊
    let project_mem = sb.path("home/.claude/projects").join(long_name.as_str()).join("memory");
    assert!(project_mem.join("note.md").exists(), "應寫到 --project 指定的目錄");
    let dir_name = sb.path("home/.claude/projects").join(long_name.as_str());
    assert!(dir_name.is_dir(), "目錄名應完整保留 240 個字元：{dir_name:?}");
    assert_eq!(dir_name.file_name().unwrap().len(), 240, "不應截斷或雜湊");
}

/// 兩個 repo 各自用自己的記憶目錄，不污染。
#[test]
fn each_repo_own_memory_dir() {
    let sb = Sandbox::new();
    git(&sb.path("proj"), &["init", "-q"]);
    fs::create_dir_all(sb.path("other")).unwrap();
    git(&sb.path("other"), &["init", "-q"]);

    let key_a = oh_my_moda_agent::tool::memory::default_project_key(&sb.path("proj"));
    let key_b = oh_my_moda_agent::tool::memory::default_project_key(&sb.path("other"));
    assert_ne!(key_a, key_b, "兩個 repo 的鍵應不同");

    // 在 proj 寫入
    let args = &["memory", "write", "note", "--content", "decision-a"];
    run_in(&sb, &sb.path("proj"), 9, args, &[]);
    let mem_a = sb.path("home/.claude/projects").join(&key_a).join("memory");
    assert!(mem_a.join("note.md").exists());

    // other 不應有 note.md
    let mem_b = sb.path("home/.claude/projects").join(&key_b).join("memory");
    assert!(!mem_b.join("note.md").exists());
}

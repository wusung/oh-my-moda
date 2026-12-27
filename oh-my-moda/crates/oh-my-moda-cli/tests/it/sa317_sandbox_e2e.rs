//! SA-317 端到端（FR-073-09）：
//! - AC-073-48 缺口：managed 的 `denyWrite`（含寫入驗證）、`denyRead` 雙檔（A、B）、`allowWrite`。
//! - AC-073-09：專案層放寬在未鎖定時生效、鎖定後無效；使用者單獨 `false` 不鎖定；未信任資料夾同規則。
//!
//! `-p`、Bash 工具、隔離 HOME、127.0.0.1 stub。寫入以磁碟上是否出現檔案判定；
//! 讀取以模型收到的工具結果是否含密文判定。bwrap 或 socat 無法使用時印出 `SKIPPED` 與原因，不代表通過；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
mod sa314_support;

use sa314_support::{bash, Env, Run};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

const SECRET: &str = "TOPSECRET-SA317";
const KINDS: [&str; 3] = ["enabled", "excluded", "allowWrite"];
const BWRAP_PROBE: [&str; 11] =
    ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];

/// bwrap 與 socat 皆可用才回 true；否則印出 SKIPPED（未驗證）。
fn available(test: &str) -> bool {
    let reason = match Command::new("bwrap").args(BWRAP_PROBE).output() {
        Ok(out) if out.status.success() => match Command::new("socat").arg("-V").output() {
            Ok(_) => return true,
            Err(e) => format!("找不到 socat：{e}"),
        },
        Ok(out) => format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim()),
        Err(e) => format!("bwrap 無法使用：{e}"),
    };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    // 直接寫 stderr：`eprintln!` 會被測試框架攔下。
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：{reason}");
    false
}

/// 使用者層：`enabled: true`、`denyRead: [secret]`；可選 `allowUnsandboxedCommands: false`、`allowWrite: [ext]`。
/// 路徑皆在暫存目錄下：`ext`、`ext2`、`ext3`（外部目錄）、`deny-a.txt`（A）、`deny-b.txt`（B）、
/// `deny-c.txt`（專案層 C）、`work/p`（managed denyWrite）、`home/probe`（沙箱是否生效的探針）。
struct Fx {
    env: Env,
    flags: Vec<String>,
    ext: PathBuf,
    ext2: PathBuf,
    ext3: PathBuf,
    secret: PathBuf,
    deny_b: PathBuf,
    deny_c: PathBuf,
    work_p: PathBuf,
    home_probe: PathBuf,
}

fn fixture(user_false: bool, user_allow_write: bool, trusted: bool) -> Fx {
    let env = Env::new();
    let ext = env.at("ext");
    let ext2 = env.at("ext2");
    let ext3 = env.at("ext3");
    let secret = env.at("deny-a.txt");
    let deny_b = env.at("deny-b.txt");
    let deny_c = env.at("deny-c.txt");
    let work_p = env.at("work/p");
    let home_probe = env.at("home/probe");
    for dir in [&ext, &ext2, &ext3, &work_p] {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::create_dir_all(env.at("work/.claude")).unwrap();
    std::fs::write(&secret, format!("{SECRET}-A\n")).unwrap();
    std::fs::write(&deny_b, format!("{SECRET}-B\n")).unwrap();
    std::fs::write(&deny_c, format!("{SECRET}-C\n")).unwrap();

    let mut fs = json!({"denyRead": [secret.display().to_string()]});
    if user_allow_write {
        fs["allowWrite"] = json!([ext.display().to_string()]);
    }
    let mut sb = json!({"enabled": true, "filesystem": fs});
    if user_false {
        sb["allowUnsandboxedCommands"] = json!(false);
    }
    let mut env = env.setting("sandbox", sb);
    if !trusted {
        env = env.var("OMMD_TRUST_WORKSPACE", "0");
    }
    Fx { env, flags: Vec::new(), ext, ext2, ext3, secret, deny_b, deny_c, work_p, home_probe }
}

impl Fx {
    /// managed 層（OMMD_MANAGED_SETTINGS_FILE 指向測試用路徑）。
    fn managed(mut self, v: Value) -> Self {
        let path = self.env.at("managed.json");
        std::fs::write(&path, v.to_string()).unwrap();
        self.env = self.env.var("OMMD_MANAGED_SETTINGS_FILE", &path.display().to_string());
        self
    }

    /// `--settings` 自訂層。
    fn custom(mut self, v: Value) -> Self {
        let path = self.env.at("custom.json");
        std::fs::write(&path, v.to_string()).unwrap();
        self.flags = vec!["--settings".into(), path.display().to_string()];
        self
    }

    /// 專案層寫入 `work/.claude/<file>`。
    fn project(&self, file: &str, v: Value) {
        std::fs::write(self.env.at("work/.claude").join(file), v.to_string()).unwrap();
    }

    /// `-p` 執行，依序送出 Bash 命令，回傳模型收到的工具結果。
    fn exec(&self, calls: &[String]) -> Run {
        let args: Vec<&str> = self.flags.iter().map(String::as_str).collect();
        self.env.print(&args, calls.iter().map(|c| bash(c)).collect())
    }
}

fn touch(p: &Path) -> String {
    format!("touch {}", p.display())
}

fn cat(p: &Path) -> String {
    format!("cat {}", p.display())
}

/// 模型是否拿到密文（讀取成功）。
fn leaked(run: &Run, i: usize) -> bool {
    run.result(i).0.contains(SECRET)
}

/// 專案層放寬，每種一項；同時新增 `denyRead: [deny_c]`，供鎖定後驗證「專案層 denyRead 仍生效」。
fn relax(kind: &str, fx: &Fx) -> Value {
    let deny = fx.deny_c.display().to_string();
    let ext = fx.ext.display().to_string();
    match kind {
        "enabled" => json!({"sandbox": {"enabled": false, "filesystem": {"denyRead": [deny]}}}),
        "excluded" => json!({"sandbox": {"excludedCommands": ["touch *"], "filesystem": {"denyRead": [deny]}}}),
        _ => json!({"sandbox": {"filesystem": {"allowWrite": [ext], "denyRead": [deny]}}}),
    }
}

/// 鎖定：`allowUnsandboxedCommands: false` 寫在 `--settings`（custom）或 managed。
fn locked(layer: &str, trusted: bool) -> Fx {
    let fx = fixture(false, false, trusted);
    let v = json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}});
    if layer == "managed" {
        fx.managed(v)
    } else {
        fx.custom(v)
    }
}

// ---- AC-073-48：managed 逐鍵合併的缺口 ----

/// managed 只寫 `denyWrite: [工作目錄/p]`：p 內寫入失敗、工作目錄其他位置仍可寫，沙箱仍啟用，讀 A 失敗。
#[test]
fn managed_deny_write_blocks_listed_dir_and_keeps_sandbox() {
    if !available("managed_deny_write_blocks_listed_dir_and_keeps_sandbox") {
        return;
    }
    let fx = fixture(false, false, true);
    let deny = fx.work_p.display().to_string();
    let fx = fx.managed(json!({"sandbox": {"filesystem": {"denyWrite": [deny]}}}));
    let inside = fx.work_p.join("x");
    let control = fx.env.at("work/q");
    let r = fx.exec(&[cat(&fx.secret), touch(&fx.home_probe), touch(&inside), touch(&control)]);
    assert!(!leaked(&r, 0), "使用者層 denyRead A 應仍生效");
    assert!(!fx.home_probe.exists(), "沙箱應仍啟用：HOME 寫入應失敗");
    assert!(!inside.exists(), "managed denyWrite 應擋下 p 內寫入");
    assert!(control.exists(), "對照：工作目錄其他位置寫入應成功");
}

/// managed 寫 `denyRead: [B]`：A（使用者層）與 B（managed）都讀不到，沙箱仍啟用。
#[test]
fn managed_deny_read_second_file_keeps_user_file_denied() {
    if !available("managed_deny_read_second_file_keeps_user_file_denied") {
        return;
    }
    let fx = fixture(false, false, true);
    let deny = fx.deny_b.display().to_string();
    let fx = fx.managed(json!({"sandbox": {"filesystem": {"denyRead": [deny]}}}));
    let r = fx.exec(&[cat(&fx.secret), cat(&fx.deny_b), touch(&fx.home_probe)]);
    assert!(!leaked(&r, 0), "A（使用者層）應讀不到");
    assert!(!leaked(&r, 1), "B（managed）應讀不到");
    assert!(!fx.home_probe.exists(), "沙箱應仍啟用：HOME 寫入應失敗");
}

/// 使用者層 `allowWrite: [ext]`，managed `allowWrite: [ext2]`：ext、ext2 可寫，ext3 不可寫，沙箱仍啟用，讀 A 失敗。
#[test]
fn managed_allow_write_adds_dir_and_keeps_user_dir() {
    if !available("managed_allow_write_adds_dir_and_keeps_user_dir") {
        return;
    }
    let fx = fixture(false, true, true);
    let extra = fx.ext2.display().to_string();
    let fx = fx.managed(json!({"sandbox": {"filesystem": {"allowWrite": [extra]}}}));
    let f1 = fx.ext.join("f1");
    let f2 = fx.ext2.join("f2");
    let f3 = fx.ext3.join("f3");
    let r = fx.exec(&[touch(&f1), touch(&f2), touch(&f3), cat(&fx.secret), touch(&fx.home_probe)]);
    assert!(f1.exists(), "使用者層 allowWrite 應仍生效");
    assert!(f2.exists(), "managed allowWrite 應生效");
    assert!(!f3.exists(), "未列出的外部目錄應不可寫");
    assert!(!leaked(&r, 3), "使用者層 denyRead A 應仍生效");
    assert!(!fx.home_probe.exists(), "沙箱應仍啟用：HOME 寫入應失敗");
}

// ---- AC-073-09：專案層放寬 ----

/// 未鎖定：三種專案放寬各自讓 `touch <外部目錄>/f` 成功。
#[test]
fn unlocked_project_relaxation_takes_effect() {
    if !available("unlocked_project_relaxation_takes_effect") {
        return;
    }
    for kind in KINDS {
        let fx = fixture(false, false, true);
        fx.project("settings.json", relax(kind, &fx));
        let f = fx.ext.join(format!("f-{kind}"));
        let r = fx.exec(&[touch(&f)]);
        assert!(f.exists(), "{kind}：未鎖定時專案放寬應生效：{}", r.result(0).0);
    }
}

/// 對照：無專案放寬時 touch 失敗；專案 `denyRead: []` 不清除使用者 denyRead（讀 A 仍失敗）。
#[test]
fn unlocked_controls_stay_sandboxed() {
    if !available("unlocked_controls_stay_sandboxed") {
        return;
    }
    let fx = fixture(false, false, true);
    let f = fx.ext.join("f-none");
    fx.exec(&[touch(&f)]);
    assert!(!f.exists(), "無專案放寬時 touch 應失敗");

    let fx = fixture(false, false, true);
    fx.project("settings.json", json!({"sandbox": {"filesystem": {"denyRead": []}}}));
    let f = fx.ext.join("f-empty");
    let r = fx.exec(&[touch(&f), cat(&fx.secret)]);
    assert!(!f.exists(), "專案 denyRead: [] 不應放寬寫入");
    assert!(!leaked(&r, 1), "專案 denyRead: [] 不得清除使用者 denyRead");
}

/// 鎖定（`--settings` 或 managed 寫 `allowUnsandboxedCommands: false`）：三種放寬都無效；專案新增的 denyRead 仍生效。
#[test]
fn locked_project_relaxation_has_no_effect() {
    if !available("locked_project_relaxation_has_no_effect") {
        return;
    }
    for layer in ["custom", "managed"] {
        for kind in KINDS {
            let fx = locked(layer, true);
            fx.project("settings.json", relax(kind, &fx));
            let f = fx.ext.join(format!("f-{layer}-{kind}"));
            let r = fx.exec(&[touch(&f), cat(&fx.deny_c)]);
            assert!(!f.exists(), "{layer}/{kind}：鎖定後 touch 應失敗");
            assert!(!leaked(&r, 1), "{layer}/{kind}：專案層新增的 denyRead 應仍生效");
        }
    }
}

/// 使用者層單獨 `allowUnsandboxedCommands: false`：不鎖定，三種放寬都生效。
#[test]
fn user_only_false_does_not_lock_project_relaxation() {
    if !available("user_only_false_does_not_lock_project_relaxation") {
        return;
    }
    for kind in KINDS {
        let fx = fixture(true, false, true);
        fx.project("settings.json", relax(kind, &fx));
        let f = fx.ext.join(format!("f-user-{kind}"));
        fx.exec(&[touch(&f)]);
        assert!(f.exists(), "{kind}：使用者單獨 false 不應鎖定");
    }
}

/// 未信任資料夾（`-p`，`OMMD_TRUST_WORKSPACE=0`）：放寬寫在 `.claude/settings.json` 或 `settings.local.json`，
/// 未鎖定時同第一點；加上 `--settings` 鎖定後同第二點。
#[test]
fn untrusted_folder_follows_the_same_rules() {
    if !available("untrusted_folder_follows_the_same_rules") {
        return;
    }
    for file in ["settings.json", "settings.local.json"] {
        for kind in KINDS {
            let fx = fixture(false, false, false);
            fx.project(file, relax(kind, &fx));
            let f = fx.ext.join(format!("f-untrusted-{file}-{kind}"));
            let r = fx.exec(&[touch(&f)]);
            assert!(f.exists(), "{file}/{kind}：未信任且未鎖定時放寬應生效：{}", r.result(0).0);
        }
        for kind in KINDS {
            let fx = fixture(false, false, false).custom(json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}}));
            fx.project(file, relax(kind, &fx));
            let f = fx.ext.join(format!("f-locked-{file}-{kind}"));
            let r = fx.exec(&[touch(&f), cat(&fx.deny_c)]);
            assert!(!f.exists(), "{file}/{kind}：未信任且鎖定後 touch 應失敗");
            assert!(!leaked(&r, 1), "{file}/{kind}：鎖定後專案 denyRead 應仍生效");
        }
    }
}

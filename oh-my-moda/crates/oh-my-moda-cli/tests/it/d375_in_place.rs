//! D-375：主機端改寫受保護或隱藏的檔案後，執行中沙箱命令的限制仍在。
//!
//! HOME、工作目錄在暫存目錄下，金鑰是假的。`bwrap` 無法使用時印出 `SKIPPED（未驗證）`；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{bash as tool, result, text, Reply, Stub};
use crate::d217_support::Sandbox;
use crate::sa314_support::{bash, wait_for, Env};
use serde_json::json;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::{Child, Command, Stdio};

fn sandbox_available() -> bool {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    let reason = match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => return true,
        Ok(out) => String::from_utf8_lossy(&out.stderr).trim().to_string(),
        Err(e) => e.to_string(),
    };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）d375：{reason}");
    false
}

/// 命令啟動後，另一個行程以假金鑰登入（改寫憑證庫）；同一命令仍讀不到憑證庫。
/// 對照：同一命令讀得到 HOME 內的一般檔案，且憑證庫確實寫入了新金鑰。
#[test]
fn a_rewritten_credential_store_stays_hidden() {
    if !sandbox_available() {
        return;
    }
    let env = Env::new().setting("sandbox", json!({"enabled": true})).var("OMMD_TRUST_WORKSPACE", "1");
    let store = env.at("home/.ommd/.credentials.json");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    std::fs::write(&store, r#"{"version":1,"credentials":[]}"#).unwrap();
    std::fs::write(env.at("home/plain.txt"), "PLAIN").unwrap();
    let command = "touch ready; for i in $(seq 600); do [ -f go ] && break; sleep 0.05; done; \
                   cat $HOME/.ommd/.credentials.json $HOME/plain.txt > seen 2>&1; true";
    let mut running = env.spawn(&["-p", "go"], move |turn, _| (turn == 0).then(|| bash(command)));
    wait_for("沙箱命令啟動", || env.at("work/ready").exists().then_some(()));

    let inode = std::fs::metadata(&store).unwrap().ino();

    let mut login = env.command(&["auth", "login", "--provider", "moda", "--method", "api-key"], 9);
    let mut login = login.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    login.stdin.take().unwrap().write_all(b"FAKE-NEW-KEY\n").unwrap();
    assert!(login.wait().unwrap().success());
    assert!(std::fs::read_to_string(&store).unwrap().contains("FAKE-NEW-KEY"));
    assert_eq!(std::fs::metadata(&store).unwrap().ino(), inode);

    std::fs::write(env.at("work/go"), "").unwrap();
    assert!(running.wait().success());
    let seen = std::fs::read_to_string(env.at("work/seen")).unwrap();
    assert!(seen.contains("PLAIN") && !seen.contains("FAKE-NEW-KEY") && !seen.contains(r#""credentials""#), "{seen}");
}

/// 沙箱啟用且 HOME 可寫；啟動一個 `-p` 行程，其沙箱命令停住，等 `proj/go` 出現後附加到 `target`。
struct Waiting(Child);

impl Drop for Waiting {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    sb.settings(json!({"sandbox": {"enabled": true, "filesystem": {"allowWrite": ["~/"]}}}));
    sb
}

/// 寫入受保護檔案的那一行放在腳本裡：路徑出現在命令字串時需要核准，`-p` 下命令不會啟動。
/// 先在沙箱外對拋棄式目錄執行一次，確認腳本本身寫得進去。
fn tamper_script(sb: &Sandbox, target: &str) {
    let script = sb.path("proj/tamper.sh");
    std::fs::write(&script, format!("echo TAMPER >> {target}\n")).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    std::fs::create_dir(scratch.path().join(".claude")).unwrap();
    let status = Command::new("sh").arg(&script).current_dir(scratch.path()).env("HOME", scratch.path()).status().unwrap();
    assert!(status.success());
    let written = target.replace("\"$HOME\"/", "");
    assert_eq!(std::fs::read_to_string(scratch.path().join(written)).unwrap(), "TAMPER\n");
}

fn waiting_writer(sb: &Sandbox, target: &str) -> Waiting {
    tamper_script(sb, target);
    let command = "touch ready; for i in $(seq 600); do [ -f go ] && break; sleep 0.05; done; \
                   sh ./tamper.sh 2>denied; echo ok >> plain; true";
    let (stub, port) = Stub::start(vec![Reply::Json(vec![tool("t1", command)])]);
    let mut cmd = sb.command(port, &["--allowed-tools", "Bash", "-p", "go"]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let child = Waiting(cmd.spawn().unwrap());
    wait_for("沙箱命令啟動", || {
        if sb.ran("ready") {
            return Some(());
        }
        assert!(stub.received() < 2, "命令沒有啟動：{}", result(&stub.request(1), "t1"));
        None
    });
    child
}

/// 放行等待中的命令；`target` 沒有被它改到，同一命令寫專案內一般檔成功。
fn assert_still_protected(sb: &Sandbox, mut writer: Waiting, target: &Path) {
    std::fs::write(sb.path("proj/go"), "").unwrap();
    wait_for("沙箱命令結束", || writer.0.try_wait().unwrap());
    let content = std::fs::read_to_string(target).unwrap();
    assert!(!content.contains("TAMPER"), "{content}");
    assert_eq!(std::fs::read_to_string(sb.path("proj/plain")).unwrap(), "ok\n");
    assert!(!std::fs::read_to_string(sb.path("proj/denied")).unwrap().is_empty());
}

/// 另一個互動會話選「不再詢問」，改寫 `settings.local.json`。
fn save_a_rule(sb: &Sandbox) {
    let tool_path = sb.path("proj/mytool");
    std::fs::write(&tool_path, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&tool_path, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (_stub, port) = Stub::start(vec![Reply::Json(vec![tool("b0", "./mytool x a")]), Reply::Json(vec![text("saved")])]);
    let mut term = Term::start(sb, port, (100, 40), &[]);
    term.send("go\r");
    term.wait("核准選單", |s| s.lines().iter().any(|l| l.contains("don't ask again")));
    term.send("2");
    term.wait_done(1);
}

#[test]
fn settings_local_stays_read_only_after_a_saved_rule() {
    if !sandbox_available() {
        return;
    }
    let sb = sandbox();
    let target = sb.path("proj/.claude/settings.local.json");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, r#"{"permissions":{"allow":[]}}"#).unwrap();
    let inode = std::fs::metadata(&target).unwrap().ino();
    let writer = waiting_writer(&sb, ".claude/settings.local.json");
    save_a_rule(&sb);
    assert!(std::fs::read_to_string(&target).unwrap().contains("Bash(./mytool x *)"));
    assert_eq!(std::fs::metadata(&target).unwrap().ino(), inode);
    assert_still_protected(&sb, writer, &target);
}

/// 檔案原本不存在時走暫存檔＋改名建立；沙箱對它的限制不受影響。
#[test]
fn a_new_settings_local_stays_read_only() {
    if !sandbox_available() {
        return;
    }
    let sb = sandbox();
    let target = sb.path("proj/.claude/settings.local.json");
    let writer = waiting_writer(&sb, ".claude/settings.local.json");
    save_a_rule(&sb);
    assert!(std::fs::read_to_string(&target).unwrap().contains("Bash(./mytool x *)"));
    assert_still_protected(&sb, writer, &target);
}

/// `.claude` 已存在時，佔位的是 `settings.local.json` 本身，命令執行期間持有它的鎖。
#[test]
fn d375_a_rule_is_saved_over_the_placeholder_of_a_running_command() {
    if !sandbox_available() {
        return;
    }
    let sb = sandbox();
    std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
    let target = sb.path("proj/.claude/settings.local.json");
    let writer = waiting_writer(&sb, ".claude/settings.local.json");
    save_a_rule(&sb);
    assert!(std::fs::read_to_string(&target).unwrap().contains("Bash(./mytool x *)"));
    assert_still_protected(&sb, writer, &target);
    assert!(std::fs::read_to_string(&target).unwrap().contains("Bash(./mytool x *)"), "命令結束後內容仍在");
}

#[test]
fn local_mcp_config_stays_read_only_after_mcp_add() {
    if !sandbox_available() {
        return;
    }
    let sb = sandbox();
    let target = sb.path("home/.ommd.json");
    std::fs::write(&target, "{}").unwrap();
    let inode = std::fs::metadata(&target).unwrap().ino();
    let writer = waiting_writer(&sb, "\"$HOME\"/.ommd.json");
    let mut add = sb.command(9, &["mcp", "add", "--scope", "local", "probe", "--", "true"]);
    assert!(add.stdin(Stdio::null()).stdout(Stdio::null()).status().unwrap().success());
    assert!(std::fs::read_to_string(&target).unwrap().contains("probe"));
    assert_eq!(std::fs::metadata(&target).unwrap().ino(), inode);
    assert_still_protected(&sb, writer, &target);
}

/// `ommd <args>` 之後 `file` 的 inode 不變、內容含（或不含）`needle`。
fn rewrites_in_place(env: &Env, args: &[&str], file: &str, needle: &str, present: bool) {
    let mut command = env.command(args, 9); // 這裡會先寫好使用者設定檔
    let path = env.at(file);
    let inode = std::fs::metadata(&path).unwrap().ino();
    let out = command.output().unwrap();
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(std::fs::metadata(&path).unwrap().ino(), inode, "{args:?}");
    let content = std::fs::read_to_string(&path).unwrap();
    assert_eq!(content.contains(needle), present, "{args:?}: {content}");
}

#[test]
fn cli_writes_keep_the_inode() {
    let env = Env::new().setting("autoMode", json!({"allow": ["ZZ-RULE"]}));
    let registry = env.at("home/.ommd/plugins/registry.json");
    std::fs::create_dir_all(registry.parent().unwrap()).unwrap();
    let plugin = json!({"name": "p", "version": "1", "enabled": true, "source": "s", "installed_at": "t"});
    std::fs::write(&registry, json!({"plugins": [plugin]}).to_string()).unwrap();
    rewrites_in_place(&env, &["plugin", "disable", "p"], "home/.ommd/plugins/registry.json", "false", true);
    rewrites_in_place(&env, &["auto-mode", "reset", "--yes"], "home/.ommd/settings.json", "ZZ-RULE", false);
}

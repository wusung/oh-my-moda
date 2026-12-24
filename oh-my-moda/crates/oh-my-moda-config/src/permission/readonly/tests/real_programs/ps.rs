//! AC-304-23：放行的 `ps` 寫法不會列出其他行程的環境變數。
//!
//! 在隔離的 PID 命名空間內執行，只看得到測試自己啟動的行程。`ps` 的輸出不印出，只檢查有沒有標記。
//! 部分寫法只在有控制終端機時才會列出，所以由 `script` 建立一個。

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output};

use super::super::super::ps::{BSD, STANDARD};

/// 標記只寫在這個檔案與一個行程的環境變數中，不在任何命令列。`!` 開頭的是對照組，必須看得到標記。
const SCRIPT: &str = r#"
( : < /dev/tty ) 2>/dev/null || { echo NO-TERMINAL; exit 1; }
unset PS_PERSONALITY CMD_ENV I_WANT_A_BROKEN_PS PS_FORMAT UNIX95
D172_MARK=fake-value sleep 300 &
sleeper=$!
until [ "$(cat /proc/$sleeper/comm)" = sleep ]; do sleep 0.05; done
count=0
while IFS= read -r line; do
  args=${line#!}
  case $(ps $args 2>&1 < /dev/tty) in
    *D172_MARK=*) [ "$line" != "$args" ] || echo "LEAK ps $args" ;;
    '') echo "NO-OUTPUT ps $args" ;;
    *) [ "$line" = "$args" ] || echo "CONTROL-FAILED ps $args" ;;
  esac
  count=$((count + 1))
done < cases
kill $sleeper
echo "CHECKED $count"
"#;

/// 在隔離內有控制終端機的 `sh` 執行 `command`；目前目錄是唯讀的 `dir`。
fn isolated(command: &str, dir: &Path) -> std::io::Result<Output> {
    let mut cmd = Command::new("bwrap");
    cmd.args(["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--tmpfs", "/home", "--tmpfs", "/mnt", "--ro-bind"]).arg(dir);
    cmd.args(["/mnt", "--chdir", "/mnt", "--unshare-all", "--die-with-parent", "--new-session", "script", "-qec", command, "/dev/null"]);
    // `bwrap` 自己也在這個命名空間內，不帶測試行程的環境變數
    cmd.env_clear().env("PATH", "/usr/bin:/bin").env("LC_ALL", "C").env("SHELL", "/bin/sh").output()
}

/// 允許的字母兩兩組合，合併與拆成兩個引數各一次；`-p` 另測。
fn cases() -> Vec<String> {
    let mut cases = vec!["!-auxe".to_string(), "!-eg".to_string(), String::new()];
    for (dash, letters) in [("", BSD), ("-", STANDARD)] {
        for a in letters.chars() {
            cases.push(format!("{dash}{a}"));
            for b in letters.chars() {
                cases.extend([format!("{dash}{a}{b}"), format!("{dash}{a} {dash}{b}")]);
                if dash == "-" {
                    cases.extend([format!("-e{a}{b}"), format!("-e{a} -{b}")]);
                }
            }
        }
    }
    for ids in ["1", "1,2", "0", "99999999999999999999"] {
        cases.push(format!("-p {ids}"));
        for a in STANDARD.chars().filter(|a| *a != 'e') {
            cases.extend([format!("-{a} -p {ids}"), format!("-p {ids} -{a}")]);
        }
    }
    cases
}

#[test]
fn ac_304_23_listed_forms_do_not_show_environments() {
    let _alone = crate::permission::protected::tests::alone();
    let dir = tempfile::tempdir().unwrap();
    let reason = match isolated("ps", dir.path()) {
        Ok(out) if out.status.success() => None,
        Ok(out) => Some(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        Err(e) => Some(e.to_string()),
    };
    if let Some(reason) = reason {
        assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "無法隔離：{reason}");
        // 直接寫 stderr：`eprintln!` 會被測試框架攔下
        let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）ac_304_23，需要 bwrap、script、ps：{reason}");
        return;
    }
    let cases = cases();
    std::fs::write(dir.path().join("cases"), cases.join("\n") + "\n").unwrap();
    std::fs::write(dir.path().join("check.sh"), SCRIPT).unwrap();
    let out = isolated("sh ./check.sh", dir.path()).unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace('\r', "");
    assert_eq!(text.trim(), format!("CHECKED {}", cases.len()), "{}", String::from_utf8_lossy(&out.stderr));
}

//! ommd 沙箱內的案例。[`super::isolated`] 內不能再建立 bwrap，所以依 AC-328-12 由 ommd 的沙箱提供唯讀，
//! 並把替身放在 `PATH` 中真正的 `rm` 之前。
//!
//! 每個會執行 `rm` 的腳本都先做 [`CHECKS`]，任何一項不成立就中止，不執行 `rm`。目標只能是暫存的家目錄與一般檔案。

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use super::{skipped, STUB, STUB_MARK};
use crate::sa314_support::{bash, Env, Exec};
use serde_json::Value;

/// 根目錄、`/usr`、暫存的家目錄都不能寫（沒有沙箱時，家目錄可寫，因此會中止），而且下一個 `rm` 是替身。
const CHECKS: &str = r#"abort() { echo "ABORTED: $1"; exit 99; }
case "$HOME" in */ommd-sa314-*/home) ;; *) abort "HOME=$HOME" ;; esac
for dir in / /usr /etc "$HOME"; do
  if (: > "$dir/.d256-write-check") 2>/dev/null; then abort "可寫 $dir"; fi
done
next=$(PATH=${PATH#*:}; command -v rm)
[ "$next" = "@STUB@" ] || abort "下一個 rm 是 $next"
[ "$("$next" --d256-stub-check)" = "@MARK@" ] || abort "替身沒有生效"
"#;

pub struct Sandboxed {
    pub env: Env,
    stub: PathBuf,
}

impl Sandboxed {
    /// 沒有 `bwrap` 或 `socat`（沙箱需要）時印出原因並回 `None`。
    pub fn new(test: &str, settings: Value) -> Option<Self> {
        if skipped(test) || missing_socat(test) {
            return None;
        }
        let env = Env::new().var("OMMD_TRUST_WORKSPACE", "1").setting("sandbox", settings);
        let (records, stub) = (env.at("work/rec"), env.at("stub/rm"));
        std::fs::create_dir(&records).unwrap();
        std::fs::create_dir(stub.parent().unwrap()).unwrap();
        // 確認時的紀錄不保留
        let text = STUB.replace("printf", "[ \"$1\" = --d256-stub-check ] || printf").replace("/rec/", &format!("{}/", records.display()));
        std::fs::write(&stub, text).unwrap();
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        let env = env.var("PATH", &format!("{}:/usr/bin:/bin", stub.parent().unwrap().display()));
        Some(Self { env, stub })
    }

    /// 執行會用到 `rm` 的腳本，每個都先做 [`CHECKS`]；一併回傳替身的紀錄。
    pub fn rm_scripts(&self, scripts: &[&str]) -> (Vec<Exec>, Vec<Vec<std::ffi::OsString>>) {
        let checks = CHECKS.replace("@STUB@", self.stub.to_str().unwrap()).replace("@MARK@", STUB_MARK);
        let results = self.run(scripts, &checks);
        assert!(results.iter().all(|r| !r.stdout.contains("ABORTED")), "中止：{:?}", results.iter().map(|r| &r.stdout).collect::<Vec<_>>());
        (results, super::take_from(&self.env.at("work/rec")))
    }

    /// 執行不含 `rm` 的腳本。
    pub fn scripts(&self, scripts: &[&str]) -> Vec<Exec> {
        self.run(scripts, "")
    }

    fn run(&self, scripts: &[&str], before: &str) -> Vec<Exec> {
        let commands: Vec<String> = scripts.iter().enumerate().map(|(i, script)| {
            std::fs::write(self.env.at(&format!("work/{i}.sh")), format!("{before}{script}\n")).unwrap();
            format!("sh {i}.sh")
        }).collect();
        let run = self.env.print(super::cases::BYPASS, commands.iter().map(|c| bash(c)).collect());
        (0..scripts.len()).map(|i| run.exec(i)).collect()
    }
}

fn missing_socat(test: &str) -> bool {
    let found = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).any(|dir| dir.join("socat").is_file());
    if !found {
        assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "找不到 socat");
        let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("SKIPPED（未驗證）{test}：找不到 socat\n").as_bytes());
    }
    !found
}

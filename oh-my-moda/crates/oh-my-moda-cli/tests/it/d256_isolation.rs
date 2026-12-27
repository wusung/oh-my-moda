//! D-256：確認測試的隔離環境有效，而且少一項保護就會中止（REQ-328「測試安全」）。
#![cfg(target_os = "linux")]

use crate::d256_support::{isolated, launch, skipped, take_records, Weaken, HOME};
use crate::sa314_support::{bash, Env};
use std::path::Path;
use crate::d256_support;
use crate::sa314_support;

const BODY: &str = "D256-BODY-RAN";

/// 隔離內看不到真實的家目錄；替身收到的引數完全相同；ommd 可以在裡面執行命令。
#[test]
fn programs_run_inside() {
    isolated("d256_isolation::programs_run_inside", || {
        println!("{BODY}");
        assert_eq!(std::fs::read_dir(HOME).unwrap().count(), 0);
        let homes: Vec<_> = std::fs::read_dir("/home").unwrap().map(|e| e.unwrap().path()).collect();
        for home in homes.iter().filter(|h| *h != Path::new(HOME)) {
            // 只有執行檔所在的那幾層目錄
            assert!(!home.join(".ssh").exists() && !home.join(".config").exists() && !home.join(".bashrc").exists(), "{home:?}");
        }
        let env = Env::new().var("OMMD_TRUST_WORKSPACE", "1");
        std::fs::write(env.at("work/f1"), "").unwrap();
        let run = env.print(&["--permission-mode", "bypassPermissions"], vec![bash("rm -f f1 'a b' ''; echo rc=$?")]);
        assert!(run.exec(0).stdout.ends_with("rc=0\n"), "{}", run.result(0).0);
        assert_eq!(take_records(), [["rm", "-f", "f1", "a b", ""]]);
        assert!(env.at("work/f1").exists(), "替身不得刪除檔案");
    });
}

/// 檔案系統可寫，或替身沒有生效時，在測試內容執行之前中止。
#[test]
fn a_missing_protection_aborts() {
    if skipped("d256_isolation::a_missing_protection_aborts") {
        return;
    }
    for (weaken, reason) in [
        (Weaken::WritableRoot, "檔案系統可寫：/"),
        (Weaken::WritableUsr, "檔案系統可寫：/usr"),
        (Weaken::RealRm, "替身沒有生效：/usr/bin/rm"),
        (Weaken::RealRmdir, "替身沒有生效：/usr/bin/rmdir"),
    ] {
        let out = launch("d256_isolation::programs_run_inside", weaken);
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(!out.status.success(), "{weaken:?} 沒有中止：{text}");
        assert!(text.contains(&format!("中止，沒有執行測試內容：{reason}")), "{weaken:?}：{text}");
        assert!(!text.contains(BODY), "{weaken:?} 執行了測試內容：{text}");
    }
}

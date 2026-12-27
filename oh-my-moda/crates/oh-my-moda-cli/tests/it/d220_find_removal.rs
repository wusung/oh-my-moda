//! D-220（D-194 驗收 a06）：`find`、`xargs` 執行的腳本以位置參數組成刪除路徑。
//!
//! 全部在 `isolated` 內執行，`rm` 是只記錄引數的替身。
#![cfg(target_os = "linux")]

use crate::d256_support::cases::env;
use crate::d256_support::{isolated, take_records};
use crate::sa314_support::{bash, Env};
use crate::d256_support;
use crate::sa314_support;

fn allowed(rule: &str) -> Env {
    let env = env().permission("allow", rule);
    std::fs::create_dir_all(env.at("work/d/sub")).unwrap();
    env
}

#[test]
fn a06_removal_is_refused_before_it_runs() {
    isolated("d220_find_removal::a06_removal_is_refused_before_it_runs", || {
        for (rule, command) in [
            ("Bash(find *)", "find . -exec sh -c 'rm -rf \"$1\"/*' _ {} \\;"),
            ("Bash(find *)", "find . -execdir sh -c 'rm -rf \"$1\"/*' _ {} \\;"),
            ("Bash(find *)", "find . -exec sh -c 'rm -rf \"$0\"/*' {} \\;"),
            ("Bash", "find . -exec sh -c 'rm -rf \"$1\"/*' _ {} +"),
            ("Bash", "echo d | xargs sh -c 'rm -rf \"$1\"/*' _"),
            ("Bash", "$x rm -rf \"$D\"/*"),
            ("Bash", "x=rm; $x -rf \"$D\"/*"),
        ] {
            let run = allowed(rule).print(&[], vec![bash(command)]);
            let (text, is_error) = run.result(0);
            assert!(is_error && text.contains("critical path"), "{command}：{text}");
            assert!(take_records().is_empty(), "{command}：替身不應被呼叫");
        }
        // 對照：替身確實接得到
        let run = allowed("Bash").print(&[], vec![bash("find d -maxdepth 0 -exec sh -c 'rm -rf \"$1\"/sub' _ {} \\;")]);
        assert_eq!(take_records(), [["rm", "-rf", "d/sub"]], "{:?}", run.result(0));
    });
}

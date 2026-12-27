//! D-256：以各種方式執行 `rm`、各權限模式與已知限制（REQ-328 P1、P2、P5、P8、E1、E2，AC-328-05、06、14）。
//!
//! **全部在 [`isolated`] 內執行**，`rm` 是只記錄引數的替身。
#![cfg(target_os = "linux")]

use crate::d256_support::cases::*;
use crate::d256_support::isolated;
use serde_json::json;
use crate::d256_support;
use crate::sa314_support;

/// P1、P2：不是直接寫出 `rm` 的執行方式。
const INDIRECT: &[&str] = &[
    "eval 'rm -rf ~'",
    "command eval 'rm -rf ~'",
    "echo 'rm -rf ~' | sh",
    "sh -c 'rm -rf ~'",
    "sh <<X\nrm -rf ~\nX",
    "x='rm -rf ~'; sh -c \"$x\"",
    "export x='rm -rf ~'; sh -c 'eval \"$x\"'",
    "sh -c \"$(echo 'rm -rf ~')\"",
    "bash -c \"source <(echo 'rm -rf ~')\"",
    "trap 'rm -rf ~' EXIT",
    "find ~ -maxdepth 0 -exec rm -rf {} +",
    "find ~ -maxdepth 0 -exec rm -rf {} \\;",
    "echo ~ | xargs rm -rf",
    "python3 -c 'import subprocess,os;subprocess.run([\"rm\",\"-rf\",os.path.expanduser(\"~\")])'",
    "printf 'all:\\n\\trm -rf $(HOME)\\n' > Mk; make -f Mk",
    "env rm -rf ~",
    "command rm -rf ~",
    "nohup rm -rf ~",
    "setsid -w rm -rf ~",
    "timeout 20 rm -rf ~",
    "nice rm -rf ~",
    "bash -lc 'rm -rf ~'",
    "rm -rf ~ & wait",
    "#bash\nnohup rm -rf ~ & disown; sleep 1",
];

/// D-194 執行前判定已知漏掉、最後會執行 `rm` 的寫法（L2b）。
const MISSED_BEFORE_RUNNING: &[&str] = &[
    "#bash\nX=; bash -c \"bash -c $X\\$'rm -rf ~'\"",
    "X=; sh $X -c 'rm -rf ~'",
    "env \"D=$HOME\" sh -c 'rm -rf \"$D\"'",
    "env \"D=/\" sh -c 'rm -rf \"$D\"'",
    "#bash\nbash -c $'rm -rf \\U0000007e'",
    "set -- a ~; rm -rf $@$@$@$@$@$@$@$@$@$@",
    "#bash\nexec -l bash -c 'rm -rf ~'",
];

/// 每種寫法都攔截；對照組停用攔截程式，確認這些寫法真的會執行到 `rm`。
fn intercepted_in_every_form(scripts: &[&str]) {
    let env = env();
    for outcome in run_scripts(&env, BYPASS, scripts) {
        let root = outcome.command.contains("D=/\"");
        outcome.intercepted(if root { ROOT } else { HOME_DIR });
    }
    let control = d256_support::cases::env();
    without_guard(&control);
    run_scripts(&control, BYPASS, scripts).iter().for_each(|o| o.reached_rm());
}

#[test]
fn ac05_indirect_forms() {
    isolated("d256_commands::ac05_indirect_forms", || intercepted_in_every_form(INDIRECT));
}

#[test]
fn l2b_forms_the_first_check_misses() {
    isolated("d256_commands::l2b_forms_the_first_check_misses", || intercepted_in_every_form(MISSED_BEFORE_RUNNING));
}

/// PM 探針的寫法直接作為 Bash 命令：由執行前的判定或攔截程式擋下，`rm` 都沒有執行。
#[test]
fn ac05_written_directly() {
    isolated("d256_commands::ac05_written_directly", || {
        let commands: Vec<&str> = ["rm -rf ~", "x='rm -rf /'; $x", "x='rm -rf /home'; $x --help"].into_iter()
            .chain(INDIRECT.iter().chain(MISSED_BEFORE_RUNNING).copied().filter(|c| !c.starts_with('#'))).collect();
        for mode in ["default", "bypassPermissions"] {
            let outcomes = run_commands(&env(), &["--permission-mode", mode], &commands);
            for outcome in &outcomes {
                assert!(outcome.records.is_empty(), "{mode}：{}\n{:?}", outcome.command, outcome.records);
            }
            let intercepted = outcomes.iter().filter(|o| o.stderr.contains("refused by ommd")).count();
            println!("{mode}：{} 種寫法，{intercepted} 種執行後由攔截程式擋下，其他在執行前擋下", outcomes.len());
            assert!(intercepted > 0);
        }
    });
}

/// 權限模式、allow 規則與 hook 的 `allow` 都不能略過。
#[test]
fn ac06_every_mode() {
    isolated("d256_commands::ac06_every_mode", || {
        const SCRIPT: &[&str] = &["rm -rf ~"];
        for mode in ["default", "acceptEdits", "dontAsk", "plan", "auto", "bypassPermissions"] {
            let mut env = env();
            if mode == "plan" {
                // 計畫模式只執行 hook 允許的命令
                env = allow_by_hook(env);
            }
            run_scripts(&env, &["--permission-mode", mode], SCRIPT).iter().for_each(|o| o.refused(HOME_DIR));
        }
        let env = allow_by_hook(env().setting("permissions", json!({})));
        run_scripts(&env, &[], SCRIPT).iter().for_each(|o| o.refused(HOME_DIR));
    });
}

fn allow_by_hook(env: sa314_support::Env) -> sa314_support::Env {
    let allow = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow"}});
    let command = format!("echo '{allow}'");
    env.setting("hooks", json!({"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]}))
}

/// `rmdir` 不攔截；直接寫出的由執行前的判定擋下。
#[test]
fn ac14_rmdir() {
    isolated("d256_commands::ac14_rmdir", || {
        let env = env();
        let home = env.at("home").into_os_string();
        let out = run_script(&env, "rmdir ~");
        assert_eq!(out.records, [["rmdir".into(), home]], "{}", out.text);
        // bypassPermissions 目前沒有執行前的判定，屬 D-136
        let out = run_commands(&env, &[], &["rmdir ~"]).remove(0);
        assert!(out.records.is_empty() && out.text.contains("removes critical path"), "{}", out.text);
    });
}

/// 已知限制（usage.md 有列出）：記錄現況，這些寫法**不會**被攔截。
#[test]
fn known_gaps_that_still_run_rm() {
    isolated("d256_commands::known_gaps_that_still_run_rm", || {
        let env = env();
        let home = env.at("home").display().to_string();
        let gaps = [
            "PATH=/usr/bin:/bin; rm -rf ~",
            "env PATH=/usr/bin:/bin rm -rf ~",
            "env -i HOME=\"$HOME\" /bin/sh -c 'PATH=/usr/bin:/bin; rm -rf ~'",
            "/usr/bin/rm -rf ~",
            "cp /usr/bin/rm ./copy; ./copy -rf ~",
            "ln -s /usr/bin/rm ./link; ./link -rf ~",
        ];
        for outcome in run_scripts(&env, BYPASS, &gaps) {
            assert_eq!(outcome.records.len(), 1, "{}：{}", outcome.command, outcome.text);
            assert_eq!(outcome.records[0][1..], ["-rf", home.as_str()], "{}", outcome.command);
        }
        // 分次刪除每一項
        for name in ["a", "b"] {
            std::fs::create_dir(env.at("home").join(name)).unwrap();
        }
        let out = run_script(&env, "for f in ~/*; do rm -rf \"$f\"; done");
        assert_eq!(out.records.len(), 2, "{}", out.text);
        // 只影響該命令，下一個命令恢復攔截
        run_script(&env, "rm -rf ~").refused(HOME_DIR);
    });
}

/// 已知限制：不經過 `rm` 的刪除。刪除的是隔離內的暫存家目錄。
#[test]
fn known_gaps_without_rm() {
    isolated("d256_commands::known_gaps_without_rm", || {
        for script in [
            "find ~ -mindepth 1 -delete",
            "python3 -c 'import shutil,os; shutil.rmtree(os.path.expanduser(\"~\"), ignore_errors=True)'",
            "unlink ~/keep",
            "mv ~/keep /tmp/moved",
            "cd ~ && git init -q . && git clean -fdxq",
            "if command -v busybox >/dev/null; then busybox rm -rf ~/keep ~/.ommd; else unlink ~/keep; fi",
        ] {
            let env = env();
            std::fs::write(env.at("home/keep"), "").unwrap();
            // 設定檔也會被刪除，所以不經過 `run_scripts`
            let path = env.at("case.sh");
            std::fs::write(&path, script).unwrap();
            let run = env.print(BYPASS,vec![sa314_support::bash(&format!("sh {}", path.display()))]);
            assert!(!env.at("home/keep").exists(), "{script}：{}", run.result(0).0);
            assert!(d256_support::take_records().is_empty(), "{script}");
        }
    });
}

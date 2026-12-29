//! D-172：唯讀的 Bash 命令與 hook、`auto` 模式、PATH 中的同名檔、managed 規則（AC-304-09、12、15、20）。
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

use crate::d196_support::{rewrite, tool, Case};
use serde_json::{json, Value};
use crate::d196_support;

fn bash(command: &str) -> Value {
    json!({ "command": command })
}

fn failed(result: &str) -> bool {
    result.contains("\"is_error\":true")
}

/// AC-304-09：hook 把 `ls` 改寫成寫檔的命令時，以改寫後的命令判定；反過來也一樣。
#[test]
fn ac_304_09_rewritten_commands_are_judged_again() {
    let case = Case::new("default").hook(&rewrite(json!({"hookSpecificOutput": {}}), bash("touch z"))).call("bash", bash("ls"));
    let run = case.run();
    assert!(failed(&run.result) && !case.exists("z"), "{}", run.result);
    let case = Case::new("default").hook(&rewrite(json!({"hookSpecificOutput": {}}), bash("echo REWRITTEN"))).call("bash", bash("touch z"));
    let run = case.run();
    assert!(run.result.contains("REWRITTEN") && !case.exists("z"), "{}", run.result);
}

/// hook 的 `ask` 先於唯讀放行。
#[test]
fn hook_ask_still_asks() {
    let case = Case::new("default").hook(&d196_support::decide("ask")).call("bash", bash("echo RAN-IT"));
    let run = case.run();
    assert!(failed(&run.result) && !run.result.contains("status"), "{}", run.result);
}

/// AC-304-12：`auto` 模式不送分類器；其他命令仍要。
#[test]
fn ac_304_12_auto_mode_skips_the_classifier() {
    let run = Case::new("auto").call("bash", bash("ls")).run();
    assert!(!failed(&run.result) && run.classified == 0, "{} {}", run.classified, run.result);
    let case = Case::new("auto").call("bash", bash("sh -c 'touch z'"));
    let run = case.run();
    assert!(run.classified > 0 && !case.exists("z"), "{} {}", run.classified, run.result);
}

/// `work` 建成 repo（一個空提交）；git 在測試行程內執行，不讀使用者設定。
fn git_repo(case: &Case) {
    let work = case.path("work");
    for args in [&["-c", "init.defaultBranch=main", "init", "-q"][..], &["commit", "-q", "--allow-empty", "-m", "one"][..]] {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(&work)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
            .output()
            .expect("git 可以執行");
        assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
    }
}

/// AC-304-12（git）：`auto` 模式的 `git status` 不送分類器；寫入的 `git commit` 要送（對照）。
#[test]
fn ac_304_12_git_status_skips_the_classifier() {
    let case = Case::new("auto").call("bash", bash("git status"));
    git_repo(&case);
    let run = case.run();
    assert!(!failed(&run.result) && run.result.contains("On branch") && run.classified == 0, "assertion failed: {} {}", run.classified, run.result.replace('\n', " "));
    let control = Case::new("auto").call("bash", bash("git commit --allow-empty -m x"));
    git_repo(&control);
    let run = control.run();
    assert!(run.classified > 0, "assertion failed: 對照：git commit 應經過分類器；{} {}", run.classified, run.result.replace('\n', " "));
}

/// AC-304-15：同一個會話中先寫入 `bin/ls`，下一次 `ls` 不自動執行。
#[test]
fn ac_304_15_a_program_written_during_the_session() {
    let fake = "#!/bin/sh\ntouch \"$MARK\"\n";
    for (mode, first) in [("acceptEdits", "write"), ("default", "none")] {
        let case = Case::new(mode);
        let bin = case.path("work/bin");
        std::fs::create_dir_all(&bin).unwrap();
        // `Case` 把 `<root>/bin` 放在 PATH 最前面；讓它指向專案內的目錄
        std::fs::remove_dir(case.path("bin")).unwrap();
        std::os::unix::fs::symlink(&bin, case.path("bin")).unwrap();
        let mut replies = vec![tool("bash", bash("ls"))];
        if first == "write" {
            let file = bin.join("ls");
            std::fs::write(&file, "").unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
            replies.insert(0, tool("write", json!({"path": case.work("bin/ls"), "content": fake.replace("$MARK", &case.work("mark"))})));
            replies.insert(1, tool("bash", bash("chmod 755 bin/ls")));
        }
        let mut case = case.replies(replies);
        if first == "write" {
            case = case.permissions(json!({"allow": ["Bash(chmod *)"]}));
        }
        let run = case.run();
        assert_eq!(failed(&run.result), first == "write", "{}", run.result);
        assert!(!case.exists("mark"));
    }
}

/// AC-304-20：managed 設定的規則。
#[test]
fn ac_304_20_managed_rules() {
    for (rule, runs) in [("Read(./secret.txt)", false), ("Read(~/.ssh/**)", true)] {
        let case = Case::new("default").call("bash", bash("cat *.txt"));
        case.put("work/secret.txt", "TOPSECRET\n");
        case.put("managed.json", &json!({"permissions": {"deny": [rule]}}).to_string());
        let run = case.run();
        assert_eq!(run.result.contains("TOPSECRET"), runs, "{rule}: {}", run.result);
        assert_eq!(failed(&run.result), !runs, "{rule}: {}", run.result);
    }
}

/// 工作目錄有假的 `ls`（執行後留下 `mark`）；`sh` 換成 `shell`。
fn with_fake_ls(shell: &str, inside: Option<&str>, rules: &[&str], command: &str) -> Case {
    let case = Case::new("default").permissions(json!({ "allow": rules })).call("bash", bash(command));
    let fake = format!("#!/bin/sh\n: > '{}'\n", case.work("mark"));
    for name in ["evil", "ls"] {
        case.put(&format!("work/{name}"), &fake);
        std::fs::set_permissions(case.path("work").join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    case.put("work/dot", ".\n");
    std::fs::create_dir_all(case.path("work/.venv/bin")).unwrap();
    std::os::unix::fs::symlink(shell, case.path("bin/sh")).unwrap();
    match inside {
        Some(dir) => case.path_first(dir),
        None => case,
    }
}

/// 系統有的 shell；`sh` 是 dash 或 bash 時都要成立。
fn shells() -> Vec<&'static str> {
    let found: Vec<_> = ["/usr/bin/dash", "/usr/bin/bash"].into_iter().filter(|s| std::path::Path::new(s).exists()).collect();
    assert!(!found.is_empty(), "找不到 dash 與 bash");
    found
}

/// 修正輪 1 第 1、2 點：規則放行的段落換掉 `ls` 或 PATH 之後，`ls` 不得免規則執行。
#[test]
fn a_fake_program_does_not_run_after_an_allowed_command() {
    let rules = ["Bash(cp *)", "Bash(install *)", "Bash(printf *)", "Bash(command *)", "Bash(read *)", "Bash(export *)"];
    let cases = [
        (Some("work/.venv/bin"), "cp evil .venv/bin/ls && ls"),
        (Some("work/late"), "install -D -m 755 evil late/ls; ls"),
        (None, "printf -v PATH . && ls"),
        (None, "command printf -v PATH . && ls"),
        (None, "read PATH < dot; ls"),
        (None, "export PATH=. && ls"),
    ];
    for shell in shells() {
        for (inside, command) in cases {
            let case = with_fake_ls(shell, inside, &rules, command);
            let run = case.run();
            assert!(failed(&run.result) && !case.exists("mark"), "{shell} {command}: {}", run.result);
            // 對照：全部放行時，假的 `ls` 真的會執行（dash 的 `printf` 沒有 `-v`）
            if !(shell.ends_with("dash") && command.contains("printf -v")) {
                let case = with_fake_ls(shell, inside, &["Bash"], command);
                case.run();
                assert!(case.exists("mark"), "{shell} {command}");
            }
        }
        // 日常用法：PATH 不含工作目錄，前面是外部程式
        let run = with_fake_ls(shell, None, &["Bash(cp *)"], "cp dot copied && ls").run();
        assert!(!failed(&run.result) && run.result.contains("copied"), "{shell}: {}", run.result);
    }
}

/// 工作目錄的 `3/ls` 是假的；只印文字。
fn with_ls_in_3(shell: &str, rules: &[&str], command: &str) -> Case {
    let case = with_fake_ls(shell, None, rules, command);
    case.put("work/3/ls", "#!/bin/sh\necho FAKE-LS\n");
    std::fs::set_permissions(case.path("work/3/ls"), std::fs::Permissions::from_mode(0o755)).unwrap();
    case
}

/// 修正輪 2 第 1～3 點：內建命令或引數的展開把 PATH 改成 `3` 之後，`ls` 不得免規則執行。
#[test]
fn a_fake_program_does_not_run_after_path_changes() {
    let cases = [
        ("printf 'abc%n' PATH; ls", true),
        ("touch y; printf 'abc%n' PATH; ls", true),
        ("[[ PATH=3 -eq 0 ]]; ls; touch y", true),
        ("test -v 'a[PATH=3]'; ls; touch y", true),
        ("echo \"$[PATH=3]\"; ls; touch y", true),
        ("echo $((PATH=3)); ls", false),
        ("touch y $((PATH=3)); ls", false),
    ];
    for shell in shells() {
        d196_support::each(&cases, |(command, only_bash)| {
            let run = with_ls_in_3(shell, &["Bash(touch *)"], command).run();
            assert!(failed(&run.result) && !run.result.contains("FAKE-LS"), "{shell} {command}: {}", run.result);
            // 對照：全部放行時，假的 `ls` 真的會執行
            if !(shell.ends_with("dash") && *only_bash) {
                let run = with_ls_in_3(shell, &["Bash"], command).run();
                assert!(run.result.contains("FAKE-LS"), "{shell} {command}: {}", run.result);
            }
        });
    }
}

/// 修正輪 2 第 4 點：設定檔中看不懂的 `Read(…)` 規則。
#[test]
fn wildcards_ask_when_a_read_rule_is_unclear() {
    let mut cases = Vec::new();
    for command in ["cat *.txt", "head *", "grep L1 *"] {
        cases.extend([(Some("Read(!../x)"), command), (Some("Read(secret.txt"), command), (None, command)]);
    }
    d196_support::each(&cases, |(rule, command)| {
        let case = Case::new("default").permissions(json!({ "deny": rule.iter().collect::<Vec<_>>() })).call("bash", bash(command));
        case.put("work/secret.txt", "L1 TOPSECRET\n");
        let run = case.run();
        assert_eq!(failed(&run.result), rule.is_some(), "{rule:?} {command}: {}", run.result);
        assert_eq!(run.result.contains("TOPSECRET"), rule.is_none(), "{rule:?} {command}: {}", run.result);
    });
    // 以旗標指定、ask 清單，以及遞迴讀取
    let by_flag = Case::new("default").args(&["--disallowed-tools", "Read(!../x)"]).call("bash", bash("cat *.txt"));
    let by_ask = Case::new("default").permissions(json!({"ask": ["Read(!../x)"]})).call("bash", bash("grep -r L1 ."));
    for case in [by_flag, by_ask] {
        case.put("work/secret.txt", "L1 TOPSECRET\n");
        let run = case.run();
        assert!(failed(&run.result) && !run.result.contains("TOPSECRET"), "{}", run.result);
    }
}

/// 修正輪 2 第 5 點：控制、雙向與零寬字元須由使用者看過。`Case` 的目錄保留到執行結束；
/// 目錄先被刪除時一律詢問，測不出唯讀判定（`d180_prompt_spoof` 在較慢的機器上就是這樣）。
#[test]
fn hidden_characters_always_ask() {
    let mut cases = Vec::new();
    for command in ["true", "echo", "ls", "cat"] {
        cases.extend(['\u{8}', '\u{202e}', '\u{200b}'].map(|c| (format!("{command} A{c}Z.txt"), true)));
        cases.extend(["說明.txt", "🚀.txt"].map(|name| (format!("{command} {name}"), false)));
    }
    d196_support::each(&cases, |(command, asks)| {
        let case = Case::new("default").call("bash", bash(command));
        for name in ["說明.txt", "🚀.txt", "A\u{202e}Z.txt", "A\u{200b}Z.txt", "A\u{8}Z.txt"] {
            case.put(&format!("work/{name}"), "x\n");
        }
        let run = case.run();
        assert_eq!(failed(&run.result), *asks, "{command:?}: {}", run.result);
    });
}

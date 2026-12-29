//! 規則表每一格一例（AC-316-11）：候選規則的文字；不提供的類別回 `None`。

use std::path::Path;

use super::{candidates, suggest};
use crate::bash_script::ShellKind;
use crate::permission_rules::bash::judge;
use crate::permission_rules::RuleDecision;

const CWD: &str = "/work/project";

fn rules(command: &str) -> Option<Vec<String>> {
    candidates(command, ShellKind::Bash, Path::new(CWD))
}

/// 以真正的 Bash 判定當作效果檢查：`rules` 全部加入後，原命令是否放行。
fn allowed_by(command: &str, rules: &[String]) -> bool {
    let decision = judge(ShellKind::Bash, rules, &[], &[], command, None).decision;
    matches!(decision, RuleDecision::Allow(_))
}

fn cases(table: &[(&str, &str)]) {
    for (command, want) in table {
        assert_eq!(rules(command), Some(vec![format!("Bash({want})")]), "命令：{command}");
    }
}

#[test]
fn program_with_one_subcommand() {
    cases(&[
        ("mytool sub1 --flag v", "mytool sub1 *"),
        ("npm run build", "npm run *"),
        ("npm install", "npm install *"),
        ("git commit -m msg", "git commit *"),
        ("git push origin main", "git push *"),
        ("gh pr view 3", "gh pr *"),
        ("cargo test --all", "cargo test *"),
        ("make build", "make build *"),
        ("ssh host cmd", "ssh host *"),
        ("npx foo bar", "npx foo *"),
        ("./s.sh a", "./s.sh a *"),
    ]);
}

#[test]
fn program_with_two_subcommands() {
    cases(&[("docker compose up -d", "docker compose up *"), ("kubectl get pods", "kubectl get pods *")]);
}

#[test]
fn program_only() {
    cases(&[
        ("mytool", "mytool *"),
        ("python3 script", "python3 script *"),
        ("node", "node *"),
        ("curl -s x", "curl *"),
        ("mytool *.txt", "mytool *"),
        ("mytool $HOME/x", "mytool *"),
        ("git -C sub commit", "git *"),
    ]);
}

#[test]
fn full_command_without_star() {
    cases(&[
        ("sh -c 'echo x'", "sh -c 'echo x'"),
        ("bash -c 'echo x'", "bash -c 'echo x'"),
        ("env A=1 mytool", "env A=1 mytool"),
        ("xargs mytool", "xargs mytool"),
        ("nohup mytool", "nohup mytool"),
        ("timeout 5 mytool", "timeout 5 mytool"),
        ("sudo mytool", "sudo mytool"),
    ]);
    // 對照組：完整命令含 `*`、`(`、`)`、反斜線時不提供
    for command in ["sh -c 'echo *'", "sh -c 'echo (x)'", "sh -c 'a\\b'"] {
        assert_eq!(rules(command), None, "{command}");
    }
}

#[test]
fn environment_prefix_is_kept() {
    cases(&[("FOO=bar mytool x", "FOO=bar mytool x *")]);
}

#[test]
fn refused_categories() {
    for command in [
        "echo $(id)",
        "echo $FOO",
        "eval 'x'",
        "(mytool x)",
        "{ mytool x; }",
        "find . -exec rm {} ;",
        "touch pwn",
        "mkdir d",
        "cp a b",
        "rm a",
        "sed -i s/a/b/ f",
        "mytool x > out.txt",
        "tee pwn",
        "mytool x >> log",
        "if true; then mytool x; fi",
        "mytool x 'unterminated",
    ] {
        assert_eq!(rules(command), None, "不應提供：{command}");
    }
}

#[test]
fn allowed_redirections_are_not_writes() {
    // 對照組：`2>&1`、`>/dev/null` 不算寫入檔案
    assert_eq!(rules("mytool x 2>&1"), Some(vec!["Bash(mytool x *)".to_string()]));
    assert_eq!(rules("mytool x >/dev/null"), Some(vec!["Bash(mytool x *)".to_string()]));
}

#[test]
fn sed_without_in_place_is_offered() {
    assert_eq!(rules("sed s/a/b/ f"), Some(vec!["Bash(sed s/a/b/ *)".to_string()]));
    assert_eq!(rules("sed -i s/a/b/ f"), None, "對照組：-i 會寫入");
}

#[test]
fn compound_lists_each_program() {
    assert_eq!(
        rules("mytool a && othertool b"),
        Some(vec!["Bash(mytool a *)".to_string(), "Bash(othertool b *)".to_string()])
    );
}

#[test]
fn six_distinct_programs_are_refused() {
    let command = "a1 x && a2 x && a3 x && a4 x && a5 x && a6 x";
    let allows = |rules: &[String]| allowed_by(command, rules);
    assert_eq!(suggest(command, ShellKind::Bash, Path::new(CWD), &allows), None);
    // 對照組：五個子命令可以存
    let five = "a1 x && a2 x && a3 x && a4 x && a5 x";
    let allows = |rules: &[String]| allowed_by(five, rules);
    assert_eq!(suggest(five, ShellKind::Bash, Path::new(CWD), &allows).map(|r| r.len()), Some(5));
}

#[test]
fn cd_inside_working_directory_adds_no_rule() {
    assert_eq!(rules("cd sub && mytool x"), Some(vec!["Bash(mytool x *)".to_string()]));
}

#[test]
fn cd_outside_adds_read_rule() {
    assert_eq!(
        rules("cd /opt/data && mytool x"),
        Some(vec!["Read(//opt/data/**)".to_string(), "Bash(mytool x *)".to_string()])
    );
}

#[test]
fn cd_to_root_or_above_home_is_refused() {
    assert_eq!(rules("cd / && mytool x"), None);
}

#[test]
fn every_kept_rule_is_needed() {
    // 效果檢查：保留的每一條都必要，拿掉任一條後原命令不再放行
    for command in ["ls && mytool x", "mytool x && cd /opt/data && othertool y"] {
        let allows = |rules: &[String]| allowed_by(command, rules);
        let Some(kept) = suggest(command, ShellKind::Bash, Path::new(CWD), &allows) else { continue };
        assert!(allows(&kept), "{command}");
        for i in 0..kept.len() {
            let mut fewer = kept.clone();
            fewer.remove(i);
            assert!(!allows(&fewer), "多餘的規則：{command} 去掉 {}", kept[i]);
        }
    }
}

#[test]
fn rule_does_not_allow_appended_command() {
    // 安全性質：產生的規則加入後放行原命令，但原命令後接 `; touch pwn` 仍詢問
    let rule = vec!["Bash(mytool x *)".to_string()];
    assert!(allowed_by("mytool x a", &rule));
    assert!(!allowed_by("mytool x a; touch pwn", &rule));
}

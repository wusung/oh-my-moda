//! 規則表每一格一例（AC-316-11）：候選規則的文字；不提供的類別回 `None`。

use std::path::{Path, PathBuf};

use super::{candidates, suggest};
use crate::bash_script::ShellKind;
use crate::path_rules::Roots;
use crate::permission_rules::bash::{judge, Place};
use crate::permission_rules::RuleDecision;
use crate::settings::PermissionsSettings;

const CWD: &str = "/work/project";
const HOME: &str = "/home/tester";

fn cwd() -> &'static Path {
    Path::new(CWD)
}

fn home() -> Option<&'static Path> {
    Some(Path::new(HOME))
}

fn rules(command: &str) -> Option<Vec<String>> {
    candidates(command, ShellKind::Bash, cwd(), home())
}

/// 以真正的 Bash 判定當作效果檢查：`rules` 全部加入後，原命令是否放行。判定需要 `Place`（工作目錄與根目錄），
/// 外部目錄的 `cd` 才會看 `Read` 規則。
fn allowed_by(command: &str, rules: &[String]) -> bool {
    let permissions = PermissionsSettings { allow: rules.to_vec(), ..PermissionsSettings::default() };
    let roots = Roots { start: PathBuf::from(CWD), home: home().map(Path::to_path_buf), ..Roots::default() };
    let place = Place { permissions: &permissions, cwd: cwd(), roots: &roots, accept_edits: false };
    matches!(judge(ShellKind::Bash, rules, &[], &[], command, Some(&place)).decision, RuleDecision::Allow(_))
}

fn one(rule: &str) -> Option<Vec<String>> {
    Some(vec![rule.to_string()])
}

/// 規則表（AC-316-11、AC-316-13）：命令與它應產生的規則。新增類別時加一列，測試會逐列驗放行與反例。
const OFFERED: [(&str, &[&str]); 23] = [
    ("mytool sub1 --flag v", &["Bash(mytool sub1 *)"]),
    ("npm run build", &["Bash(npm run *)"]),
    ("npm install", &["Bash(npm install *)"]),
    ("git commit -m msg", &["Bash(git commit *)"]),
    ("git push origin main", &["Bash(git push *)"]),
    ("gh pr view 3", &["Bash(gh pr *)"]),
    ("cargo test --all", &["Bash(cargo test *)"]),
    ("make build", &["Bash(make build *)"]),
    ("ssh host cmd", &["Bash(ssh host *)"]),
    ("./s.sh a", &["Bash(./s.sh a *)"]),
    ("docker compose up -d", &["Bash(docker compose up *)"]),
    ("kubectl get pods", &["Bash(kubectl get pods *)"]),
    ("mytool", &["Bash(mytool *)"]),
    ("python3 script", &["Bash(python3 *)"]),
    ("node app.js", &["Bash(node *)"]),
    ("curl example.com", &["Bash(curl *)"]),
    ("git -C sub commit", &["Bash(git *)"]),
    ("mytool dir/x", &["Bash(mytool *)"]),
    ("sh -c 'echo x'", &["Bash(sh -c 'echo x')"]),
    ("env A=1 mytool", &["Bash(env A=1 mytool)"]),
    ("FOO=bar mytool x", &["Bash(FOO=bar mytool x *)"]),
    ("mytool x && othertool y", &["Bash(mytool x *)", "Bash(othertool y *)"]),
    ("npx foo bar", &["Bash(npx foo *)"]),
];

#[test]
fn offered_rules_match_the_table() {
    for (command, want) in OFFERED {
        let expected: Vec<String> = want.iter().map(|rule| rule.to_string()).collect();
        assert_eq!(rules(command), Some(expected), "命令：{command}");
    }
}

#[test]
fn offered_rules_allow_the_command_and_not_the_appended_one() {
    // AC-316-13 安全性質：產生的規則加入後放行原命令；原命令後接 `; touch pwn` 仍詢問
    for (command, _) in OFFERED {
        let kept = suggest(command, ShellKind::Bash, cwd(), home(), &|r| allowed_by(command, r)).unwrap_or_else(|| panic!("應提供：{command}"));
        assert!(allowed_by(command, &kept), "加入規則後應放行：{command}");
        assert!(!allowed_by(&format!("{command}; touch pwn"), &kept), "原命令後接 touch 不應放行：{command}");
    }
}

#[test]
fn wrappers_and_shells_store_the_full_command_only() {
    // 反例（審查 12）：不得產生以 ` *)` 結尾的規則
    for (command, want) in [
        ("zsh -c x", "Bash(zsh -c x)"),
        ("ksh -c x", "Bash(ksh -c x)"),
        ("setsid mytool", "Bash(setsid mytool)"),
        ("busybox sh", "Bash(busybox sh)"),
        ("fish -c x", "Bash(fish -c x)"),
        ("bash -c 'echo x'", "Bash(bash -c 'echo x')"),
        ("xargs mytool", "Bash(xargs mytool)"),
        ("nohup mytool", "Bash(nohup mytool)"),
        ("sudo mytool", "Bash(sudo mytool)"),
        ("timeout 5 mytool", "Bash(timeout 5 mytool)"),
    ] {
        assert_eq!(rules(command), one(want), "命令：{command}");
        assert!(!rules(command).unwrap_or_default()[0].ends_with(" *)"), "{command}");
    }
    // 完整命令含 `*`、`(`、`)`、反斜線時不提供（對照）
    for command in ["sh -c 'echo *'", "sh -c 'echo (x)'", "sh -c 'a\\b'"] {
        assert_eq!(rules(command), None, "{command}");
    }
}

#[test]
fn program_only_list_ignores_arguments() {
    // 審查 4：`python3 …`、`node …`、`curl …` 只存程式
    assert_eq!(rules("python3 script"), one("Bash(python3 *)"));
    assert_eq!(rules("node app.js"), one("Bash(node *)"));
    assert_eq!(rules("curl example.com"), one("Bash(curl *)"));
    assert_eq!(rules("mytool *.txt"), one("Bash(mytool *)"));
    assert_eq!(rules("mytool $HOME/x"), one("Bash(mytool *)"));
}

#[test]
fn argument_with_slash_is_not_stored() {
    // 審查 5：引數不含 `/`；程式名稱可以含 `/`
    assert_eq!(rules("mytool dir/x"), one("Bash(mytool *)"));
    assert_eq!(rules("./s.sh dir/x"), one("Bash(./s.sh *)"));
}

#[test]
fn environment_prefix_values_must_be_plain() {
    // 審查 6：值含引號、空白、`$` 不提供
    assert_eq!(rules("FOO=bar mytool x"), one("Bash(FOO=bar mytool x *)"));
    for command in ["FOO='a b' mytool x", "FOO=$X mytool x", "FOO=\"a\" mytool x"] {
        assert_eq!(rules(command), None, "{command}");
    }
}

#[test]
fn find_without_action_is_offered() {
    // 對照組：`find` 本身可提供，`-exec` 不提供（見 refused_categories）
    assert_eq!(rules("find . -name x"), one("Bash(find . *)"));
    assert_eq!(rules("find . -exec rm {} ;"), None);
}

#[test]
fn sed_is_never_offered() {
    // 審查 2：sed 的 `-i`、`w`、`e` 指令都會寫入或執行，一律不提供
    assert_eq!(rules("sed s/a/b/ f"), None);
    assert_eq!(rules("sed -i s/a/b/ f"), None);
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
        "mv a b",
        "rm a",
        "tee pwn",
        "dd if=a of=b",
        "install a b",
        "chmod +x f",
        "sort f",
        "uniq f",
        "uniq a b",
        "xxd a b",
        "sort -o out in",
        "sort --output=out in",
        "uniq f out",
        "mytool x > out.txt",
        "mytool x >> log",
        "if true; then mytool x; fi",
        "mytool x 'unterminated",
    ] {
        assert_eq!(rules(command), None, "不應提供：{command}");
    }
}

#[test]
fn redirections_to_dev_null_and_fd_are_not_writes() {
    // 對照組：`2>&1`、`>/dev/null` 不算寫入檔案
    assert_eq!(rules("mytool x 2>&1"), one("Bash(mytool x *)"));
    assert_eq!(rules("mytool x >/dev/null"), one("Bash(mytool x *)"));
}

#[test]
fn compound_lists_each_program_and_dedupes() {
    assert_eq!(rules("mytool a && othertool b"), Some(vec!["Bash(mytool a *)".to_string(), "Bash(othertool b *)".to_string()]));
    assert_eq!(rules("mytool a && mytool a"), one("Bash(mytool a *)"));
}

#[test]
fn six_distinct_programs_are_refused_and_five_are_kept() {
    let six = "a1 x && a2 x && a3 x && a4 x && a5 x && a6 x";
    assert_eq!(suggest(six, ShellKind::Bash, cwd(), home(), &|r| allowed_by(six, r)), None);
    let five = "a1 x && a2 x && a3 x && a4 x && a5 x";
    assert_eq!(suggest(five, ShellKind::Bash, cwd(), home(), &|r| allowed_by(five, r)).map(|r| r.len()), Some(5));
}

#[test]
fn cd_inside_working_directory_adds_no_rule() {
    assert_eq!(rules("cd sub && mytool x"), one("Bash(mytool x *)"));
}

#[test]
fn cd_outside_adds_exact_cd_rule() {
    // 裁決：外部 cd 存精確規則 `Bash(cd <原文>)`，不存 Read
    assert_eq!(rules("cd /opt/data && mytool x"), Some(vec!["Bash(cd /opt/data)".to_string(), "Bash(mytool x *)".to_string()]));
    assert_eq!(rules("cd $HOME/proj && mytool x"), Some(vec!["Bash(cd $HOME/proj)".to_string(), "Bash(mytool x *)".to_string()]));
}

#[test]
fn cd_relative_outside_is_refused() {
    assert_eq!(rules("cd ../x && mytool x"), None);
}

#[test]
fn cd_home_itself_and_above_are_refused() {
    assert_eq!(rules("cd $HOME && mytool x"), None);
    assert_eq!(rules("cd /home && mytool x"), None, "家目錄的上層");
}

#[test]
fn cd_exact_rule_does_not_cover_other_directories() {
    // 反例：存了 `Bash(cd /opt/data)` 之後，其他目錄仍詢問
    let kept = vec!["Bash(cd /opt/data)".to_string(), "Bash(mytool x *)".to_string()];
    assert!(allowed_by("cd /opt/data && mytool x", &kept));
    assert!(!allowed_by("cd /opt/other && mytool x", &kept));
    assert!(!allowed_by("cd /opt/data/sub && mytool x", &kept));
}

#[test]
fn cd_to_root_is_refused() {
    assert_eq!(rules("cd / && mytool x"), None);
}

#[test]
fn every_kept_rule_is_needed_with_fixed_expectations() {
    // 審查 10：預期結果寫死；每條保留的規則都必要
    let cases: [(&str, Vec<&str>); 3] = [
        ("mytool a && mytool a", vec!["Bash(mytool a *)"]),
        // 唯讀的子命令本來就放行，效果檢查會去掉它的規則。
        ("ls && mytool x", vec!["Bash(mytool x *)"]),
        ("mytool x && cd /opt/data && othertool y", vec!["Bash(mytool x *)", "Bash(cd /opt/data)", "Bash(othertool y *)"]),
    ];
    for (command, want) in cases {
        let allows = |r: &[String]| allowed_by(command, r);
        let kept = suggest(command, ShellKind::Bash, cwd(), home(), &allows).expect(command);
        assert_eq!(kept, want.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "{command}");
        for i in 0..kept.len() {
            let mut fewer = kept.clone();
            fewer.remove(i);
            assert!(!allows(&fewer), "多餘的規則：{command} 去掉 {}", kept[i]);
        }
    }
}

#[test]
fn stored_rules_do_not_allow_writing_variants() {
    // 寫死「有沒有提供」：`uniq`、`sort` 程式本身會寫檔，整個不提供；`find` 提供，但規則 `find . *` 不得放行 `-delete`
    assert_eq!(rules("uniq f"), None);
    assert_eq!(rules("uniq f out"), None);
    assert_eq!(rules("sort f"), None);
    assert_eq!(rules("sort f -o out"), None);
    let kept = rules("find . -name x").expect("find . -name x 應提供");
    assert_eq!(kept, vec!["Bash(find . *)".to_string()]);
    assert!(allowed_by("find . -name y", &kept), "對照組：唯讀的 find 仍放行");
    assert!(!allowed_by("find . -delete", &kept), "規則不得放行 -delete");
}

#[test]
fn stored_cd_rules_really_allow_the_command() {
    // 裁決 1：`$HOME` 寫法的規則要真的放行原命令，不只文字相符
    let kept = rules("cd $HOME/proj && mytool x").expect("應提供");
    assert_eq!(kept, vec!["Bash(cd $HOME/proj)".to_string(), "Bash(mytool x *)".to_string()]);
    assert!(allowed_by("cd $HOME/proj && mytool x", &kept), "對照組：存下的規則應放行原命令");
    assert!(!allowed_by("cd $HOME/other && mytool x", &kept), "其他目錄仍詢問");
}

#[test]
fn quoted_directory_with_space_is_offered_only_if_it_allows() {
    // 裁決 2：目錄名含空白；提供規則就必須真的放行，否則整個選項不提供
    let command = "cd \"/opt/my dir\" && mytool x";
    let kept = rules(command).expect("應提供");
    assert_eq!(kept, vec!["Bash(cd \"/opt/my dir\")".to_string(), "Bash(mytool x *)".to_string()]);
    assert!(allowed_by(command, &kept), "存下的規則應放行原命令");
}

#[test]
fn home_with_quoted_parent_is_refused() {
    // 裁決邊界：`$HOME` 之後含引號或反斜線時不提供（`$HOME/".."` 實際是上一層）
    assert_eq!(rules("cd $HOME/\"..\" && mytool x"), None);
    assert_eq!(rules("cd $HOME/'..' && mytool x"), None);
    assert_eq!(rules("cd $HOME/proj && mytool x"), Some(vec!["Bash(cd $HOME/proj)".to_string(), "Bash(mytool x *)".to_string()]), "對照組");
}

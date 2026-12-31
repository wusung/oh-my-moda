//! D-114（REQ-293 C 節）：`-p` 與子命令在未信任資料夾的行為。
#![cfg(unix)]

use crate::d114_support::*;
use crate::d114_support;

#[track_caller]
fn assert_ignored(sb: &Sandbox, r: &Run, file: &str) {
    assert!(!sb.made().exists(), "mkdir 不得執行：{}", r.stderr);
    let line = ignored_text("1 permissions.allow entry", file);
    assert_eq!(r.stderr.lines().filter(|l| *l == line).count(), 1, "{}", r.stderr);
    assert!(!r.stderr.contains("mkdir:*"), "不得印出規則內容：{}", r.stderr);
    assert!(!r.stdout.contains("Ignoring"), "{}", r.stdout);
}

#[track_caller]
fn assert_applied(sb: &Sandbox, r: &Run) {
    assert!(sb.made().exists(), "mkdir 應執行：{}{}", r.stdout, r.stderr);
    assert!(!r.stderr.contains("Ignoring"), "{}", r.stderr);
}

#[test]
fn ac09_ac13_project_allow_needs_trust() {
    for file in [".claude/settings.json", ".claude/settings.local.json", "ommd.json"] {
        for safe in [&[][..], &["--safe-mode"]] {
            let sb = Sandbox::new();
            sb.write(&format!("proj/{file}"), ALLOW_MKDIR);
            let r = sb.run(&[&["-p", RUN_MKDIR], safe].concat());
            assert_eq!(r.code, Some(0), "{}", r.stderr);
            assert_ignored(&sb, &r, file);
            let r = sb.run(&[&["-p", RUN_MKDIR, "--trust-workspace"], safe].concat());
            assert_applied(&sb, &r);
        }
    }
}

#[test]
fn listed_folder_applies_allow_but_parent_does_not() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", ALLOW_MKDIR);
    sb.trust(&["proj"]);
    assert_applied(&sb, &sb.run(&["-p", RUN_MKDIR]));

    let mut sb = Sandbox::new();
    sb.write("proj/sub/.claude/settings.json", ALLOW_MKDIR);
    sb.trust(&["proj"]);
    sb.cwd("proj/sub");
    assert_ignored(&sb, &sb.run(&["-p", RUN_MKDIR]), ".claude/settings.json");
}

/// 頂層 `allowedTools` 效果等同 `permissions.allow`；多筆時用複數。
#[test]
fn allowed_tools_key_is_covered() {
    let sb = Sandbox::new();
    sb.write("proj/ommd.json", r#"{"permissions":{"allow":["Read"]},"allowedTools":["Bash(mkdir:*)"]}"#);
    let r = sb.run(&["-p", RUN_MKDIR]);
    assert!(!sb.made().exists());
    assert!(r.stderr.lines().any(|l| l == ignored_text("2 permissions.allow entries", "ommd.json")), "{}", r.stderr);
}

#[test]
fn ac10_print_runs_hooks_and_keeps_deny() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", &sb.commands_json("project"));
    let r = sb.run(&["-p", "hi"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(sb.mark("project-hook").exists());

    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"deny":["Bash(mkdir:*)"]}}"#);
    let bypass = ["-p", RUN_MKDIR, "--allowed-tools", "Bash(mkdir:*)"];
    let r = sb.run(&bypass);
    assert!(!sb.made().exists(), "{}", r.stderr);
    sb.write("proj/.claude/settings.json", "{}");
    let r = sb.run(&bypass);
    assert!(sb.made().exists(), "對照組：{}", r.stderr);
}

#[test]
fn ac11_git_does_not_run_repo_programs() {
    let sb = Sandbox::new();
    sb.repo("proj");
    sb.fsmonitor("proj");
    sb.write("proj/.gitattributes", "*.txt filter=x\n");
    let clean = sb.script("clean", "cat");
    sb.git("proj", &["config", "filter.x.clean", clean.to_str().unwrap()]);
    let hook = sb.script("post-index-change", "exit 0");
    sb.git("proj", &["config", "core.hooksPath", hook.parent().unwrap().to_str().unwrap()]);
    sb.write("proj/a.txt", "two\n");
    let r = sb.run(&["-p", "hi", "--trust-workspace"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    for mark in ["fsmonitor", "clean"] {
        assert!(sb.mark(mark).exists(), "對照組 {mark}：{:?}", sb.marks());
    }
    sb.clear_marks();
    sb.write("proj/a.txt", "six\n"); // 同樣大小：git 必須執行 clean 才能比較
    let r = sb.run(&["-p", "hi"]);
    assert_eq!((r.code, r.stdout.trim()), (Some(0), "pong"), "{}", r.stderr);
    assert_eq!(sb.marks(), Vec::<String>::new());
}

/// filter 寫在 include 進來的檔案時同樣略過。
#[test]
fn ac11_included_filter_is_detected() {
    let sb = Sandbox::new();
    sb.repo("proj");
    sb.write("proj/.gitattributes", "*.txt filter=x\n");
    let clean = sb.script("clean", "cat");
    sb.write("proj/extra.cfg", &format!("[filter \"x\"]\n\tclean = {}\n", clean.display()));
    sb.git("proj", &["config", "include.path", "../extra.cfg"]);
    sb.write("proj/a.txt", "two\n"); // 與已提交的內容同大小，git 必須執行 clean 才能比較
    let r = sb.run(&["-p", "hi"]);
    assert_eq!((r.code, sb.marks()), (Some(0), vec![]), "{}", r.stderr);
    let r = sb.run(&["-p", "hi", "--trust-workspace"]);
    assert_eq!((r.code, sb.marks()), (Some(0), vec!["clean".to_string()]), "對照組：{}", r.stderr);
}

/// `-p --worktree`：checkout 不得執行 repo 的 hook；有 filter 時不建立 worktree。
#[test]
fn print_worktree_does_not_run_repo_programs() {
    let sb = Sandbox::new();
    sb.repo("proj");
    sb.script("post-checkout", "exit 0");
    sb.git("proj", &["config", "core.hooksPath", sb.path("bin").to_str().unwrap()]);
    let r = sb.run(&["-p", "hi", "--worktree", "one"]);
    assert_eq!((r.code, sb.marks()), (Some(0), vec![]), "{}", r.stderr);
    assert!(sb.path("proj/.ommd-worktrees/one/a.txt").exists());

    let smudge = sb.script("smudge", "cat");
    sb.git("proj", &["config", "filter.x.smudge", smudge.to_str().unwrap()]);
    let r = sb.run(&["-p", "hi", "--worktree", "two"]);
    assert_eq!((r.code, sb.marks()), (Some(1), vec![]), "{}", r.stderr);
    assert!(!sb.path("proj/.ommd-worktrees/two").exists());
}

#[test]
fn ac27_agent_prompt_ignores_project_allow() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", ALLOW_MKDIR);
    let r = sb.run(&["agent-prompt", "default", RUN_MKDIR]);
    assert_ignored(&sb, &r, ".claude/settings.json");
    let r = sb.run(&["--trust-workspace", "agent-prompt", "default", RUN_MKDIR]);
    assert_applied(&sb, &r);
}

#[test]
fn ac29_settings_flag_is_the_users_choice() {
    for via_env in [false, true] {
        for mode in ["acceptEdits", "bypassPermissions"] {
            let mut sb = Sandbox::new();
            let text = format!(r#"{{"permissions":{{"defaultMode":"{mode}","allow":["Bash(mkdir:*)"]}}}}"#);
            sb.write("proj/ci.json", &text);
            let mut args = vec!["-p", RUN_MKDIR];
            if via_env {
                let file = sb.path("proj/ci.json").display().to_string();
                sb.env("OMMD_SETTINGS_FILE", &file);
            } else {
                args.extend(["--settings", "ci.json"]);
            }
            let r = sb.run(&args);
            assert_applied(&sb, &r);
            assert!(!r.stderr.contains("專案層設定不得放寬"), "{}", r.stderr);
        }
    }
}

/// 不送模型請求的命令：endpoint 未受信任時也放行。
#[test]
fn local_usage_commands_work_with_untrusted_endpoint() {
    let sb = Sandbox::new();
    sb.write("proj/ommd.json", r#"{"model":{"name":"moda","endpoint":"http://endpoint.test","api_key":""}}"#);
    for prompt in ["/usage", "/cost", "/stats", "/usage d", "/usage w", "/usage-credits"] {
        let r = sb.run(&["-p", prompt]);
        assert!(!r.stderr.contains("not sending your API key"), "{prompt}: {}", r.stderr);
        let unavailable = r.stdout.contains("/usage-credits isn't available in this environment.");
        assert_eq!(unavailable, prompt == "/usage-credits", "{prompt}: {}", r.stdout);
    }
    let r = sb.run(&["-p", "/usage", "--output-format", "json"]); // 各種輸出格式都在本機處理（SA-318）
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(r.stdout.contains("\"type\":\"result\"") && !r.stderr.contains("not sending your API key"), "{}{}", r.stdout, r.stderr);
    let r = sb.run(&["-p", "hello"]); // 對照：一般訊息仍被擋下
    assert_eq!(r.code, Some(1));
    assert!(r.stderr.contains("not sending your API key"), "{}", r.stderr);
}

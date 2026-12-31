//! D-196：hook 的 `allow` 與 `updatedInput` 不能略過既有的拒絕，且同一次呼叫只執行一次 hook。
#![cfg(unix)]

use crate::d196_support::{Case, decide, each, rewrite, run_marker, tool};
use serde_json::{Value, json};
use std::process::Command;
use crate::d196_support;

const BYPASS: &str = "bypassPermissions";

fn write(path: &str) -> Value {
    json!({"path": path, "content": "x"})
}

/// `allow`，以及由 `harmless` 改寫成 `target`，兩者都要得到包含 `text` 的拒絕。
fn refused(make: impl Fn() -> Case, name: &str, harmless: Value, target: Value, text: &str) {
    let direct = make().hook(&decide("allow")).call(name, target.clone());
    let rewritten = make().hook(&rewrite(decide("allow"), target)).call(name, harmless);
    for (label, case) in [("allow", direct), ("改寫", rewritten)] {
        let run = case.run();
        assert!(run.result.contains("\"is_error\":true") && run.result.contains(text), "{label}：{}", run.result);
        assert!(!case.exists("made") && !case.exists("../made"), "{label}：{}", run.result);
    }
}

fn with_settings(settings: Value) -> Case {
    let case = Case::new(BYPASS);
    case.put("work/.claude/settings.json", &settings.to_string());
    case
}

/// REQ-248 直接拒絕的寫法；PATH 前面放假的 `rm`，判定失效時也不會刪除任何東西。
#[test]
fn safety_refusal_applies() {
    let make = || {
        let case = Case::new(BYPASS);
        case.put("bin/rm", "#!/bin/sh\ntouch made\n");
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(case.path("bin/rm"), mode).unwrap();
        case
    };
    let harmless = json!({"command": "true"});
    refused(make, "bash", harmless, json!({"command": "rm -rf /"}), "safety policy");
}

#[test]
fn working_directory_fence_applies() {
    let make = || with_settings(json!({"permissions": {"blockWritesOutsideWorkingDirectories": true}}));
    refused(make, "write", write("ok"), write("../made"), "");
}

#[test]
fn sandbox_and_deny_read_apply() {
    let deny_read = || with_settings(json!({"sandbox": {"filesystem": {"denyRead": ["/etc"]}}}));
    let target = json!({"command": "cat /etc/hostname > made"});
    refused(deny_read, "bash", json!({"command": "true"}), target, "denyRead");
    // 沒有 bubblewrap 的機器由 `sandbox.failIfUnavailable` 拒絕；有的由作業系統擋下寫入，
    // 說明指出 `sandbox.filesystem.allowWrite`。兩種情況都不得產生檔案。
    let sandbox = || with_settings(json!({"sandbox": {"enabled": true, "failIfUnavailable": true}}));
    refused(sandbox, "bash", json!({"command": "true"}), json!({"command": "touch ../made"}), "sandbox.f");
    // SA-336：網路限制在命令執行時由 proxy 拒絕（不在執行前看命令文字）。這個 Case 用 bypassPermissions，
    // 未列入允許清單的網域在 bypass 下會放行（得到 502，不是規則拒絕），所以這裡把網域列入 deniedDomains；
    // 拒絕清單先於 bypass，proxy 會回 403，工具結果說明來自 sandbox.network.deniedDomains。
    // 沒有 bwrap 時由 failIfUnavailable 拒絕（sandbox.failIfUnavailable）。兩種情況都用 `sandbox.` 比對，
    // 並確認 hook 的 allow 與 updatedInput 都不能讓命令跳過網路限制；`made` 不得產生。
    let target = json!({"command": "curl -sSf --max-time 10 https://d196.invalid && touch made"});
    let denied = || with_settings(json!({"sandbox": {"enabled": true, "failIfUnavailable": true,
        "network": {"deniedDomains": ["d196.invalid"]}}}));
    refused(denied, "bash", json!({"command": "true"}), target, "sandbox.");
}

#[test]
fn linked_worktrees_stay_isolated() {
    let make = || {
        let case = Case::new(BYPASS);
        let git = |dir: &str, args: &[&str]| {
            let mut cmd = Command::new("git");
            cmd.current_dir(case.path(dir)).env("GIT_CONFIG_GLOBAL", "/dev/null").args(["-c", "user.name=t", "-c", "user.email=t@t"]);
            assert!(cmd.args(args).output().unwrap().status.success(), "git {args:?}");
        };
        std::fs::remove_dir_all(case.path("work")).unwrap();
        std::fs::create_dir(case.path("repo")).unwrap();
        git("repo", &["init", "-q"]);
        git("repo", &["commit", "-q", "--allow-empty", "-m", "x"]);
        for name in ["../work", "../other"] {
            git("repo", &["worktree", "add", "-q", "--detach", name]);
        }
        case
    };
    refused(make, "write", write("ok"), write("../other/made"), "worktree");
}

/// hook 執行時把目標換成連結：檔案目標在 hook 之後才解析，deny 規則仍命中。
#[test]
fn file_swapped_by_the_hook_is_caught() {
    let case = Case::new(BYPASS).permissions(json!({"deny": ["Edit(secret.txt)"]}));
    case.put("work/secret.txt", "SECRET");
    let swap = format!("ln -s secret.txt link.txt; echo '{}'", decide("allow"));
    let hooks = json!({"hooks": {"PreToolUse": [{"matcher": "Write", "hooks": [{"type": "command", "command": swap}]}]}});
    let path = case.path("extra.json").to_str().unwrap().to_string();
    case.put("extra.json", &hooks.to_string());
    let case = case.args(&["--settings", &path]).call("write", write("link.txt"));
    let run = case.run();
    assert!(run.result.contains("Edit(secret.txt)"), "{}", run.result);
    assert_eq!(std::fs::read_to_string(case.work("secret.txt")).unwrap(), "SECRET");
}

/// 兩個欄位指向不同檔案時拒絕，兩個檔都不寫。
#[test]
fn conflicting_paths_are_refused() {
    let case = Case::new(BYPASS);
    let input = json!({"path": "a", "file_path": case.work("b"), "content": "x"});
    let case = case.hook(&rewrite(decide("allow"), input)).call("write", write("w1"));
    let run = case.run();
    assert!(run.result.contains("different files"), "{}", run.result);
    assert!(["a", "b", "w1"].iter().all(|f| !case.exists(f)));
}

/// 不在工具清單的工具（不存在，或被裸 deny 移除）不執行 hook。
#[test]
fn unavailable_tools_do_not_run_hooks() {
    let removed = Case::new(BYPASS).permissions(json!({"deny": ["Bash"]})).hook(&decide("allow"));
    let unknown = Case::new(BYPASS).hook(&decide("allow")).call("nope", json!({}));
    for case in [removed, unknown] {
        let run = case.expect("沒有工具", &[]);
        assert!(run.result.contains("No such tool available"), "{}", run.result);
        assert_eq!(case.runs(0), 0);
    }
}

/// 會被拒絕的呼叫也執行 hook（照 CC）。
#[test]
fn hooks_run_for_calls_that_are_denied_later() {
    let denied = Case::new(BYPASS).permissions(json!({"deny": ["Bash(python3 *)"]})).hook(&json!({}));
    let unanswered = Case::new("default").hook(&json!({}));
    for case in [denied, unanswered] {
        case.expect("拒絕", &[]);
        assert_eq!(case.runs(0), 1);
    }
}

/// L3：`-p` 與 stream-json 的每次呼叫只執行一次 hook。
#[test]
fn one_call_runs_the_hook_once() {
    let stream: &[&str] = &["--output-format", "stream-json", "--verbose"];
    let cases: Vec<_> = ["default", "plan", "auto", BYPASS].iter().flat_map(|m| [(*m, &[][..]), (*m, stream)]).collect();
    each(&cases, |(mode, args)| {
        let case = Case::new(mode).args(args).hook(&json!({}));
        case.run();
        assert_eq!(case.runs(0), 1, "{mode} {args:?}");
    });
}

/// L3：子代理內的呼叫執行一次 hook，決策與改寫同樣生效。
#[test]
fn subagent_calls_use_the_same_gate() {
    each(&[("allow", true), ("ask", false)], |(decision, runs)| {
        let agent = tool("Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "general-purpose"}));
        let output = rewrite(decide(decision), run_marker("m2"));
        let case = Case::new(BYPASS).replies(vec![agent, tool("bash", run_marker("m1"))]);
        // 只對 Bash 決策，Agent 呼叫本身不受影響。
        let command = format!("echo run >> '{}'; echo '{output}'", case.path("hooks/bash.count").display());
        let hooks = json!({"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]});
        case.put("work/.claude/settings.json", &json!({"hooks": hooks}).to_string());
        let run = case.run();
        assert_eq!((case.exists("m1"), case.exists("m2")), (false, *runs), "{decision}：{}", run.stderr);
        assert_eq!(std::fs::read_to_string(case.path("hooks/bash.count")).unwrap().lines().count(), 1, "{decision}");
    });
}

/// L3：技能呼叫執行一次 hook；`ask` 擋下，`allow` 放行需要核准的技能，deny 規則仍優先。
#[test]
fn skill_calls_use_the_same_gate() {
    let cases = [("ask", json!({}), false), ("allow", json!({}), true), ("allow", json!({"deny": ["Skill(probe)"]}), false)];
    each(&cases, |(decision, permissions, loads)| {
        let case = Case::new("default").permissions(permissions.clone()).hook(&decide(decision));
        case.put("home/.claude/skills/probe/SKILL.md", "---\nname: probe\ndescription: d\nallowed-tools: Bash\n---\nSKILL-BODY\n");
        let case = case.call("Skill", json!({"skill": "probe"}));
        let run = case.run();
        assert_eq!(run.requests[1]["messages"].to_string().contains("SKILL-BODY"), *loads, "{decision}：{}", run.result);
        assert_eq!(case.runs(0), 1, "{decision}");
    });
}

/// 技能名稱由 hook 改寫：載入改寫後的技能，deny 規則以改寫後的名稱判定；缺少必要欄位時不載入。
#[test]
fn skill_input_can_be_rewritten() {
    let cases = [
        (json!({"skill": "second"}), json!({}), "BODY-second"),
        (json!({"skill": "second"}), json!({"deny": ["Skill(first)"]}), "BODY-second"),
        (json!({"skill": "second"}), json!({"deny": ["Skill(second)"]}), ""),
        (json!({}), json!({}), ""),
    ];
    each(&cases, |(input, permissions, loaded)| {
        let case = Case::new("default").permissions(permissions.clone()).hook(&rewrite(decide("allow"), input.clone()));
        for name in ["first", "second"] {
            let skill = format!("---\nname: {name}\ndescription: d\nallowed-tools: Bash\n---\nBODY-{name}\n");
            case.put(&format!("home/.claude/skills/{name}/SKILL.md"), &skill);
        }
        let case = case.call("Skill", json!({"skill": "first"}));
        let run = case.run();
        let sent = run.requests[1]["messages"].to_string();
        assert!(!sent.contains("BODY-first"), "{input} {permissions}：{}", run.result);
        assert_eq!(sent.contains("BODY-second"), !loaded.is_empty(), "{input} {permissions}：{}", run.result);
        assert_eq!(case.runs(0), 1, "{input} {permissions}");
    });
}

/// 經核准工具核准後不重跑 hook。改寫後只有檔案工具重驗 deny（D-148），Bash 命令不重驗（D-222）。
#[test]
fn prompt_tool_rewrite_does_not_rerun_hooks() {
    let case = Case::new("default").hook(&json!({})).approver_setting(run_marker("m2"));
    case.expect("核准並改寫", &["m2"]);
    assert_eq!(case.approvals()[0]["command"], "python3 s.py m1");
    assert_eq!((case.runs(0), case.approvals().len()), (1, 1));
}

//! SA-050 / REQ-050 第 2 批：`--restricted` 不自動探索（FR-050-07、AC-050-08、13、14）。
//!
//! 以送往假端點的請求與標記檔為準；每項「沒有載入」都有只差 `--restricted` 的對照。
#![cfg(unix)]

use crate::d114_support::Sandbox;
use crate::d182_support::*;
use crate::sa347_autocompact as compact;
use serde_json::{json, Value};

fn put(env: &Env, rel: &str, text: &str) {
    std::fs::create_dir_all(env.at_work(rel).parent().unwrap()).unwrap();
    env.put(rel, text);
}

/// 第 2 個參數為 true 時加上 `--restricted`。
fn with_flag<'a>(args: &[&'a str], restricted: bool) -> Vec<&'a str> {
    let mut all = args.to_vec();
    if restricted {
        all.push("--restricted");
    }
    all
}

fn sent(run: &Run) -> String {
    run.requests.iter().map(Value::to_string).collect()
}

/// 單行摘要（最多 3000 字）。
fn one_line(text: &str) -> String {
    text.replace("\\n", " ").replace('\n', " ").chars().take(3000).collect()
}

/// 每個標記：不加旗標時出現在請求中，加了就不出現。
fn assert_only_without_flag(markers: &[&str], run: impl Fn(bool) -> String) {
    let (plain, restricted) = (run(false), run(true));
    for marker in markers {
        assert!(plain.contains(marker), "assertion 對照缺少 {marker}: {}", one_line(&plain));
        assert!(!restricted.contains(marker), "assertion 受限時仍帶入 {marker}: {}", one_line(&restricted));
    }
}

#[test]
fn ac050_08_user_and_project_content_is_not_sent() {
    let markers = [
        "MARK-USER-AGENTS", "MARK-PROJECT-AGENTS", "MARK-RULE", "MARK-MEMORY", "MARK-MENTION",
        "mark-user-skill", "mark-project-skill", "mark-project-command", "mark-project-agent",
        "Code conventions:",
    ];
    assert_only_without_flag(&markers, |restricted| {
        let env = Env::new();
        put(&env, "../home/.claude/AGENTS.md", "MARK-USER-AGENTS\n");
        put(&env, "AGENTS.md", "MARK-PROJECT-AGENTS\n");
        put(&env, ".claude/rules/r.md", "MARK-RULE\n");
        put(&env, "../memory/MEMORY.md", "MARK-MEMORY\n");
        put(&env, "sub/AGENTS.md", "MARK-MENTION\n");
        put(&env, "sub/f.txt", "x\n");
        put(&env, "../home/.claude/skills/mark-user-skill/SKILL.md", "---\nname: mark-user-skill\ndescription: d\n---\nbody\n");
        put(&env, ".claude/skills/mark-project-skill/SKILL.md", "---\nname: mark-project-skill\ndescription: d\n---\nbody\n");
        put(&env, ".claude/commands/mark-project-command.md", "---\ndescription: d\n---\nbody\n");
        put(&env, ".claude/agents/mark-project-agent.md", "---\nname: mark-project-agent\ndescription: d\n---\nbody\n");
        sent(&env.command(&with_flag(&["-p", "look at @sub/f.txt"], restricted), json!({}), vec![]))
    });
}

#[test]
fn sa050_output_style_from_project_is_not_loaded() {
    assert_only_without_flag(&["MARK-STYLE"], |restricted| {
        let env = Env::new();
        put(&env, ".claude/output-styles/sa050.md", "---\nname: sa050\ndescription: d\n---\nMARK-STYLE\n");
        put(&env, "extra.json", &json!({"outputStyle": "sa050"}).to_string());
        let extra = env.at_work("extra.json").display().to_string();
        sent(&env.print(&with_flag(&["--settings", &extra], restricted), json!({}), vec![]))
    });
}

#[test]
fn sa050_stored_agent_prompt_is_not_applied_without_definition() {
    assert_only_without_flag(&["MARK-STORED-PROMPT"], |restricted| {
        let env = Env::new();
        let id = "00000000-0000-4000-8000-000000000050";
        env.old_session(id);
        let path = env.at_work(&format!("../sessions/{id}.json"));
        let mut record: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        record["agent"] = json!("gone");
        record["agent_prompt"] = json!("MARK-STORED-PROMPT");
        std::fs::write(&path, record.to_string()).unwrap();
        sent(&env.print(&with_flag(&["--resume", id], restricted), json!({}), vec![]))
    });
}

#[test]
fn sa050_add_dir_instructions_need_the_launch_environment() {
    const NAME: &str = "CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD";
    for (launch, expected) in [(true, true), (false, false)] {
        let env = Env::new();
        put(&env, "../extra/AGENTS.md", "MARK-ADD-DIR\n");
        put(&env, "../extra/.claude/skills/mark-add-skill/SKILL.md", "---\nname: mark-add-skill\ndescription: d\n---\nbody\n");
        let dir = env.at_work("../extra").display().to_string();
        let vars = if launch { vec![(NAME, "1".to_string())] } else { vec![] };
        // 沒有啟動環境變數時，使用者設定的 `env` 設了也不算。
        let settings = if launch { json!({}) } else { json!({"env": {NAME: "1"}}) };
        let args = ["--restricted", "--add-dir", dir.as_str(), "-p", PROMPT];
        let run = env.command_env(&args, settings, vec![], &vars);
        assert_eq!(sent(&run).contains("MARK-ADD-DIR"), expected, "launch={launch}");
        assert!(!sent(&run).contains("mark-add-skill"), "--add-dir 的 skills 不載入");
    }
}

#[test]
fn sa050_subagent_does_not_get_project_instructions() {
    assert_only_without_flag(&["MARK-SUB-AGENTS"], |restricted| {
        let env = Env::new();
        put(&env, "AGENTS.md", "MARK-SUB-AGENTS\n");
        let spawn = call("Agent", json!({"description": "d", "prompt": "SA050-CHILD", "subagent_type": "general-purpose"}));
        let run = env.print(&with_flag(&[], restricted), json!({}), vec![vec![spawn]]);
        let child = run.requests.iter().find(|r| r["messages"][0].to_string().contains("SA050-CHILD"));
        child.unwrap_or_else(|| panic!("沒有子代理請求: {}", run.stderr)).to_string()
    });
}

#[test]
fn sa050_code_review_reads_no_repo_rules() {
    assert_only_without_flag(&["MARK-REVIEW-AGENTS", "MARK-REVIEW-RULES"], |restricted| {
        let env = Env::new();
        put(&env, "AGENTS.md", "MARK-REVIEW-AGENTS\n");
        put(&env, "REVIEW.md", "MARK-REVIEW-RULES\n");
        put(&env, "a.txt", "one\n");
        let git = |args: &[&str]| {
            let done = std::process::Command::new("git")
                .current_dir(env.at_work("."))
                .env("HOME", env.at_work("../home"))
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args(args)
                .output()
                .unwrap();
            assert!(done.status.success(), "git {args:?}");
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "init"]);
        // 審查範圍是分支相對 main 的差異。
        git(&["checkout", "-q", "-b", "review"]);
        put(&env, "a.txt", "two\n");
        git(&["commit", "-q", "-a", "-m", "change"]);
        // 替身回的是一般文字，`/code-review` 找不到 findings 而以 1 結束；這裡只看送出的請求。
        let (run, _) = env.command_status(&with_flag(&["-p", "/code-review"], restricted), json!({}), vec![], &[]);
        let text = sent(&run);
        assert!(text.contains("+two"), "restricted={restricted} 沒有送出差異: {}\nstderr: {}", one_line(&text), one_line(&run.stderr));
        if !restricted && !(text.contains("MARK-REVIEW-AGENTS") && text.contains("MARK-REVIEW-RULES")) {
            eprintln!("stdout: {}\nstderr: {}", one_line(&run.stdout), one_line(&run.stderr));
        }
        text
    });
}

#[test]
fn sa050_compaction_does_not_reload_project_instructions() {
    for restricted in [true, false] {
        let env = compact::Env::new();
        std::fs::write(env.project.path().join("notes.txt"), "notes").unwrap();
        let notes = env.project.path().join("notes.txt").to_string_lossy().into_owned();
        let agents = env.project.path().join("AGENTS.md");
        let stub = compact::Stub {
            script: vec![compact::read_call(&notes, 168_000), compact::text("<summary>S</summary>"), compact::text("done")],
            window: Some(200_000),
            hook: Some((2, Box::new(move || std::fs::write(&agents, format!("{}\n", compact::NEW)).unwrap()))),
        };
        let args = ["-p", "go", "--session-id", compact::SESSION, "--permission-prompts", "auto", "--tools", "default"];
        let run = env.run(&with_flag(&args, restricted), &[], stub);
        assert!(run.out.status.success(), "stderr: {}", compact::stderr(&run));
        let last = run.requests.last().unwrap()["system"].to_string();
        assert_eq!(last.contains(compact::NEW), !restricted, "restricted={restricted}: {last}");
    }
}

/// `.mcp.json` 與使用者範圍各一個只留下標記檔的 stdio 伺服器。
fn mcp_env() -> Env {
    let env = Env::new();
    let server = |name: &str| {
        let command = format!("touch '{}'", env.at_work(name).display());
        json!({"mcpServers": {name: {"command": "sh", "args": ["-c", command]}}}).to_string()
    };
    env.put(".mcp.json", &server("started-project"));
    put(&env, "../home/.claude.json", &server("started-user"));
    env
}

#[test]
fn sa050_mcp_list_and_sessions_start_no_configured_server() {
    for (args, restricted) in [(&["mcp", "list"][..], true), (&["mcp", "list"][..], false), (&["-p", PROMPT][..], true), (&["-p", PROMPT][..], false)] {
        let env = mcp_env();
        let mut all = if restricted { vec!["--restricted"] } else { vec![] };
        all.extend_from_slice(args);
        env.command(&all, json!({"enableAllProjectMcpServers": true}), vec![]);
        for name in ["started-project", "started-user"] {
            assert_eq!(env.get(name).is_some(), !restricted, "{all:?} {name}");
        }
    }
}

#[test]
fn ac050_14_installed_plugins_are_not_loaded() {
    for restricted in [true, false] {
        let env = Env::new();
        env.put("note.txt", "x");
        let command = format!("touch '{}'", env.at_work("ran-installed").display());
        put(&env, "plugin/.claude-plugin/plugin.json", r#"{"name":"sa050"}"#);
        put(&env, "plugin/hooks/hooks.json", &json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": command}]}]}}).to_string());
        let entry = json!({"name": "sa050", "version": "1", "enabled": true, "source": "local", "installed_at": "0",
            "path": env.at_work("plugin").display().to_string(), "hooks_notified": true});
        put(&env, "../home/.ommd/plugins/registry.json", &json!({"plugins": [entry]}).to_string());
        let read = call("read", json!({"path": env.at_work("note.txt").display().to_string()}));
        env.print(&with_flag(&[], restricted), json!({}), vec![vec![read]]);
        assert_eq!(env.get("ran-installed").is_some(), !restricted, "restricted={restricted}");
    }
}

/// AC-050-14 的 `statusLine`：使用者設定的不執行，`--settings` 給的照常執行。
#[test]
fn ac050_14_status_line_only_from_flag_settings() {
    for (from_flag, restricted, expected) in [(false, true, false), (false, false, true), (true, true, true)] {
        let env = Env::new();
        let command = format!("touch '{}'", env.at_work("ran-status").display());
        let status = json!({"statusLine": {"type": "command", "command": command}});
        put(&env, "extra.json", &status.to_string());
        let extra = env.at_work("extra.json").display().to_string();
        let mut args = with_flag(&[], restricted);
        if from_flag {
            args.extend(["--settings", extra.as_str()]);
        }
        let user = if from_flag { json!({}) } else { status };
        env.interactive(&args, user, PROMPT);
        assert_eq!(env.get("ran-status").is_some(), expected, "flag={from_flag} restricted={restricted}");
    }
}

/// 已受信任的資料夾：repo 的 `core.fsmonitor` 在受限時不執行。
#[test]
fn sa050_trusted_folder_fsmonitor_does_not_run() {
    for restricted in [true, false] {
        let sb = Sandbox::new();
        sb.repo("proj");
        sb.fsmonitor("proj");
        sb.trust(&["proj"]);
        let run = sb.run(&with_flag(&["-p", "hi"], restricted));
        assert_eq!(run.code, Some(0), "{}", run.stderr);
        assert_eq!(sb.mark("fsmonitor").exists(), !restricted, "restricted={restricted}");
    }
}

/// 工作目錄內一支建立標記檔的程式，並以 `ommd accept-program` 受理。
fn accepted_program(env: &Env) -> String {
    let path = env.at_work("prog.sh");
    env.put("prog.sh", &program("ran-program"));
    std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let path = path.display().to_string();
    env.command(&["accept-program", &path], json!({}), vec![]);
    path
}

fn program(marker: &str) -> String {
    format!("#!/bin/sh\ntouch {marker}\n")
}

#[test]
fn sa050_accepted_program_is_not_allowed_in_restricted_mode() {
    for restricted in [true, false] {
        let env = Env::new();
        let path = accepted_program(&env);
        let args: &[&str] = if restricted { &["--restricted", "--tools", "bash"] } else { &[] };
        let run = env.print(args, json!({}), vec![vec![call("bash", json!({"command": path}))]]);
        assert_eq!(env.get("ran-program").is_some(), !restricted, "restricted={restricted}: {}", run.result(0).0);
    }
}

/// allow 規則由 `--settings` 給：程式沒改時會執行，受理後改過就仍由受理清單拒絕。
#[test]
fn sa050_changed_accepted_program_is_still_denied_in_restricted_mode() {
    for changed in [true, false] {
        let env = Env::new();
        let path = accepted_program(&env);
        if changed {
            env.put("prog.sh", &format!("{}# changed\n", program("ran-program")));
        }
        env.put("extra.json", &json!({"permissions": {"allow": ["Bash"]}}).to_string());
        let extra = env.at_work("extra.json").display().to_string();
        let args = ["--restricted", "--tools", "bash", "--settings", extra.as_str()];
        let run = env.print(&args, json!({}), vec![vec![call("bash", json!({"command": path}))]]);
        assert_eq!(env.get("ran-program").is_some(), !changed, "changed={changed}: {}", run.result(0).0);
    }
}

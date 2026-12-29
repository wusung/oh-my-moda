//! REQ-332 第 1b 段：代理檔的工具上限、`maxTurns`、`--agent` 與其他入口（FR-332-08、AC-332-12）。
//!
//! 隔離 HOME、本機 stub、假權杖；以 stub 收到的請求判定。

use crate::sa381_agent_files::{
    agent_call, any_request_contains, dirs, is_sub, project_agent, run, sub_count, text, tool_names, tool_use, Run, BIN,
};
use serde_json::{json, Value};
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// 主會話與子代理第一個請求的工具名稱。
fn tools_of(r: &Run) -> (Vec<String>, Vec<String>) {
    let first = |sub: bool| r.requests.iter().find(|q| is_sub(q) == sub).map(tool_names);
    let main = first(false).expect("主會話請求");
    let sub = first(true).unwrap_or_else(|| panic!("沒有子代理請求：{}", r.stderr));
    (main, sub)
}

// ---------- FR-332-08：不得超出主會話的工具 ----------

/// 主會話少了 `bash` 時，不論代理檔有沒有列出 `Bash`，子代理都沒有 `bash`，且工具是主會話的子集。
/// 對照：主會話沒有限制時，同樣的代理有 `bash`。
#[test]
fn subagent_tools_never_exceed_the_main_session() {
    let none = json!({});
    let deny = json!({"permissions": {"deny": ["Bash"]}});
    let rows: [(&[&str], &Value, bool); 5] = [
        (&[], &none, true),
        (&["--allowed-tools", "Read"], &none, true), // 只免詢問，不縮減工具
        (&["--disallowed-tools", "Bash"], &none, false),
        (&["--tools=Read,Write,Agent"], &none, false),
        (&[], &deny, false),
    ];
    for (args, settings, has_bash) in rows {
        for extra in ["", "tools: Bash, Read\n"] {
            let (home, work) = dirs();
            project_agent(work.path(), "zt", extra);
            let r = run(args, home.path(), work.path(), settings, vec![agent_call("zt"), text("sub"), text("end")]);
            let (main, sub) = tools_of(&r);
            let case = format!("{args:?} {settings} {extra:?}\nmain={main:?}\nsub={sub:?}");
            assert!(sub.contains(&"read".to_string()), "{case}");
            assert_eq!(main.contains(&"bash".to_string()), has_bash, "{case}");
            assert_eq!(sub.contains(&"bash".to_string()), has_bash, "{case}");
            let extra_tools: Vec<_> = sub.iter().filter(|t| !main.contains(t)).collect();
            assert!(extra_tools.is_empty(), "子代理多出 {extra_tools:?}：{case}");
        }
    }
}

// ---------- maxTurns ----------

/// 子代理每回合都呼叫工具，實際送出的請求數就是生效的上限（收尾請求計入）。
/// `-p` 預設沒有上限，代理的 `maxTurns` 也要生效；`--max-turns` 較小時以它為準。
#[test]
fn max_turns_limits_the_subagent() {
    let agent_limit = "maxTurns in the agent definition";
    let rows: [(&[&str], u32, usize, &str); 4] = [
        (&[], 2, 2, agent_limit),
        (&[], 1, 1, agent_limit),
        (&["--max-turns", "5"], 2, 2, agent_limit),
        (&["--max-turns", "3"], 9, 3, "--max-turns"),
    ];
    for (args, max_turns, expected, source) in rows {
        let (home, work) = dirs();
        project_agent(work.path(), "zt", &format!("tools: Read\nmaxTurns: {max_turns}\n"));
        // 路徑每次不同，避免先被「沒有進展」偵測中止；上限沒生效時子代理會多送一個請求。
        let mut script = vec![agent_call("zt")];
        script.extend((0..expected).map(|i| tool_use("read", json!({"path": format!("missing-{i}.txt")}))));
        script.push(text("end"));
        let r = run(args, home.path(), work.path(), &json!({}), script);
        let case = format!("{args:?} maxTurns={max_turns} stderr={}", r.stderr);
        assert_eq!(sub_count(&r), expected, "{case}");
        assert!(any_request_contains(&r, &format!("Limit {expected} set by {source}")), "{case}");
        assert!(!r.stderr.contains("maxTurns（"), "maxTurns 已套用，不應警告：{case}");
    }
}

/// 對照：沒有 `maxTurns` 時，同樣的子代理可以跑完 4 個回合。
#[test]
fn without_max_turns_the_subagent_finishes() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let mut script = vec![agent_call("zt")];
    script.extend((0..3).map(|i| tool_use("read", json!({"path": format!("missing-{i}.txt")}))));
    script.extend([text("SUB-DONE"), text("end")]);
    let r = run(&[], home.path(), work.path(), &json!({}), script);
    assert_eq!(sub_count(&r), 4, "stderr={}", r.stderr);
    assert!(any_request_contains(&r, "SUB-DONE") && !any_request_contains(&r, "maximum iterations"));
}

// ---------- --agent、AC-332-12 ----------

/// `--agent <名稱>` 選用代理檔：主會話的系統提示含代理內文，工具只有代理列出的。
/// 對照：不加 `--agent` 時主會話沒有代理內文。
#[test]
fn agent_flag_selects_an_agent_file() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let selected = run(&["--agent", "zt"], home.path(), work.path(), &json!({}), vec![text("end")]);
    assert!(selected.success, "stderr={}", selected.stderr);
    assert!(is_sub(&selected.requests[0]), "主會話應使用代理內文");
    assert_eq!(tool_names(&selected.requests[0]), vec!["read".to_string()]);
    let plain = run(&[], home.path(), work.path(), &json!({}), vec![text("end")]);
    assert!(!plain.requests.is_empty() && sub_count(&plain) == 0, "stderr={}", plain.stderr);
}

/// AC-332-12：代理目錄內有指向 repo 根、`/` 與自己的連結 → 正常啟動，正常的代理仍可委派。
#[cfg(unix)]
#[test]
fn links_to_parent_directories_do_not_block_startup() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let agents = work.path().join(".claude/agents");
    for (name, target) in [("up", work.path()), ("root", Path::new("/")), ("self", agents.as_path())] {
        std::os::unix::fs::symlink(target, agents.join(name)).unwrap();
    }
    let r = run(&[], home.path(), work.path(), &json!({}), vec![agent_call("zt"), text("SUB-OK"), text("end")]);
    assert!(r.success, "stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "stderr={}", r.stderr);
}

// ---------- 其他入口 ----------

/// 不送模型請求的子命令；端點指向沒有服務的連接埠。
fn command(args: &[&str], home: &Path, work: &Path) -> Output {
    let settings_file = home.join("settings.json");
    std::fs::write(&settings_file, "{}").unwrap();
    Command::new(BIN)
        .args(args)
        .env("HOME", home)
        .env("OMMD_BASE_URL", "http://127.0.0.1:9")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .current_dir(work)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// `agent-prompt --json` 列出代理檔；警告只到 stderr，stdout 仍是合法 JSON。`--bare`、`--safe-mode` 不列。
#[test]
fn agent_prompt_lists_agent_files() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "effort: low\n");
    let rows: [(&[&str], bool); 3] = [(&[], true), (&["--bare"], false), (&["--safe-mode"], false)];
    for (flags, listed) in rows {
        let out = command(&[flags, &["agent-prompt", "--json"]].concat(), home.path(), work.path());
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{flags:?}：{stderr}");
        let types: Vec<Value> = serde_json::from_slice(&out.stdout).expect("stdout 應為 JSON");
        assert!(!types.is_empty(), "內建代理應在清單中");
        assert_eq!(types.iter().any(|t| t["name"] == "zt"), listed, "{flags:?}：{stderr}");
        assert_eq!(stderr.contains("effort"), listed, "{flags:?}：{stderr}");
    }
}

/// `subagent create --agent zt` 認得代理檔；`--bare`、`--safe-mode` 時是未知的代理。
#[test]
fn subagent_create_accepts_agent_files() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "");
    let rows: [(&[&str], bool); 3] = [(&[], true), (&["--bare"], false), (&["--safe-mode"], false)];
    for (flags, created) in rows {
        let out = command(&[flags, &["subagent", "create", "--agent", "zt"]].concat(), home.path(), work.path());
        let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert_eq!(stdout.contains("Created subagent:"), created, "{flags:?}：{stdout}{stderr}");
        assert_eq!(stderr.contains("Error:"), !created, "{flags:?}：{stderr}");
    }
}

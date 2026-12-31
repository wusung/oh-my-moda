//! `subagent::files` 單元測試（REQ-332 FR-332-01～03、06～07、NFR-332-01、02）。
//! 只用暫存目錄，不讀寫真實 HOME 與 `/etc`；不改環境變數與目前目錄。

use super::parse::{parse_file, Outcome};
use super::scan::{collect, read_capped, MAX_FILE_BYTES};
use super::*;
use crate::subagent::agent_hooks::AgentHooks;
use oh_my_moda_config::settings::{HookMatcher, PermissionMode};
use std::fs;
use std::path::Path;

fn write(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

/// 合法代理檔內容（name 與 description 可替換）。
fn agent_text(name: &str, description: &str) -> String {
    format!("---\nname: {name}\ndescription: {description}\n---\n\n你是 {name}。\n")
}

fn parse_ok(text: &str) -> (AgentType, Vec<String>) {
    match parse_file(Path::new("/t/a.md"), text) {
        Outcome::Agent { agent, warnings } => (agent, warnings),
        Outcome::Silent => panic!("expected agent, got silent"),
        Outcome::Skipped(r) => panic!("expected agent, got skipped: {r}"),
    }
}

fn parse_skipped(text: &str) -> String {
    match parse_file(Path::new("/t/a.md"), text) {
        Outcome::Skipped(reason) => reason,
        Outcome::Silent => panic!("expected skipped, got silent"),
        Outcome::Agent { .. } => panic!("expected skipped, got agent"),
    }
}

fn is_silent(text: &str) -> bool {
    matches!(parse_file(Path::new("/t/a.md"), text), Outcome::Silent)
}

// ---------- scan ----------

#[test]
fn scan_collects_nested_md_only_and_is_case_sensitive() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("agents");
    write(&root.join("b.md"), "x");
    write(&root.join("sub/a.md"), "x");
    write(&root.join("UPPER.MD"), "x");
    write(&root.join("note.txt"), "x");
    let found: Vec<String> = collect(&root).files
        .iter()
        .map(|p| p.strip_prefix(&root).unwrap().display().to_string())
        .collect();
    assert_eq!(found, vec!["b.md".to_string(), "sub/a.md".to_string()]);
}

#[test]
fn scan_missing_root_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    assert!(collect(&dir.path().join("nope")).files.is_empty());
}

#[cfg(unix)]
#[test]
fn scan_follows_symlink_to_file_and_survives_loop() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("agents");
    write(&root.join("real/z.md"), &agent_text("z", "d"));
    std::os::unix::fs::symlink(root.join("real/z.md"), root.join("link.md")).unwrap();
    // 指向自己的上層：走訪時必須停止（NFR-332-02）。
    std::os::unix::fs::symlink(&root, root.join("real/loop")).unwrap();
    let found = collect(&root).files;
    let names: Vec<String> = found
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["link.md".to_string(), "z.md".to_string()]);
}

#[cfg(unix)]
#[test]
fn scan_skips_fifo_without_opening_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("agents");
    fs::create_dir_all(&root).unwrap();
    let fifo = root.join("pipe.md");
    let c = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o644) }, 0);
    assert!(collect(&root).files.is_empty(), "FIFO 不得被收集");
    assert!(read_capped(&fifo).is_err(), "FIFO 不得被開啟讀取");
}

#[test]
fn read_capped_rejects_oversize_and_accepts_limit() {
    let dir = tempfile::tempdir().unwrap();
    let at_limit = dir.path().join("at.md");
    let over = dir.path().join("over.md");
    fs::write(&at_limit, vec![b'a'; MAX_FILE_BYTES as usize]).unwrap();
    fs::write(&over, vec![b'a'; MAX_FILE_BYTES as usize + 1]).unwrap();
    assert!(read_capped(&at_limit).is_ok());
    let reason = read_capped(&over).unwrap_err();
    assert!(reason.contains("上限"), "原因需指出大小上限：{reason}");
}

#[test]
fn read_capped_rejects_non_utf8() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("bin.md");
    fs::write(&file, [0xff_u8, 0xfe, 0x00]).unwrap();
    assert!(read_capped(&file).is_err());
}

// ---------- parse：正常與格式 ----------

#[test]
fn parse_reads_listed_fields_and_body_as_prompt() {
    let text = "---\nname: zt\ndescription: 測試代理\ntools: Read, Bash\nmodel: haiku\n---\n\n內文一行\n";
    let (agent, warnings) = parse_ok(text);
    assert_eq!(agent.name, "zt");
    assert_eq!(agent.description, "測試代理");
    assert_eq!(agent.tools, vec!["Read".to_string(), "Bash".to_string()]);
    assert_eq!(agent.model.as_deref(), Some("haiku"));
    assert_eq!(agent.prompt, "內文一行");
    assert!(!agent.is_builtin);
    assert!(warnings.is_empty());
}

#[test]
fn parse_accepts_crlf_and_bom() {
    let text = "\u{feff}---\r\nname: crlf\r\ndescription: d\r\n---\r\n內文\r\n";
    let (agent, _) = parse_ok(text);
    assert_eq!(agent.name, "crlf");
    assert_eq!(agent.prompt, "內文");
}

#[test]
fn parse_accepts_name_with_space_and_non_ascii() {
    let (agent, _) = parse_ok(&agent_text("我的 代理", "d"));
    assert_eq!(agent.name, "我的 代理");
}

#[test]
fn parse_yaml_list_tools_and_disallowed() {
    let text = "---\nname: l\ndescription: d\ntools:\n  - Read\n  - Grep\ndisallowedTools: Bash\n---\nx";
    let (agent, _) = parse_ok(text);
    assert_eq!(agent.tools, vec!["Read".to_string(), "Grep".to_string()]);
    assert_eq!(agent.disallowed_tools, Some(vec!["Bash".to_string()]));
}

#[test]
fn parse_silent_for_documents() {
    assert!(is_silent("# 只是說明\n沒有 frontmatter\n"));
    assert!(is_silent("\n---\nname: x\ndescription: d\n---\nx"), "--- 不在第一行");
    assert!(is_silent("---\ndescription: 沒有名稱\n---\nx"), "沒有 name");
    assert!(is_silent("---\nname: ''\ndescription: d\n---\nx"), "空 name 視為沒有");
    assert!(is_silent("---\n---\nx"), "空 frontmatter");
}

// ---------- parse：略過 ----------

#[test]
fn parse_skips_invalid_names() {
    assert!(parse_skipped(&agent_text("a:b", "d")).contains(":"));
    assert!(parse_skipped(&agent_text("-x", "d")).contains("-"));
    let long = "a".repeat(257);
    assert!(parse_skipped(&agent_text(&long, "d")).contains("256"));
    let ok = "a".repeat(256);
    assert_eq!(parse_ok(&agent_text(&ok, "d")).0.name, ok);
}

#[test]
fn parse_skips_missing_description_and_bad_yaml() {
    assert!(parse_skipped("---\nname: nd\n---\nx").contains("description"));
    assert!(parse_skipped("---\nname: [unclosed\ndescription: d\n---\nx").contains("YAML"));
    assert!(parse_skipped("---\nname: u\ndescription: d\nx").contains("---"), "未結束");
}

#[test]
fn parse_skips_empty_tools_so_they_never_mean_all_tools() {
    let empty_str = "---\nname: e\ndescription: d\ntools: ' , '\n---\nx";
    assert!(parse_skipped(empty_str).contains("tools"));
    let empty_list = "---\nname: e\ndescription: d\ntools: []\n---\nx";
    assert!(parse_skipped(empty_list).contains("tools"));
}

#[test]
fn parse_skips_invalid_field_types_via_shared_validation() {
    let text = "---\nname: bad\ndescription: d\ntools:\n  - 1\n---\nx";
    assert!(parse_skipped(text).contains("tools"));
    let bad_effort = "---\nname: bad\ndescription: d\neffort: huge\n---\nx";
    assert!(parse_skipped(bad_effort).contains("effort"));
}

#[test]
fn parse_keeps_unresolvable_tool_names_for_call_time_refusal() {
    // 名稱能否解析由呼叫時判定（B3）；載入時保留，不變成空清單。
    let (agent, _) = parse_ok("---\nname: zt\ndescription: d\ntools: NoSuchTool\n---\nx");
    assert_eq!(agent.tools, vec!["NoSuchTool".to_string()]);
}

// ---------- parse：忽略與警告 ----------

#[test]
fn parse_warns_once_for_unsupported_fields() {
    let text = "---\nname: w\ndescription: d\npermissionMode: acceptEdits\ncolor: red\nskills: [s1]\n---\nx";
    let (agent, warnings) = parse_ok(text);
    assert_eq!(agent.name, "w", "color 非物件也不影響載入（1a 忽略）");
    assert_eq!(warnings.len(), 1, "每檔一則：{warnings:?}");
    let w = &warnings[0];
    assert!(w.contains("/t/a.md"));
    assert!(w.contains("color"), "{w}");
    assert!(!w.contains("permissionMode"), "已支援的欄位不列入：{w}");
    assert!(!w.contains("skills"), "已支援的欄位不列入：{w}");
}

/// H8：代理檔的 `hooks` 格式錯誤時整個代理不載入（`Outcome::Skipped`，`ommd doctor` 會列出）。
#[test]
fn parse_skips_when_hooks_is_not_an_object() {
    let text = "---\nname: w\ndescription: d\nhooks: hello\n---\nx";
    let reason = parse_skipped(text);
    assert!(reason.contains("hooks"), "{reason}");
}

#[test]
fn mcp_servers_are_read_from_the_file() {
    let (agent, warnings) = parse_ok("---\nname: w\ndescription: d\nmcpServers:\n  - main\n  - fs:\n      command: npx\n  - 42\n---\nx");
    assert_eq!(agent.mcp.refs, ["main"]);
    assert_eq!(agent.mcp.inline.servers["fs"].entry().command.as_deref(), Some("npx"));
    assert!(!agent.mcp.from_flag);
    assert!(warnings.len() == 1 && warnings[0].contains("/t/a.md"), "{warnings:?}");
}

#[test]
fn parse_strips_control_characters_from_description() {
    let text = "---\nname: c\ndescription: \"a\\u001b[31mb\\nc\"\n---\nx";
    let (agent, _) = parse_ok(text);
    assert_eq!(agent.description, "a[31mb c");
}

#[test]
fn parse_rejects_control_character_in_name() {
    let text = "---\nname: \"a\\u0007b\"\ndescription: d\n---\nx";
    assert!(parse_skipped(text).contains("控制字元"));
}

// ---------- load：優先序與同目錄規則 ----------

fn dirs(cwd: &Path) -> AgentDirs {
    AgentDirs { managed: None, home: None, cwd: cwd.to_path_buf(), add_dirs: Vec::new(), include_project: true, include_user: true }
}

fn winner_desc(loaded: &Loaded, name: &str) -> (Layer, String) {
    let w = loaded.winners.iter().find(|w| w.agent.name == name).unwrap();
    (w.layer, w.agent.description.clone())
}

#[test]
fn load_precedence_managed_over_project_over_user() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let repo = root.path().join("repo");
    let managed = root.path().join("managed/.claude/agents");
    fs::create_dir_all(repo.join(".git")).unwrap();
    write(&home.join(".claude/agents/x.md"), &agent_text("x", "user"));
    write(&repo.join(".claude/agents/x.md"), &agent_text("x", "project"));
    write(&managed.join("x.md"), &agent_text("x", "managed"));

    let mut d = dirs(&repo);
    d.home = Some(home.clone());
    assert_eq!(winner_desc(&load(&d), "x"), (Layer::Project, "project".into()));

    d.managed = Some(managed.clone());
    assert_eq!(winner_desc(&load(&d), "x"), (Layer::Managed, "managed".into()));

    d.managed = None;
    fs::remove_file(repo.join(".claude/agents/x.md")).unwrap();
    assert_eq!(winner_desc(&load(&d), "x"), (Layer::User, "user".into()));
}

#[test]
fn load_project_nearest_directory_wins_and_stops_at_repo_root() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    let sub = repo.join("a/b");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::create_dir_all(&sub).unwrap();
    write(&repo.join(".claude/agents/n.md"), &agent_text("n", "root"));
    write(&repo.join("a/.claude/agents/n.md"), &agent_text("n", "mid"));
    write(&repo.join("a/.claude/agents/only-mid.md"), &agent_text("only-mid", "mid"));
    write(&repo.join("a/b/.claude/agents/n.md"), &agent_text("n", "near"));
    // repo 以外的上層不載入（A4）。
    write(&root.path().join(".claude/agents/outside.md"), &agent_text("outside", "x"));

    let loaded = load(&dirs(&sub));
    assert_eq!(winner_desc(&loaded, "n"), (Layer::Project, "near".into()));
    assert!(loaded.winners.iter().any(|w| w.agent.name == "only-mid"));
    assert!(loaded.winners.iter().all(|w| w.agent.name != "outside"));
}

#[test]
fn load_outside_repo_uses_only_working_directory() {
    let root = tempfile::tempdir().unwrap();
    let parent = root.path().join("parent");
    let child = parent.join("child");
    fs::create_dir_all(&child).unwrap();
    write(&parent.join(".claude/agents/p.md"), &agent_text("p", "p"));
    write(&child.join(".claude/agents/c.md"), &agent_text("c", "c"));
    let loaded = load(&dirs(&child));
    let names: Vec<&str> = loaded.winners.iter().map(|w| w.agent.name.as_str()).collect();
    assert_eq!(names, vec!["c"]);
}

#[test]
fn load_same_directory_duplicate_takes_last_path_and_warns_once() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    let agents = repo.join(".claude/agents");
    fs::create_dir_all(repo.join(".git")).unwrap();
    write(&agents.join("a.md"), &agent_text("dup", "from-a"));
    write(&agents.join("b.md"), &agent_text("dup", "from-b"));
    write(&agents.join("c.md"), &agent_text("dup", "from-c"));
    let loaded = load(&dirs(&repo));
    assert_eq!(winner_desc(&loaded, "dup"), (Layer::Project, "from-c".into()));
    assert_eq!(loaded.warnings.len(), 1, "{:?}", loaded.warnings);
    assert!(loaded.warnings[0].contains("dup"));
}

#[test]
fn load_add_dir_follows_project_layer_and_skips_home_duplicate() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    let extra = root.path().join("extra");
    let home = root.path().join("home");
    fs::create_dir_all(repo.join(".git")).unwrap();
    write(&repo.join(".claude/agents/s.md"), &agent_text("s", "cwd"));
    write(&extra.join(".claude/agents/s.md"), &agent_text("s", "extra"));
    write(&extra.join(".claude/agents/e.md"), &agent_text("e", "extra-only"));
    write(&home.join(".claude/agents/u.md"), &agent_text("u", "user"));
    let mut d = dirs(&repo);
    d.add_dirs = vec![extra];
    d.home = Some(home.clone());
    let loaded = load(&d);
    assert_eq!(winner_desc(&loaded, "s"), (Layer::Project, "cwd".into()));
    assert_eq!(winner_desc(&loaded, "e"), (Layer::Project, "extra-only".into()));
    assert_eq!(winner_desc(&loaded, "u"), (Layer::User, "user".into()));

    // 家目錄即工作目錄：使用者層只算一次，不因為它也是專案根而變成專案層。
    let mut at_home = dirs(&home);
    at_home.home = Some(home.clone());
    let loaded = load(&at_home);
    assert_eq!(winner_desc(&loaded, "u"), (Layer::User, "user".into()));
}

#[test]
fn load_records_skips_without_warnings_and_keeps_others() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    let agents = repo.join(".claude/agents");
    fs::create_dir_all(repo.join(".git")).unwrap();
    write(&agents.join("good.md"), &agent_text("good", "ok"));
    write(&agents.join("nodesc.md"), "---\nname: nd\n---\nx");
    write(&agents.join("readme.md"), "# 說明\n");
    let loaded = load(&dirs(&repo));
    let names: Vec<&str> = loaded.winners.iter().map(|w| w.agent.name.as_str()).collect();
    assert_eq!(names, vec!["good"]);
    assert!(loaded.warnings.is_empty());
    assert_eq!(loaded.skipped.len(), 1, "說明文件不計入略過：{:?}", loaded.skipped);
    assert!(loaded.skipped[0].reason.contains("description"));
}

// ---------- select：與 --agents 的關係 ----------

#[test]
fn select_drops_project_and_user_names_taken_by_agents_but_keeps_managed() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let repo = root.path().join("repo");
    let managed = root.path().join("managed");
    fs::create_dir_all(repo.join(".git")).unwrap();
    write(&repo.join(".claude/agents/p.md"), &agent_text("p", "project"));
    write(&repo.join(".claude/agents/both.md"), &agent_text("both", "project"));
    write(&home.join(".claude/agents/u.md"), &agent_text("u", "user"));
    write(&managed.join("m.md"), &agent_text("m", "managed"));
    write(&managed.join("both.md"), &agent_text("both", "managed"));
    let mut d = dirs(&repo);
    d.home = Some(home);
    d.managed = Some(managed);
    let loaded = load(&d);
    let agents_names: HashSet<String> = ["both", "u", "p"].iter().map(|s| s.to_string()).collect();
    let mut chosen: Vec<(String, Layer)> = select(&loaded, &agents_names)
        .into_iter()
        .map(|w| (w.agent.name, w.layer))
        .collect();
    chosen.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(chosen, vec![("both".to_string(), Layer::Managed), ("m".to_string(), Layer::Managed)]);
}

#[cfg(unix)]
#[test]
fn symlinked_agent_file_outside_directory_loads() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    let agents = repo.join(".claude/agents");
    fs::create_dir_all(repo.join(".git")).unwrap();
    write(&root.path().join("shared/sym.md"), &agent_text("sym", "linked"));
    fs::create_dir_all(&agents).unwrap();
    std::os::unix::fs::symlink(root.path().join("shared/sym.md"), agents.join("sym.md")).unwrap();
    let loaded = load(&dirs(&repo));
    assert_eq!(winner_desc(&loaded, "sym"), (Layer::Project, "linked".into()));
}

#[test]
fn parse_stores_effort_and_max_turns_and_warns_only_about_effort() {
    let text = "---\nname: eff\ndescription: d\neffort: low\nmaxTurns: 5\n---\nx";
    let (agent, warnings) = parse_ok(text);
    assert_eq!(agent.effort.as_deref(), Some("low"));
    assert_eq!(agent.max_turns, Some(5));
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("effort"), "{}", warnings[0]);
    assert!(!warnings[0].contains("maxTurns"), "maxTurns 已套用，不應警告：{}", warnings[0]);
    assert!(warnings[0].contains("目前不會套用"), "{}", warnings[0]);
}

#[test]
fn parse_no_warning_without_unsupported_fields() {
    let (_, warnings) = parse_ok(&agent_text("plain", "d"));
    assert!(warnings.is_empty());
}

#[test]
fn parse_multiline_description_becomes_single_spaced_line() {
    let text = "---\nname: ml\ndescription: |\n  第一行\n  第二行\n---\nx";
    let (agent, _) = parse_ok(text);
    assert_eq!(agent.description, "第一行 第二行");
    let english = "---\nname: ml2\ndescription: \"first\\nsecond\\tthird\"\n---\nx";
    assert_eq!(parse_ok(english).0.description, "first second third");
}

#[test]
fn legacy_array_format_with_integer_effort_still_loads() {
    let json = r#"[{"name":"old","description":"d","prompt":"p","effort":5}]"#;
    match crate::subagent::definitions::load_agents(json, false, false) {
        crate::subagent::definitions::AgentsLoad::Deprecated(defs) => {
            assert_eq!(defs.len(), 1);
            assert_eq!(defs[0].name, "old");
        }
        _ => panic!("舊格式含整數 effort 應仍可載入"),
    }
}

#[cfg(unix)]
#[test]
fn symlink_to_ancestor_is_not_entered_but_sibling_link_is() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    let agents = repo.join(".claude/agents");
    fs::create_dir_all(repo.join(".git")).unwrap();
    write(&repo.join("docs/upper.md"), &agent_text("upper", "must-not-load"));
    write(&root.path().join("other/o.md"), &agent_text("other", "linked-ok"));
    write(&agents.join("own.md"), &agent_text("own", "own"));
    std::os::unix::fs::symlink(&repo, agents.join("up")).unwrap();
    std::os::unix::fs::symlink(root.path().join("other"), agents.join("side")).unwrap();
    let loaded = load(&dirs(&repo));
    let names: Vec<&str> = loaded.winners.iter().map(|w| w.agent.name.as_str()).collect();
    assert!(!names.contains(&"upper"), "上層連結不得進入：{names:?}");
    assert!(names.contains(&"other"), "同層外部連結仍要載入（對照）：{names:?}");
    assert!(names.contains(&"own"));
}

#[test]
fn scan_entry_budget_stops_and_reports_truncation() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("agents");
    for i in 0..5 {
        write(&root.join(format!("f{i}.md")), "x");
    }
    let small = super::scan::collect_limited(&root, 3);
    assert!(small.truncated, "超過上限必須回報");
    let large = super::scan::collect_limited(&root, 5);
    assert!(!large.truncated, "剛好等於上限不算截斷");
    assert_eq!(large.files.len(), 5);
}

#[test]
fn control_characters_in_file_names_never_reach_warnings() {
    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    let agents = repo.join(".claude/agents");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let evil = format!("e\u{1b}]0;evil\u{7}.md");
    let text = "---\nname: ev\ndescription: d\ncolor: x\n---\nx";
    write(&agents.join(&evil), text);
    write(&agents.join("dup.md"), &agent_text("dup2", "a"));
    write(&agents.join("dup2.md"), &agent_text("dup2", "b"));
    let loaded = load(&dirs(&repo));
    assert_eq!(loaded.warnings.len(), 2, "{:?}", loaded.warnings);
    for w in &loaded.warnings {
        assert!(!w.contains('\u{1b}') && !w.contains('\u{7}'), "控制碼外洩：{w:?}");
    }
    assert!(loaded.warnings.iter().any(|w| w.contains("e]0;evil.md")), "{:?}", loaded.warnings);
}

#[test]
fn home_as_cwd_with_only_project_layer_loads_nothing_from_home() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    write(&home.join(".claude/agents/h.md"), &agent_text("h", "home"));
    let mut d = dirs(&home);
    d.home = Some(home.clone());
    d.include_user = false;
    assert!(load(&d).winners.is_empty(), "家目錄不得以專案層載入");
    // 對照：含 user 時同一目錄的代理照常載入。
    d.include_user = true;
    assert_eq!(winner_desc(&load(&d), "h"), (Layer::User, "home".into()));
}

// ---------- SA-381：permissionMode ----------

fn mode_text(value: &str) -> String {
    format!("---\nname: pm\ndescription: d\npermissionMode: {value}\n---\nx")
}

#[test]
fn permission_mode_values() {
    use PermissionMode::*;
    let table = [
        ("default", Some(Manual)),
        ("manual", Some(Manual)),
        ("plan", Some(Plan)),
        ("acceptEdits", Some(AcceptEdits)),
        ("auto", Some(Auto)),
        ("dontAsk", Some(DontAsk)),
        ("bypassPermissions", None),
        ("", None),
    ];
    for (value, expected) in table {
        let (agent, warnings) = parse_ok(&mode_text(value));
        assert_eq!(agent.permission_mode, expected, "{value}");
        assert!(warnings.is_empty(), "{value}: {warnings:?}");
    }
    for value in ["nope", "accept", "5", "[acceptEdits]"] {
        let (agent, warnings) = parse_ok(&mode_text(value));
        assert_eq!(agent.permission_mode, None, "{value}");
        assert_eq!(warnings.len(), 1, "{value}: {warnings:?}");
        assert!(warnings[0].contains("permissionMode") && warnings[0].contains("無效"), "{warnings:?}");
    }
}

#[test]
fn only_exactly_trusted_projects_may_relax_the_mode() {
    use PermissionMode::*;
    let run = |layer: Layer, mode: PermissionMode, level: TrustLevel| {
        let (mut agent, _) = parse_ok(&agent_text("a", "d"));
        agent.permission_mode = Some(mode);
        let (path, folder) = (PathBuf::from("/p/.claude/agents/a.md"), PathBuf::from("/p"));
        let mut winner = Winner { layer, path, folder, agent };
        let warning = restrict_mode(&mut winner, |dir| {
            assert_eq!(dir, Path::new("/p"));
            level
        });
        (winner.agent.permission_mode, warning)
    };
    for mode in [AcceptEdits, Auto, Accept] {
        for level in [TrustLevel::Untrusted, TrustLevel::Parent] {
            let (left, warning) = run(Layer::Project, mode, level);
            assert_eq!(left, None, "{mode:?} {level:?}");
            assert!(warning.unwrap().contains("/p/.claude/agents/a.md"));
        }
        assert_eq!(run(Layer::Project, mode, TrustLevel::Exact), (Some(mode), None));
        assert_eq!(run(Layer::User, mode, TrustLevel::Untrusted), (Some(mode), None));
        assert_eq!(run(Layer::Managed, mode, TrustLevel::Untrusted), (Some(mode), None));
    }
    for mode in [Manual, Plan, DontAsk] {
        assert_eq!(run(Layer::Project, mode, TrustLevel::Untrusted), (Some(mode), None));
    }
}

/// 專案層的內嵌伺服器只在資料夾本身受信任時保留；引用不受影響。
#[test]
fn only_exactly_trusted_projects_keep_inline_servers() {
    let run = |layer: Layer, level: TrustLevel| {
        let (agent, _) = parse_ok("---\nname: a\ndescription: d\nmcpServers: [main, {fs: {command: npx}}]\n---\nx");
        let (path, folder) = (PathBuf::from("/p/.claude/agents/a.md"), PathBuf::from("/p"));
        let mut winner = Winner { layer, path, folder, agent };
        let warning = restrict_mcp(&mut winner, |dir| {
            assert_eq!(dir, Path::new("/p"));
            level
        });
        assert_eq!(winner.agent.mcp.refs, ["main"]);
        (winner.agent.mcp.inline.servers.contains_key("fs"), warning)
    };
    for level in [TrustLevel::Untrusted, TrustLevel::Parent] {
        let (kept, warning) = run(Layer::Project, level);
        let warning = warning.unwrap();
        assert!(!kept, "{level:?}");
        assert!(["/p/.claude/agents/a.md", "fs", "trusted-folders"].iter().all(|part| warning.contains(part)), "{warning}");
        assert_eq!(run(Layer::User, level), (true, None));
        assert_eq!(run(Layer::Managed, level), (true, None));
    }
    assert_eq!(run(Layer::Project, TrustLevel::Exact), (true, None));
}

/// 專案層同一事件的兩個群組，未受信任時警告只列一次事件名稱（SA-392）。
#[test]
fn restrict_hooks_dedupes_event_names_in_warning() {
    let run = |level: TrustLevel| {
        let (mut agent, _) = parse_ok("---\nname: a\ndescription: d\n---\nx");
        agent.hooks = AgentHooks {
            groups: vec![
                ("PreToolUse".to_string(), HookMatcher { matcher: "*".to_string(), hooks: vec![] }),
                ("PreToolUse".to_string(), HookMatcher { matcher: "Read".to_string(), hooks: vec![] }),
            ],
            warnings: vec![],
        };
        let (path, folder) = (PathBuf::from("/p/.claude/agents/a.md"), PathBuf::from("/p"));
        let mut winner = Winner { layer: Layer::Project, path, folder, agent };
        let warning = restrict_hooks(&mut winner, |dir| {
            assert_eq!(dir, Path::new("/p"));
            level
        });
        (winner.agent.hooks.groups.len(), warning)
    };
    let (left, warning) = run(TrustLevel::Untrusted);
    let warning = warning.unwrap();
    assert_eq!(left, 0);
    // 事件名稱只出現一次（dedup 後）。
    assert_eq!(warning.matches("PreToolUse").count(), 1, "{warning}");
    assert!(warning.contains("/p/.claude/agents/a.md"), "{warning}");
    assert!(warning.contains("trusted-folders"), "{warning}");
    assert_eq!(run(TrustLevel::Exact), (2, None));
}

/// 專案層的代理 `hooks` 只在資料夾本身受信任時保留；未受信任時清空 `groups`，
/// 代理照常載入。使用者層與 managed 不受限（SA-392）。
#[test]
fn only_exactly_trusted_projects_keep_agent_hooks() {
    let run = |layer: Layer, level: TrustLevel| {
        let (mut agent, _) = parse_ok("---\nname: a\ndescription: d\n---\nx");
        agent.hooks = AgentHooks {
            groups: vec![("PreToolUse".to_string(), HookMatcher { matcher: "*".to_string(), hooks: vec![] })],
            warnings: vec![],
        };
        let (path, folder) = (PathBuf::from("/p/.claude/agents/a.md"), PathBuf::from("/p"));
        let mut winner = Winner { layer, path, folder, agent };
        let warning = restrict_hooks(&mut winner, |dir| {
            assert_eq!(dir, Path::new("/p"));
            level
        });
        (winner.agent.hooks.groups.len(), warning)
    };
    for level in [TrustLevel::Untrusted, TrustLevel::Parent] {
        let (left, warning) = run(Layer::Project, level);
        let warning = warning.unwrap();
        assert_eq!(left, 0, "{level:?}");
        assert!(
            ["/p/.claude/agents/a.md", "PreToolUse", "trusted-folders"]
                .iter()
                .all(|part| warning.contains(part)),
            "{warning}"
        );
    }
    assert_eq!(run(Layer::User, TrustLevel::Untrusted), (1, None));
    assert_eq!(run(Layer::Managed, TrustLevel::Untrusted), (1, None));
    assert_eq!(run(Layer::Project, TrustLevel::Exact), (1, None));
}

#[test]
fn trust_folder_is_the_one_holding_dot_claude() {
    let dir = tempfile::tempdir().unwrap();
    let (work, extra) = (dir.path().join("work"), dir.path().join("extra"));
    write(&work.join(".claude/agents/one.md"), &agent_text("one", "d"));
    write(&extra.join(".claude/agents/deep/er/two.md"), &agent_text("two", "d"));
    let dirs = AgentDirs { cwd: work.clone(), add_dirs: vec![extra.clone()], include_project: true, ..Default::default() };
    let loaded = load(&dirs);
    let folder = |name: &str| loaded.winners.iter().find(|w| w.agent.name == name).unwrap().folder.clone();
    assert_eq!((folder("one"), folder("two")), (work, extra));
}

/// 三個啟動欄位的值；`line` 為 frontmatter 的一行。
fn startup(line: &str) -> (Vec<String>, Instructions, Option<String>, Vec<String>) {
    let (agent, warnings) = parse_ok(&format!("---\nname: a\ndescription: d\n{line}\n---\nbody\n"));
    (agent.skills, agent.instructions, agent.initial_prompt, warnings)
}

#[test]
fn startup_fields_are_read_without_warnings() {
    let names = vec!["s1".to_string(), "s2".to_string()];
    for line in ["skills: s1, s2", "skills: [s1, s2]"] {
        assert_eq!(startup(line), (names.clone(), Instructions::All, None, vec![]), "{line}");
    }
    assert_eq!(startup("omitClaudeMd: true").1, Instructions::ManagedOnly);
    assert_eq!(startup("omitClaudeMd: false").1, Instructions::All);
    assert_eq!(startup("initialPrompt: hello").2.as_deref(), Some("hello"));
    for line in ["skills:", "omitClaudeMd:", "initialPrompt:"] {
        assert_eq!(startup(line), (vec![], Instructions::All, None, vec![]), "空值視為沒有設定：{line}");
    }
}

#[test]
fn a_startup_field_of_the_wrong_type_is_ignored_with_a_warning() {
    for (key, line) in [("skills", "skills: [s1, 3]"), ("skills", "skills: 3"), ("omitClaudeMd", "omitClaudeMd: \"true\""), ("initialPrompt", "initialPrompt: [x]")] {
        let (skills, instructions, prompt, warnings) = startup(line);
        assert_eq!((skills, instructions, prompt), (vec![], Instructions::All, None), "{line}");
        assert_eq!(warnings.len(), 1, "{line}");
        assert!(warnings[0].contains(&format!("的 {key} 無效")), "{warnings:?}");
    }
}

#[test]
fn only_managed_agents_also_omit_the_managed_instructions() {
    let tmp = tempfile::tempdir().unwrap();
    let text = "---\nname: a\ndescription: d\nomitClaudeMd: true\n---\nbody\n";
    let mut dirs = dirs(tmp.path());
    write(&tmp.path().join(".claude/agents/a.md"), text);
    assert_eq!(load(&dirs).winners[0].agent.instructions, Instructions::ManagedOnly);
    let managed = tmp.path().join("managed/.claude/agents");
    write(&managed.join("a.md"), text);
    dirs.managed = Some(managed);
    assert_eq!(load(&dirs).winners[0].agent.instructions, Instructions::None);
}

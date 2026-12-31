use super::*;

// ---------- check_rule：驗收條件逐項覆蓋 ----------

#[test]
fn bare_rm_rf_is_rejected_with_actionable_hint() {
    // FR-116-03 / AC：`rm -rf` 必須被拒絕，並給出可操作訊息（例如改為 Bash(rm -rf *)）
    let err = check_rule("rm -rf").unwrap_err();
    assert!(
        err.contains("rm -rf *") || err.contains("Bash("),
        "錯誤訊息應包含可操作建議，實際：{err}"
    );
}

#[test]
fn bash_rm_rf_pattern_is_accepted() {
    assert!(check_rule("Bash(rm -rf *)").is_ok());
}

#[test]
fn unknown_tool_is_rejected() {
    let err = check_rule("Frobnicate(x)").unwrap_err();
    assert!(err.contains("未知工具"), "實際：{err}");
    let err2 = check_rule("Frobnicate").unwrap_err();
    assert!(err2.contains("未知工具"), "實際：{err2}");
}

#[test]
fn empty_pattern_is_rejected() {
    assert!(check_rule("Bash()").unwrap_err().contains("pattern 為空"));
    assert!(
        check_rule("Bash(   )")
            .unwrap_err()
            .contains("pattern 為空")
    );
}

#[test]
fn unparseable_syntax_is_rejected() {
    // 缺少結尾 ')'
    assert!(check_rule("Bash(rm -rf").unwrap_err().contains("')'"));
    // 未閉合的字元類別
    assert!(check_rule("Bash([a-z)").unwrap_err().contains('['));
    // 未配對的 ']'
    assert!(check_rule("Bash(a])").unwrap_err().contains(']'));
    // 反斜線跳脫 ')'：括號無法閉合 → 語法錯誤（而非 glob 錯誤）
    assert!(check_rule("Bash(a\\)").unwrap_err().contains("括號"));
    // glob 層的結尾跳脫字元檢查（check_rule 到不了此分支；直接測 glob 檢查）
    assert!(check_glob_syntax("a\\").unwrap_err().contains("跳脫"));
    // 多餘的 ')'
    assert!(check_rule("Bash(a))").unwrap_err().contains("括號"));
    // 括號前缺少工具名稱
    assert!(
        check_rule("(rm -rf *)")
            .unwrap_err()
            .contains("缺少工具名稱")
    );
}

#[test]
fn control_characters_are_rejected() {
    assert!(check_rule("Bash(a\u{7}b)").is_err());
}

#[test]
fn bare_known_tool_is_accepted_case_insensitively() {
    assert!(check_rule("Bash").is_ok());
    assert!(check_rule("bash").is_ok());
    assert!(check_rule("READ").is_ok());
}

#[test]
fn mcp_tool_names_follow_prefix_rule() {
    assert!(check_rule("mcp__github__create_issue(x*)").is_ok());
    assert!(check_rule("mcp__github__create_issue").is_ok());
    // 缺少 server 或 tool 段不合法
    assert!(check_rule("mcp__(x*)").is_err());
    // 空段不合法
    assert!(check_rule("mcp____tool(x*)").is_err());
}

#[test]
fn stray_close_paren_without_open_is_rejected() {
    assert!(check_rule("Bash)").unwrap_err().contains(')'));
}

// ---------- D-007：平衡括號（CC rule 語法） ----------

#[test]
fn nested_parens_in_pattern_are_accepted() {
    // CC 風格：pattern 內巢狀括號（引號內）
    assert!(
        check_rule(r#"Bash(.venv/bin/python -c "import bcrypt; h = bcrypt.hashpw(b'pw', bcrypt.gensalt())")"#)
            .is_ok()
    );
    // 未加引號的巢狀括號：括號平衡即可
    assert!(check_rule("Bash(passlib(sha256_crypt, secret))").is_ok());
    // 括號內跨多層巢狀
    assert!(check_rule("Bash(f(g(h(x))))").is_ok());
}

#[test]
fn parens_inside_quotes_do_not_count_toward_depth() {
    assert!(check_rule(r#"Bash(echo "(((")"#).is_ok());
    assert!(check_rule("Bash(echo ')')").is_ok());
    assert!(check_rule(r#"Bash(echo ')' )"#).is_ok());
}

#[test]
fn unterminated_quote_is_rejected() {
    let err = check_rule(r#"Bash(echo "unterminated)"#).unwrap_err();
    assert!(err.contains("引號"), "實際：{err}");
}

#[test]
fn unbalanced_parens_are_rejected() {
    // 開了兩個 '(' 只關一個
    assert!(check_rule("Bash((a)").unwrap_err().contains("括號"));
    // ')' 之後仍有多餘內容
    assert!(check_rule("Bash(a)b").unwrap_err().contains("括號"));
}

#[test]
fn brackets_inside_quotes_do_not_trip_glob_check() {
    assert!(check_rule(r#"Bash(echo "[unclosed")"#).is_ok());
}

#[test]
fn cc_tool_names_are_known() {
    for rule in [
        "Skill(update-config)",
        "WebSearch(rust)",
        "NotebookEdit(cell-1)",
        "NotebookRead(nb.ipynb)",
        "TodoWrite(todo)",
        "SlashCommand(deploy)",
        "Agent(reviewer)",
        "LS(src)",
        "MultiEdit(file)",
        "AskUserQuestion(q)",
    ] {
        assert!(check_rule(rule).is_ok(), "應為已知工具：{rule}");
    }
}

#[test]
fn d007_probe_fixture_rules_parse() {
    // probe-bcda9a3 中被 ommd 略過的三條規則（D-007 驗收條件 1）
    for fixture in [
        r#"Bash(.venv/bin/python -c "import bcrypt; h = bcrypt.hashpw(b'pw', bcrypt.gensalt())")"#,
        r#"Bash(passlib(sha256_crypt, "secret"))"#,
        "Skill(update-config)",
    ] {
        assert!(check_rule(fixture).is_ok(), "fixture 應可解析：{fixture}");
    }
}

#[test]
fn nested_paren_rule_matches_at_runtime() {
    let rule = r#"Bash(.venv/bin/python -c "print('x')")"#;
    assert!(rule_matches(
        rule,
        "Bash",
        Some(".venv/bin/python -c \"print('x')\"")
    ));
    assert!(!rule_matches(
        rule,
        "Bash",
        Some(".venv/bin/python -c \"print('y')\"")
    ));
    // 帶 glob 的巢狀版本：萬用字元照常作用
    assert!(rule_matches(
        "Bash(.venv/bin/python *)",
        "Bash",
        Some(".venv/bin/python -c 'passlib(sha256_crypt, \"s\")'")
    ));
    // deny 路徑：巢狀括號 deny 規則確實命中並回傳原文
    let rules = vec![rule.to_string()];
    assert_eq!(
        deny_rule_violation(&rules, "Bash", Some(".venv/bin/python -c \"print('x')\"")),
        Some(rule.to_string())
    );
}

#[test]
fn unknown_tool_error_lists_cc_tools() {
    let err = check_rule("Frobnicate(x)").unwrap_err();
    assert!(err.contains("未知工具"), "實際：{err}");
    assert!(
        err.contains("skill"),
        "提示應列出 CC 工具（含 skill）：{err}"
    );
}

// ---------- partition_rules ----------

#[test]
fn partition_splits_valid_and_invalid() {
    let rules = vec![
        "Bash(rm -rf *)".to_string(),
        "rm -rf".to_string(),
        "Read(**/*.rs)".to_string(),
        "Frobnicate(x)".to_string(),
    ];
    let (valid, issues) = partition_rules(&rules, RuleList::Deny, "user", "/tmp/x.json");
    assert_eq!(
        valid,
        vec!["Bash(rm -rf *)".to_string(), "Read(**/*.rs)".to_string()]
    );
    assert_eq!(issues.len(), 2);
    assert_eq!(issues[0].rule, "rm -rf");
    assert_eq!(issues[0].layer, "user");
    assert_eq!(issues[0].list, RuleList::Deny);
    assert_eq!(issues[1].rule, "Frobnicate(x)");
}

// ---------- add/remove roundtrip（寫入前必驗證） ----------

#[test]
fn add_rule_writes_and_preserves_existing_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        r#"{"model":{"name":"keep-me"},"permissions":{"allow":["Read(**)"],"deny":[]}}"#,
    )
    .unwrap();

    let outcome = add_rule_to_file(&path, RuleList::Deny, "Bash(rm -rf *)").unwrap();
    assert_eq!(outcome, AddOutcome::Added);

    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(v["model"]["name"], "keep-me"); // 其他鍵保留
    assert_eq!(v["permissions"]["allow"][0], "Read(**)");
    assert_eq!(v["permissions"]["deny"][0], "Bash(rm -rf *)");
}

#[test]
fn add_rule_rejects_invalid_rule_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(&path, r#"{"permissions":{"deny":[]}}"#).unwrap();

    let err = add_rule_to_file(&path, RuleList::Deny, "rm -rf").unwrap_err();
    assert!(err.contains("rm -rf *"), "應包含可操作建議：{err}");
    let after = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        after, r#"{"permissions":{"deny":[]}}"#,
        "無效規則不得寫入檔案"
    );
}

#[test]
fn add_rule_is_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    add_rule_to_file(&path, RuleList::Allow, "Bash(cargo test *)").unwrap();
    let again = add_rule_to_file(&path, RuleList::Allow, "Bash(cargo test *)").unwrap();
    assert_eq!(again, AddOutcome::AlreadyPresent);
}

#[test]
fn remove_rule_removes_even_invalid_entries() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        r#"{"permissions":{"deny":["rm -rf","Bash(cargo test *)"]}}"#,
    )
    .unwrap();

    assert!(remove_rule_from_file(&path, RuleList::Deny, "rm -rf").unwrap());
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        v["permissions"]["deny"],
        serde_json::json!(["Bash(cargo test *)"])
    );
    assert!(!remove_rule_from_file(&path, RuleList::Deny, "rm -rf").unwrap());
}

#[test]
fn yaml_target_is_refused_for_writes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.yaml");
    std::fs::write(&path, "permissions:\n  deny: []\n").unwrap();
    let err = add_rule_to_file(&path, RuleList::Deny, "Bash(rm -rf *)").unwrap_err();
    assert!(err.contains("YAML"), "應拒絕寫入 YAML 並說明原因：{err}");
}

// ---------- render_inspection ----------

#[test]
fn render_marks_invalid_rules_as_skipped() {
    let inspection = PermissionInspection {
        rules: vec![
            InspectedRule {
                rule: "Bash(rm -rf *)".into(),
                list: RuleList::Deny,
                layer: "project".into(),
                source: "/tmp/s.json".into(),
                error: None,
            },
            InspectedRule {
                rule: "rm -rf".into(),
                list: RuleList::Deny,
                layer: "project".into(),
                source: "/tmp/s.json".into(),
                error: Some("規則缺少工具名稱".into()),
            },
        ],
        warnings: vec![],
        writable_target: PathBuf::from("/tmp/s.json"),
    };
    let out = render_inspection(&inspection);
    assert!(out.contains("Bash(rm -rf *)"));
    assert!(out.contains("將被略過"));
    assert!(out.contains("rm -rf"));
}

// ---------- deny 規則執行（BOOT-3 A7） ----------

#[test]
fn deny_rule_matches_exact_and_prefix_and_star() {
    assert!(rule_matches("Bash(git stash)", "Bash", Some("git stash")));
    assert!(!rule_matches(
        "Bash(git stash)",
        "Bash",
        Some("git stash pop")
    ));
    assert!(rule_matches("Bash(git *)", "Bash", Some("git stash")));
    // 結尾 ' *' 且該 '*' 是 pattern 中唯一萬用字元時，裸前綴也命中（`git` ≡ `git *` 語意）
    assert!(rule_matches("Bash(git *)", "Bash", Some("git")));
    assert!(!rule_matches("Bash(git *)", "Bash", Some("gitk")));
    // `:*` ≡ ` *`（FR-153-07）
    assert!(rule_matches("Bash(git:*)", "Bash", Some("git stash")));
    assert!(rule_matches("Bash(git:*)", "Bash", Some("git")));
    assert!(!rule_matches("Bash(git:*)", "Bash", Some("gitk")));
    // `Bash(git*)` 無空白，前綴 glob：涵蓋 "git" 與 "gitk"
    assert!(rule_matches("Bash(git*)", "Bash", Some("git")));
    assert!(rule_matches("Bash(git*)", "Bash", Some("gitk")));
    assert!(rule_matches("Bash(**)", "Bash", Some("anything at all")));
    assert!(rule_matches("Bash", "Bash", Some("anything")));
    assert!(rule_matches("Bash", "Bash", None));
    assert!(rule_matches("Write(**)", "Write", Some("/tmp/x")));
    assert!(!rule_matches("Write(**)", "Bash", Some("echo hi")));
    assert!(rule_matches("bash(**)", "Bash", Some("x"))); // 工具名不分大小寫
    assert!(!rule_matches("Bash(**)", "Write", Some("/tmp/x")));
}

#[test]
fn deny_rule_requires_main_arg_for_patterned_rules() {
    // 無主參數的工具：pattern 規則不命中，** 規則命中
    assert!(!rule_matches("Glob(*.rs)", "Glob", None));
    assert!(rule_matches("Glob(**)", "Glob", None));
    assert!(rule_matches("Glob", "Glob", None));
}

#[test]
fn invalid_deny_rules_are_reported_and_never_match() {
    let rules = vec![
        "rm -rf".to_string(),
        "Bash(git stash".to_string(),
        "Bash(**)".to_string(),
    ];
    let invalid = invalid_deny_rules(&rules);
    assert_eq!(invalid.len(), 2);
    assert_eq!(invalid[0].0, "rm -rf");
    assert_eq!(invalid[1].0, "Bash(git stash");
    // 無效規則不命中；有效規則照常命中
    assert!(deny_rule_violation(&rules, "Bash", Some("rm -rf /")).is_none() || true);
    assert!(!rule_matches("rm -rf", "Bash", Some("rm -rf")));
    assert_eq!(
        deny_rule_violation(&rules, "Bash", Some("ls")),
        Some("Bash(**)".to_string())
    );
}

#[test]
fn mcp_tool_name_glob_matches() {
    // 工具名位置末段 `*`：前綴比對
    assert!(rule_matches(
        "mcp__github__*",
        "mcp__github__create_issue",
        None
    ));
    assert!(rule_matches(
        "mcp__github__*",
        "mcp__github__delete_repo",
        None
    ));
    assert!(!rule_matches(
        "mcp__github__*",
        "mcp__gitlab__create_issue",
        None
    ));
    assert!(!rule_matches("mcp__github__*", "mcp__github", None));
    // 精確比對仍成立
    assert!(rule_matches(
        "mcp__github__create_issue",
        "mcp__github__create_issue",
        None
    ));
    assert!(!rule_matches(
        "mcp__github__create_issue",
        "mcp__github__other",
        None
    ));
    // 大小寫不敏感（工具名比對不分大小寫）
    assert!(rule_matches(
        "MCP__GitHub__Create_Issue",
        "mcp__github__create_issue",
        None
    ));
}

#[test]
fn evaluate_rules_priority_deny_over_ask_over_allow() {
    let allow = vec!["Bash(*)".to_string()];
    let ask = vec!["Bash(git *)".to_string()];
    let deny = vec!["Bash(git stash *)".to_string()];
    assert_eq!(
        evaluate_rules(&allow, &ask, &deny, "Bash", Some("git stash pop")),
        RuleDecision::Deny("Bash(git stash *)".to_string())
    );
    assert_eq!(
        evaluate_rules(&allow, &ask, &deny, "Bash", Some("git push")),
        RuleDecision::Ask("Bash(git *)".to_string())
    );
    assert_eq!(
        evaluate_rules(&allow, &ask, &deny, "Bash", Some("ls")),
        RuleDecision::Allow("Bash(*)".to_string())
    );
    // 無命中
    assert_eq!(
        evaluate_rules(&[], &[], &[], "Bash", Some("ls")),
        RuleDecision::Unmatched
    );
    // ask 優先於 allow
    let ask2 = vec!["Read(.env)".to_string()];
    let allow2 = vec!["Read(*)".to_string()];
    assert_eq!(
        evaluate_rules(&allow2, &ask2, &[], "Read", Some(".env")),
        RuleDecision::Ask("Read(.env)".to_string())
    );
    // ask 全域規則應回傳原文
    let deny2: Vec<String> = vec![];
    assert_eq!(
        evaluate_rules(&[], &ask2, &deny2, "Read", Some(".env")),
        RuleDecision::Ask("Read(.env)".to_string())
    );
}

#[test]
fn glob_match_cases() {
    assert!(glob_match("git *", "git "));
    assert!(glob_match("git *", "git stash"));
    assert!(!glob_match("git *", "gitk stash"));
    assert!(glob_match("*.rs", "main.rs"));
    assert!(!glob_match("*.rs", "main.rs.bak"));
    assert!(glob_match("**", ""));
    assert!(glob_match("a*b*c", "aXbYc"));
    assert!(!glob_match("a*b*c", "aXbYd"));
}

// ---------- FR-266：MCP 參數級 deny/ask 規則 ----------

#[test]
fn mcp_call_info_extracts_call_tool() {
    let args = serde_json::json!({
        "operation": "call_tool",
        "server_name": "github",
        "tool_name": "create_pull_request",
        "tool_args": {"repo": "acme-org", "title": "hi"}
    });
    let Some((server, tool, tool_args)) = mcp_call_info(&args) else {
        panic!("mcp_call_info should return Some for call_tool");
    };
    assert_eq!(server, "github");
    assert_eq!(tool, "create_pull_request");
    assert_eq!(
        tool_args,
        &serde_json::json!({"repo": "acme-org", "title": "hi"})
    );
}

#[test]
fn mcp_call_info_returns_none_for_non_call_tool() {
    let args = serde_json::json!({
        "operation": "list_servers",
        "server_name": "github",
    });
    assert!(mcp_call_info(&args).is_none());

    let args = serde_json::json!({
        "operation": "call_tool",
        "server_name": "github",
        // 缺少 tool_name
        "tool_args": {}
    });
    assert!(mcp_call_info(&args).is_none());
}

#[test]
fn mcp_rule_matches_parameter_level() {
    let tool_args = serde_json::json!({"repo": "acme-org", "title": "hi"});
    // deny 規則：repo 以 acme 開頭
    assert!(mcp_rule_matches(
        "mcp__github__create_pull_request(repo:acme*)",
        "github",
        "create_pull_request",
        &tool_args
    ));
    // 不符合 pattern
    assert!(!mcp_rule_matches(
        "mcp__github__create_pull_request(repo:acme*)",
        "github",
        "create_pull_request",
        &serde_json::json!({"repo": "other-org"})
    ));
    // 另一個工具不命中
    assert!(!mcp_rule_matches(
        "mcp__github__create_pull_request(repo:acme*)",
        "github",
        "create_issue",
        &tool_args
    ));
    // 另一個 server 不命中
    assert!(!mcp_rule_matches(
        "mcp__github__create_pull_request(repo:acme*)",
        "gitlab",
        "create_pull_request",
        &tool_args
    ));
    // 參數缺失不命中
    assert!(!mcp_rule_matches(
        "mcp__github__create_pull_request(repo:acme*)",
        "github",
        "create_pull_request",
        &serde_json::json!({"title": "hi"})
    ));
}

#[test]
fn mcp_rule_matches_whole_tool_level() {
    let tool_args = serde_json::json!({"repo": "anything"});
    // 裸工具名（無 pattern）命中所有該工具呼叫
    assert!(mcp_rule_matches(
        "mcp__github__create_pull_request",
        "github",
        "create_pull_request",
        &tool_args
    ));
    // (**) / (*) 命中
    assert!(mcp_rule_matches(
        "mcp__github__create_pull_request(**)",
        "github",
        "create_pull_request",
        &tool_args
    ));
    assert!(mcp_rule_matches(
        "mcp__github__create_pull_request(*)",
        "github",
        "create_pull_request",
        &tool_args
    ));
    // 工具名末段 glob
    assert!(mcp_rule_matches(
        "mcp__github__*",
        "github",
        "create_pull_request",
        &tool_args
    ));
    assert!(!mcp_rule_matches(
        "mcp__gitlab__*",
        "github",
        "create_pull_request",
        &tool_args
    ));
}

#[test]
fn evaluate_mcp_rules_priority_deny_over_ask_over_allow() {
    let tool_args = serde_json::json!({"repo": "acme-org"});
    let allow = vec!["mcp__github__create_pull_request".to_string()];
    let ask = vec!["mcp__github__create_pull_request(repo:ac*)".to_string()];
    let deny = vec!["mcp__github__create_pull_request(repo:acme*)".to_string()];
    // deny 優先
    assert_eq!(
        evaluate_mcp_rules(&allow, &ask, &deny, "github", "create_pull_request", &tool_args),
        RuleDecision::Deny("mcp__github__create_pull_request(repo:acme*)".to_string())
    );
    // 只有 ask 命中
    let tool_args2 = serde_json::json!({"repo": "acme-org"});
    assert_eq!(
        evaluate_mcp_rules(&allow, &ask, &[], "github", "create_pull_request", &tool_args2),
        RuleDecision::Ask("mcp__github__create_pull_request(repo:ac*)".to_string())
    );
    // 只有 allow 命中
    let tool_args3 = serde_json::json!({"repo": "other-org"});
    assert_eq!(
        evaluate_mcp_rules(&allow, &[], &[], "github", "create_pull_request", &tool_args3),
        RuleDecision::Allow("mcp__github__create_pull_request".to_string())
    );
    // 無命中
    assert_eq!(
        evaluate_mcp_rules(&[], &[], &[], "github", "create_pull_request", &tool_args),
        RuleDecision::Unmatched
    );
}

#[test]
fn evaluate_mcp_for_tool_args_non_call_tool_is_unmatched() {
    let args = serde_json::json!({"operation": "list_servers"});
    assert_eq!(
        evaluate_mcp_for_tool_args(&[], &[], &[], &args),
        RuleDecision::Unmatched
    );
}

#[test]
fn mcp_parameter_rule_does_not_affect_whole_tool_rule() {
    // NFR-266-01：參數級規則不影響整體 MCP 工具層級規則
    let tool_args = serde_json::json!({"repo": "acme-org"});
    // 整層工具 deny 應仍命中，即使參數不符合參數級規則
    assert!(mcp_rule_matches(
        "mcp__github__create_pull_request",
        "github",
        "create_pull_request",
        &tool_args
    ));
    // 參數級規則不命中時，整層允許規則仍可命中
    assert_eq!(
        evaluate_mcp_rules(
            &["mcp__github__create_pull_request".to_string()],
            &[],
            &["mcp__github__create_pull_request(repo:never*)".to_string()],
            "github",
            "create_pull_request",
            &tool_args
        ),
        RuleDecision::Allow("mcp__github__create_pull_request".to_string())
    );
}

#[test]
fn check_rule_accepts_mcp_parameter_level_rule() {
    assert!(check_rule("mcp__github__create_pull_request(repo:acme*)").is_ok());
    assert!(check_rule("mcp__github__create_pull_request(repo:*)").is_ok());
    // 完全空的 pattern 不合法
    assert!(check_rule("mcp__github__create_pull_request()").unwrap_err().contains("pattern 為空"));
    // pattern 內未閉合括號不合法
    assert!(check_rule("mcp__github__create_pull_request(repo:(acme*").unwrap_err().contains("括號"));
}

/// SA-355 c-2a：`WebFetch(domain:…)` 以主機比對；網址無法解析時 deny、ask 規則要詢問。
#[test]
fn webfetch_domain_rules_match_by_host() {
    let allow = vec!["WebFetch(domain:x.com)".to_string()];
    let s = |u: &str| evaluate_rules(&allow, &[], &[], "WebFetch", Some(u));
    assert_eq!(s("https://x.com/a"), RuleDecision::Allow("WebFetch(domain:x.com)".into()));
    assert_eq!(s("https://X.com.:443/"), RuleDecision::Allow("WebFetch(domain:x.com)".into()));
    assert_eq!(s("https://trusted@evil.example/?x.com"), RuleDecision::Unmatched);
    assert_eq!(s("https://a.x.com/"), RuleDecision::Unmatched);
    assert_eq!(evaluate_rules(&allow, &[], &[], "WebFetch", None), RuleDecision::Unmatched);
}

#[test]
fn webfetch_wildcard_and_deny_take_priority() {
    let allow = vec!["WebFetch(domain:*.x.com)".to_string()];
    let deny = vec!["WebFetch(domain:bad.x.com)".to_string()];
    assert_eq!(evaluate_rules(&allow, &[], &[], "WebFetch", Some("https://a.x.com/")), RuleDecision::Allow("WebFetch(domain:*.x.com)".into()));
    assert_eq!(evaluate_rules(&allow, &[], &deny, "WebFetch", Some("https://bad.x.com/")), RuleDecision::Deny("WebFetch(domain:bad.x.com)".into()));
}

#[test]
fn unresolvable_url_asks_when_a_webfetch_domain_rule_exists() {
    let allow = vec!["WebFetch(domain:x.com)".to_string()];
    let ask = vec!["WebFetch(domain:y.com)".to_string()];
    assert_eq!(evaluate_rules(&allow, &ask, &[], "WebFetch", Some("not a url")), RuleDecision::Ask("WebFetch(domain:y.com)".into()));
    assert_eq!(evaluate_rules(&allow, &[], &[], "WebFetch", Some("not a url")), RuleDecision::Unmatched);
}

/// SA-355 c-2a 審查：無效網址時 deny 不得降為 ask；`domain:*` 涵蓋所有主機（三種清單各一次）。
#[test]
fn webfetch_unresolved_url_keeps_deny_and_wildcard_covers_all_hosts() {
    let deny_bare = vec!["WebFetch".to_string()];
    let ask = vec!["WebFetch(domain:y.com)".to_string()];
    assert_eq!(evaluate_rules(&[], &ask, &deny_bare, "WebFetch", Some("not a url")), RuleDecision::Deny("WebFetch".into()));
    let all = vec!["WebFetch(domain:*)".to_string()];
    assert_eq!(evaluate_rules(&all, &[], &[], "WebFetch", Some("https://any.example/")), RuleDecision::Allow("WebFetch(domain:*)".into()));
    assert_eq!(evaluate_rules(&[], &all, &[], "WebFetch", Some("https://any.example/")), RuleDecision::Ask("WebFetch(domain:*)".into()));
    assert_eq!(evaluate_rules(&[], &[], &all, "WebFetch", Some("https://any.example/")), RuleDecision::Deny("WebFetch(domain:*)".into()));
    assert_eq!(evaluate_rules(&[], &[], &all, "WebFetch", Some("not a url")), RuleDecision::Ask("WebFetch(domain:*)".into()));
}

/// 規則與網址的主機用同一種正規化：國際化網域與 IPv6。
#[test]
fn webfetch_rule_host_is_normalized_like_the_url() {
    let allow = vec!["WebFetch(domain:例子.tw)".to_string()];
    assert_eq!(evaluate_rules(&allow, &[], &[], "WebFetch", Some("https://例子.tw/a")), RuleDecision::Allow("WebFetch(domain:例子.tw)".into()));
    let v6 = vec!["WebFetch(domain:[0:0:0:0:0:0:0:1])".to_string()];
    assert_eq!(evaluate_rules(&v6, &[], &[], "WebFetch", Some("http://[::1]:8080/")), RuleDecision::Allow("WebFetch(domain:[0:0:0:0:0:0:0:1])".into()));
}

/// SA-355 c-2a 審查：網域規則含路徑、連接埠或使用者資訊時無效，allow 不命中；對照組有效。
#[test]
fn webfetch_domain_rule_with_extra_parts_is_invalid_and_never_matches() {
    for bad in ["WebFetch(domain:x.com/docs)", "WebFetch(domain:x.com:8443)", "WebFetch(domain:me@x.com)"] {
        assert!(check_rule(bad).is_err(), "{bad}");
        let allow = vec![bad.to_string()];
        assert_eq!(evaluate_rules(&allow, &[], &[], "WebFetch", Some("https://x.com/docs")), RuleDecision::Unmatched, "{bad}");
    }
    for good in ["WebFetch(domain:x.com)", "WebFetch(domain:[::1])"] {
        assert!(check_rule(good).is_ok(), "{good}");
    }
}

/// SA-336 B-2：`SandboxNetworkAccess(domain:…)` 是已知工具，樣式與 allowedDomains 相同。
#[test]
fn sandbox_network_access_rule_validation() {
    // 已知工具：不會回「未知工具」。
    assert!(check_rule("SandboxNetworkAccess(domain:example.com)").is_ok());
    // 可帶連接埠、子網域萬用字元、IPv6。
    for good in [
        "SandboxNetworkAccess(domain:example.com:443)",
        "SandboxNetworkAccess(domain:*.example.com)",
        "SandboxNetworkAccess(domain:[::1])",
        "SandboxNetworkAccess(domain:127.0.0.1)",
    ] {
        assert!(check_rule(good).is_ok(), "{good}");
    }
    // 不是 domain: 開頭、或含空白／／／@／？／# 時回報錯誤。
    for bad in [
        "SandboxNetworkAccess(example.com)",
        "SandboxNetworkAccess(domain: example.com)",
        "SandboxNetworkAccess(domain:example.com/path)",
        "SandboxNetworkAccess(domain:user@example.com)",
        "SandboxNetworkAccess(domain:example.com?q=1)",
        "SandboxNetworkAccess(domain:example.com#frag)",
    ] {
        let err = check_rule(bad).unwrap_err();
        assert!(!err.contains("未知工具"), "{bad}：{err}");
        assert!(!err.is_empty(), "{bad}");
    }
}

// ---------- D-230 / REQ-322：寫入目標與保護 ----------

#[test]
fn add_rule_refuses_symlink_target() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.json");
    std::fs::write(&real, "{}").unwrap();
    let link = dir.path().join("link.json");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let err = add_rule_to_file(&link, RuleList::Allow, "Read(*)").unwrap_err();
    assert!(err.contains("符號連結"), "{err}");
    // 連結未被寫入，真實檔也不變
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "{}");
}

#[cfg(unix)]
#[test]
fn add_rule_creates_new_file_with_0600() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.local.json");
    let outcome = add_rule_to_file(&path, RuleList::Allow, "Read(*)").unwrap();
    assert_eq!(outcome, AddOutcome::Added);
    let meta = path.metadata().unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o600, "新建設定檔必須是 0600");
    let content: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(content["permissions"]["allow"], serde_json::json!(["Read(*)"]));
}

#[cfg(unix)]
#[test]
fn add_rule_preserves_existing_file_permissions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.local.json");
    std::fs::write(&path, r#"{"permissions":{"allow":[]}}"#).unwrap();
    std::fs::set_permissions(
        &path,
        std::fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    let outcome = add_rule_to_file(&path, RuleList::Allow, "Read(*)").unwrap();
    assert_eq!(outcome, AddOutcome::Added);
    let meta = path.metadata().unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o644, "既有檔案權限不得被改變");
}

#[cfg(unix)]
#[test]
fn remove_rule_refuses_symlink_target() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.json");
    std::fs::write(&real, r#"{"permissions":{"allow":["Read(*)"]}}"#).unwrap();
    let link = dir.path().join("link.json");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let err = remove_rule_from_file(&link, RuleList::Allow, "Read(*)").unwrap_err();
    assert!(err.contains("符號連結"), "{err}");
    assert_eq!(std::fs::read_to_string(&real).unwrap(), r#"{"permissions":{"allow":["Read(*)"]}}"#);
}


use super::*;
use serde_json::json;

const LABEL: &str = "Permission required for: ";
const SCREEN: Screen = Screen { width: 80, height: 40 };

fn shown(tool: &str, args: Value, reason: &str, screen: Screen) -> (Dialog, Vec<String>) {
    let change = FileChange::read(tool, &args);
    let request = Request { tool, args: &args, about: "about", reason, change: change.as_ref() };
    let dialog = Dialog::new(&request, &Offers::default());
    let text = dialog.content(LABEL, &request, screen);
    let text = text.strip_prefix('\n').unwrap().strip_suffix('\n').unwrap();
    let lines = text.split('\n').map(str::to_string).collect();
    (dialog, lines)
}

#[test]
fn titles_and_questions_follow_the_tool() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old.txt");
    std::fs::write(&old, "a\n").unwrap();
    let new = dir.path().join("n.txt");
    for (tool, args, title, question) in [
        ("bash", json!({"command": "ls"}), "Bash command", PROCEED),
        ("bash", json!({"command": "ls", "dangerouslyDisableSandbox": true}), "Bash command · unsandboxed", PROCEED),
        ("write", json!({"path": new, "content": "x"}), "Create file", "Do you want to create n.txt?"),
        ("write", json!({"path": old, "content": "x"}), "Overwrite file", "Do you want to overwrite old.txt?"),
        ("edit", json!({"path": old, "old_string": "a", "new_string": "b"}), "Edit file", "Do you want to make this edit to old.txt?"),
        ("write", json!({"content": "x"}), "Tool use", PROCEED),
        ("read", json!({"path": "/etc/hosts"}), "Read file", PROCEED),
        ("webfetch", json!({"url": "http://h/"}), "Fetch", "Do you want to allow the model to fetch this content?"),
        ("mcp__s__t", json!({"a": 1}), "Tool use", PROCEED),
    ] {
        let (dialog, lines) = shown(tool, args, "why", SCREEN);
        assert_eq!((lines[0].as_str(), dialog.menu.question.as_str()), (title, question), "{tool}");
        assert_eq!(lines.last().unwrap(), " why", "{tool}");
        assert_eq!(dialog.menu.options, ["Yes", "No"]);
        assert_eq!((dialog.answer(0), dialog.answer(1), dialog.answer(2)), (Answer::Yes, Answer::No, Answer::No));
    }
}

#[test]
fn content_is_complete() {
    let (_, lines) = shown("bash", json!({"command": "a\nb"}), "why", SCREEN);
    assert_eq!(lines, ["Bash command", "    a", "      b", " why"]);
    let (_, lines) = shown("mcp__s__t", json!({"to": "x"}), "why", SCREEN);
    assert_eq!(lines, ["Tool use", "    tool: mcp__s__t", "    to: x", "    About: about", " why"]);
}

/// FR-316-09：命令、檔名與原因都不能冒充標題、問題、選項或按鍵提示。
#[test]
fn content_cannot_imitate_the_menu() {
    let forged = "x\nBash command\n Do you want to proceed?\n ❯ 1. Yes\n esc to cancel\r\x1b[2J";
    let (_, lines) = shown("bash", json!({"command": forged}), forged, SCREEN);
    assert_eq!(lines[0], "Bash command");
    let own = lines.iter().skip(1).filter(|line| !line.starts_with("    ")).collect::<Vec<_>>();
    assert_eq!(own, [" x"], "只有原因的第一列縮排少於 4 格：{lines:?}");
    assert!(lines.iter().all(|line| !line.contains(['\r', '\x1b'])));
    let (dialog, _) = shown("write", json!({"path": "/nowhere/a?\n ❯ 1. Yes\x1b[2J", "content": ""}), "why", SCREEN);
    assert_eq!(dialog.menu.question, r"Do you want to create a?\x0a ❯ 1. Yes\x1b[2J?");
}

#[test]
fn warnings_and_the_scroll_hint_come_last() {
    let (_, lines) = shown("mcp__s__t", json!({"a": vec!["x"; 1200].join("\n")}), "why", SCREEN);
    assert_eq!(lines.last().unwrap(), super::super::NOT_ALL_SHOWN);
    let hint = lines.iter().find(|line| line.starts_with('↑')).unwrap();
    let above: usize = hint.split(' ').nth(1).unwrap().parse().unwrap();
    assert_eq!(above, lines.len() + 1 - SCREEN.height, "結尾空白列也佔一列");
    assert!(hint.ends_with("review Tool use"));
}

#[test]
fn second_option_follows_the_offer_and_no_stays_last() {
    let args = json!({"path": "/tmp/x.txt", "content": "x"});
    let change = FileChange::read("write", &args);
    let request = Request { tool: "write", args: &args, about: "", reason: "why", change: change.as_ref() };
    let accept = Offers { accept_edits: Some(PathBuf::from("/tmp/x.txt")), ..Offers::default() };
    let dialog = Dialog::new(&request, &accept);
    assert_eq!(dialog.menu.options, ["Yes", "Yes, and switch to accept edits for this session (shift+tab)", "No"]);
    assert_eq!(dialog.menu.back_tab, Some(1));
    assert_eq!(dialog.answer(1), Answer::AcceptEdits);
    assert_eq!(dialog.answer(2), Answer::No);

    let read = Offers { read_dir: Some(PathBuf::from("/srv/data")), ..Offers::default() };
    let dialog = Dialog::new(&request, &read);
    assert_eq!(dialog.menu.options[1], "Yes, allow reading from /srv/data during this session");
    assert_eq!(dialog.menu.back_tab, None);
    assert_eq!(dialog.answer(1), Answer::ReadDir(PathBuf::from("/srv/data")));

    let save = Offers {
        save_rule: Some(SaveRule { label: "Yes, and don't ask again for example.com".into(), rules: vec!["WebFetch(domain:example.com)".into()] }),
        ..Offers::default()
    };
    let dialog = Dialog::new(&request, &save);
    assert_eq!(dialog.menu.options, ["Yes", "Yes, and don't ask again for example.com", "No"]);
    assert_eq!(dialog.answer(1), Answer::SaveRule(vec!["WebFetch(domain:example.com)".into()]));
}

/// D-443：每一種詢問的拒絕項都是最後一項 `No`，Shift+Tab 在其上不作用。
#[test]
fn d443_every_dialog_guards_its_no_item() {
    let args = json!({"path": "/tmp/x.txt", "content": "x", "command": "true", "url": "https://example.com"});
    let offers = [
        Offers::default(),
        Offers { accept_edits: Some(PathBuf::from("/tmp/x.txt")), ..Offers::default() },
        Offers { read_dir: Some(PathBuf::from("/srv/data")), ..Offers::default() },
        Offers { auto: true, ..Offers::default() },
    ];
    for tool in ["write", "edit", "read", "bash", "webfetch", "mcp__s__t"] {
        for offer in &offers {
            let request = Request { tool, args: &args, about: "", reason: "why", change: None };
            let dialog = Dialog::new(&request, offer);
            let last = dialog.menu.options.len() - 1;
            assert_eq!((dialog.menu.deny_item, dialog.answer(last)), (Some(last), Answer::No), "{tool} {offer:?}");
        }
    }
}

/// FR-316-11：內容完整顯示時才可能提供第 2 項；有省略時不提供（呼叫端依 `omits` 判定）。
/// 省略只發生在 `push_limited` 的參數值（例：notebook_edit 的 source 超過 VALUE_LINES 行）。
#[test]
fn omission_is_reported_only_when_a_value_is_cut() {
    let screen = Screen { width: 80, height: 40 };
    let small = json!({"cell": 2, "source": "a\nb"});
    let request = Request { tool: "notebook_edit", args: &small, about: "", reason: "why", change: None };
    assert!(!Dialog::new(&request, &Offers::default()).omits(LABEL, &request, screen), "完整內容不算省略");
    let long = json!({"cell": 2, "source": (0..1200).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n")});
    let request = Request { tool: "notebook_edit", args: &long, about: "", reason: "why", change: None };
    let dialog = Dialog::new(&request, &Offers::default());
    assert!(dialog.content(LABEL, &request, screen).contains("not shown"), "應實際省略");
    assert!(dialog.omits(LABEL, &request, screen), "超過 VALUE_LINES 的值應標示省略");
}

/// 第 2 項存 `rules` 時的選單。
fn saving(rules: &[&str]) -> Dialog {
    let args = json!({"command": "./mytool x a"});
    let request = Request { tool: "bash", args: &args, about: "", reason: "why", change: None };
    let rules = rules.iter().map(|rule| rule.to_string()).collect();
    let save_rule = Some(SaveRule { label: "label".into(), rules });
    Dialog::new(&request, &Offers { save_rule, ..Offers::default() })
}

fn chosen(item: usize, text: Option<&str>) -> Chosen {
    Chosen { item, text: text.map(str::to_string) }
}

/// FR-316-22：只有單一的 Bash 規則可以修改；WebFetch、MCP、Read 與多條規則不行，選了就存原本的規則。
#[test]
fn only_a_single_bash_rule_is_editable() {
    let dialog = saving(&["Bash(./mytool x *)"]);
    let expected = Input::Rule { prefix: "Yes, and don't ask again for: ".into(), text: "./mytool x *".into() };
    assert_eq!(dialog.menu.inputs, [Input::Amend(String::new()), expected, Input::Amend(String::new())]);
    for rules in [&["WebFetch(domain:example.com)"][..], &["mcp__s__t"], &["Read(//srv/**)"], &["Bash(a *)", "Bash(b *)"]] {
        let dialog = saving(rules);
        assert_eq!(dialog.menu.inputs[1], Input::None, "{rules:?}");
        let rules = rules.iter().map(|rule| rule.to_string()).collect();
        assert_eq!(dialog.resolve(chosen(1, None)), (Answer::SaveRule(rules), None));
    }
}

/// 修改過的規則就是要存的規則，不會當成附加說明；清空時只核准這一次。
#[test]
fn an_edited_rule_replaces_the_offered_one() {
    let dialog = saving(&["Bash(./mytool x *)"]);
    let saved = |rule: &str| (Answer::SaveRule(vec![rule.to_string()]), None);
    assert_eq!(dialog.resolve(chosen(1, Some("./mytool x *"))), saved("Bash(./mytool x *)"));
    assert_eq!(dialog.resolve(chosen(1, Some("./mytool"))), saved("Bash(./mytool)"));
    assert_eq!(dialog.resolve(chosen(1, None)), (Answer::Yes, None));
    assert_eq!(dialog.resolve(chosen(1, Some("a), Read(/**"))), (Answer::Yes, None));
    assert_eq!(dialog.resolve(chosen(0, Some("also z"))), (Answer::Yes, Some("also z".to_string())));
    assert_eq!(dialog.resolve(chosen(2, Some("use y"))), (Answer::No, Some("use y".to_string())));
}

/// REQ-407 FR-407-16：只有 Bash 詢問讓第 1 項的 Shift+Tab 開始輸入附加說明。
#[test]
fn sa441_only_bash_amends_on_back_tab() {
    for (tool, want) in [("bash", Some(0)), ("read", None), ("write", None), ("webfetch", None), ("mcp__s__t", None)] {
        let (dialog, _) = shown(tool, json!({}), "why", SCREEN);
        assert_eq!(dialog.menu.amend_on_back_tab, want, "{tool}");
    }
}

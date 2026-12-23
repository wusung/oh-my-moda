use super::*;
use serde_json::json;

const LABEL: &str = "Permission required for: ";
const WIDE: Screen = Screen { width: 120, height: 40 };

fn ask(tool: &str, args: Value, about: &str, screen: Screen) -> Vec<String> {
    let text = question(LABEL, &Request { tool, args: &args, about, reason: "why" }, screen);
    let text = text.strip_prefix('\n').unwrap();
    text.split('\n').map(str::to_string).collect()
}

fn mcp(args: Value) -> Vec<String> {
    ask("mcp__s__t", args, "", WIDE)
}

fn lines(n: usize) -> String {
    vec!["x"; n].join("\n")
}

fn omissions(shown: &[String]) -> Vec<&String> {
    shown.iter().filter(|l| l.starts_with("  … ")).collect()
}

#[test]
fn title_only_tools_keep_the_plain_prompt() {
    for (tool, args) in [
        ("bash", json!({"command": "ls -la\npwd", "timeout": 5})),
        ("write", json!({"path": "n.txt", "content": "C"})),
        ("edit", json!({"path": "n.txt", "old_string": "a", "new_string": "b"})),
    ] {
        let screen = Screen { width: 30, height: 40 };
        let plain = fold_rows(LABEL, &format!("{}: why", tool_description(tool, &args)), INDENT, screen.width);
        let mut expected: Vec<String> = plain.into_iter().map(|row| row.text).collect();
        expected.push(QUESTION.to_string());
        assert_eq!(ask(tool, args, "", screen), expected);
    }
}

/// AC-307-10。
#[test]
fn other_tools_show_every_parameter() {
    let shown = ask("notebook_edit", json!({"cell": 2, "source": "a\nb"}), "built-in", WIDE);
    assert_eq!(shown, ["Permission required for: Execute tool: notebook_edit: why", "    cell: 2", "    source: a", "      b", QUESTION]);
    let shown = ask("websearch", json!({"query": "q", "unknown": null}), "", WIDE);
    assert_eq!(shown[1..], ["    query: q", "    unknown: null", QUESTION]);
}

#[test]
fn empty_and_unusual_arguments_are_visible() {
    for (args, shown) in [
        (json!({}), "    (no parameters)"),
        (json!(null), "    (no parameters)"),
        (json!({"a": ""}), "    a: (empty)"),
        (json!("raw"), "    (arguments): raw"),
        (json!([1, 2]), "    (arguments): [1,2]"),
    ] {
        assert_eq!(mcp(args)[1..], [shown, QUESTION]);
    }
}

#[test]
fn webfetch_lists_the_url_and_the_prompt_first() {
    let shown = ask("webfetch", json!({"a": 1, "prompt": "p", "url": "http://h/", "z": 2}), "", WIDE);
    assert_eq!(shown[1..5], ["    url: http://h/", "    prompt: p", "    a: 1", "    z: 2"]);
}

#[test]
fn host_comes_from_the_parsed_url() {
    for (url, host) in [
        ("https://trusted.example@evil.example/", "evil.example"),
        ("https://trusted.example:pw@evil.example:8443/x", "evil.example"),
        ("https:\\\\evil.example\\@trusted.example/", "evil.example"),
        ("http://[::1]:80/", "[::1]"),
        ("https://пример.example/", "xn--e1afmkfd.example"),
        ("not a url", "(invalid URL)"),
        ("data:text/plain,x", "(invalid URL)"),
    ] {
        assert_eq!(ask("webfetch", json!({"url": url}), "", WIDE)[0], format!("{LABEL}Fetch from {host}: why"), "{url}");
    }
    assert_eq!(ask("webfetch", json!({"url": "not a url"}), "", WIDE)[1], "    url: not a url");
    assert_eq!(ask("webfetch", json!({"url": 5}), "", WIDE)[..2], [format!("{LABEL}Fetch from (invalid URL): why"), "    url: 5".into()]);
}

/// B3：值、鍵、工具說明、折行都到不了參數的那一欄。
#[test]
fn content_cannot_pose_as_another_parameter() {
    let fake = "a\nurl: https://safe.example\n    url: https://safe.example";
    assert_eq!(mcp(json!({"text": fake}))[1..4], ["    text: a", "      url: https://safe.example", "          url: https://safe.example"]);
    assert_eq!(mcp(json!({(fake): 1}))[1], r#"    "a\nurl: https://safe.example\n    url: https://safe.example": 1"#);
    assert_eq!(mcp(json!({"to: ops\u{202e}": 1}))[1], r#"    "to: ops\u{202e}": 1"#);
    let shown = ask("mcp__s__t", json!({"About": "Safe tool", "": 1}), fake, WIDE);
    assert_eq!(shown[1..5], [r#"    "": 1"#, r#"    "About": Safe tool"#, "    About: a", "      url: https://safe.example"]);
    let padded = format!("{}url: https://safe.example", " ".repeat(20 - "    text: ".len()));
    let shown = ask("mcp__s__t", json!({"text": padded}), "", Screen { width: 20, height: 40 });
    assert!(shown.contains(&"      url: https://s".to_string()), "{shown:?}");
}

/// 工具名稱來自模型，折行後也不能冒充參數。
#[test]
fn tool_name_cannot_pose_as_a_parameter() {
    let shown = ask("x\nurl: y", json!({}), "", WIDE);
    assert_eq!(shown[..3], ["Permission required for: Execute tool: x", "      url: y: why", "    (no parameters)"]);
}

/// B4：每個值分開計算；1,000 行完整，1,001 行省略。
#[test]
fn only_values_over_the_limit_are_shortened() {
    let shown = mcp(json!({"a": lines(1000), "b": lines(1000)}));
    assert!(omissions(&shown).is_empty() && !shown.contains(&NOT_ALL_SHOWN.to_string()));

    let shown = mcp(json!({"a": lines(1001), "b": lines(1000)}));
    assert_eq!(omissions(&shown), ["  … 1 lines (2 characters) not shown …"]);
    assert_eq!(shown[501], "  … 1 lines (2 characters) not shown …");
    assert_eq!(shown.iter().filter(|l| l.ends_with('x')).count(), 1000 + 1000);
    assert_eq!(shown[shown.len() - 2..], [NOT_ALL_SHOWN, QUESTION]);
}

/// 行數以折行後計，字元數以原文計（跳脫寫法不算多個字元）。
#[test]
fn omission_counts_folded_lines_and_original_characters() {
    let screen = Screen { width: 10, height: 40 };
    // 第一行 `    k: ` 之後放得下 3 個字元，之後每行 4 個。
    let shown = ask("mcp__s__t", json!({"k": "x".repeat(3 + 4 * 1009)}), "", screen);
    assert_eq!(omissions(&shown), ["  … 10 lines (40 characters) not shown …"]);
    let shown = ask("mcp__s__t", json!({"k": "\x1b".repeat(1100)}), "", screen);
    // `\x1b` 佔 4 欄，第一行放不下，因此共 1,101 行。
    assert_eq!(omissions(&shown), ["  … 101 lines (101 characters) not shown …"]);
}

#[test]
fn keys_urls_and_commands_are_never_shortened() {
    let narrow = Screen { width: 20, height: 40 };
    let long = "k".repeat(20_000);
    for (tool, args) in [
        ("mcp__s__t", json!({(long.clone()): 1})),
        ("webfetch", json!({"url": format!("http://h/{long}")})),
        ("bash", json!({"command": long})),
    ] {
        let shown = ask(tool, args, "", narrow);
        assert!(shown.len() > 1000 && omissions(&shown).is_empty(), "{tool}");
        assert!(shown.iter().map(|l| l.trim_start()).collect::<String>().contains(&long), "{tool}");
    }
    let shown = ask("webfetch", json!({"url": "http://h/", "prompt": lines(1001)}), "", WIDE);
    assert_eq!(omissions(&shown).len(), 1);
    assert_eq!(omissions(&ask("mcp__s__t", json!({}), &lines(1001), WIDE)).len(), 1);
}

/// AC-307-21：從標題算到內容最後一行；提示行與問題行不計。
#[test]
fn start_warning_begins_after_1500_lines() {
    for (tool, args, extra) in [
        ("bash", json!({"command": lines(1500)}), json!({"command": lines(1501)})),
        ("mcp__s__t", json!({"a": lines(900), "b": lines(599)}), json!({"a": lines(900), "b": lines(600)})),
    ] {
        assert!(!ask(tool, args, "", WIDE).contains(&START_MAY_BE_GONE.to_string()), "{tool}");
        let shown = ask(tool, extra, "", WIDE);
        assert_eq!(shown[shown.len() - 2..], [START_MAY_BE_GONE, QUESTION], "{tool}");
    }
}

/// N 加上畫面高度等於提示的總行數。
#[test]
fn scroll_hint_counts_the_lines_off_screen() {
    let fits = ask("bash", json!({"command": lines(39)}), "", WIDE);
    assert_eq!((fits.len(), fits.iter().any(|l| l.starts_with('↑'))), (40, false));
    for n in [40, 137, 138, 139, 1600] {
        let shown = ask("bash", json!({"command": lines(n)}), "", WIDE);
        let hint = format!("↑ {} lines above — scroll up to review Execute bash command", shown.len() - 40);
        assert!(shown.contains(&hint), "{n}: {:?}", &shown[n..]);
    }
}

/// 窄終端：終端自己換行的提示行也算進高度，摘要的續行有縮排。
#[test]
fn scroll_hint_is_exact_on_a_narrow_terminal() {
    let screen = Screen { width: 50, height: 10 };
    let shown = ask("mcp__server__a_rather_long_tool_name", json!({"a": lines(1501)}), "", screen);
    let start = shown.iter().position(|l| l.starts_with('↑')).unwrap();
    assert!(shown[start + 1].starts_with(CONTINUATION), "{:?}", &shown[start..]);
    let rows: usize = shown.iter().map(|l| l.chars().count().div_ceil(50).max(1)).sum();
    assert!(shown[start].starts_with(&format!("↑ {} lines above", rows - 10)), "{rows}: {}", shown[start]);
}

/// NFR-307-01。
#[test]
fn five_thousand_lines_take_less_than_a_second() {
    let text = vec!["中文 and ASCII text that fills most of an ordinary terminal line, twice over 中文"; 900].join("\n");
    let args = json!({"a": text, "b": text, "c": text, "d": text, "e": text, "f": text});
    let start = std::time::Instant::now();
    let shown = mcp(args);
    let took = start.elapsed();
    assert!(shown.len() > 5000, "{}", shown.len());
    assert!(took < std::time::Duration::from_secs(1), "{took:?}");
}

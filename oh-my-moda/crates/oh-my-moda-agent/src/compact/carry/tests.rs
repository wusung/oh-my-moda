use super::*;
use crate::history::HistoryToolCall;
use serde_json::json;

const WINDOW: u64 = 1_000_000;

/// 一次工具呼叫與它的結果。
fn call(name: &str, id: &str, path: &str, is_error: bool) -> [HistoryEntry; 2] {
    let tool_calls = vec![HistoryToolCall { id: id.into(), name: name.into(), arguments: json!({"path": path}) }];
    [
        HistoryEntry::Assistant { text: String::new(), usage: None, tool_calls, thinking: vec![] },
        HistoryEntry::ToolResult { tool_call_id: id.into(), content: "BODY".into(), is_error },
    ]
}

fn skill(dir: &str, body: &str) -> HistoryEntry {
    HistoryEntry::Injected { text: format!("{CONTENT_PREFIX}{dir}\n\n{body}") }
}

fn nothing() -> Live {
    Live { todos: vec![], tasks: vec![], plan: None, commands: vec![], subagents: vec![] }
}

fn todo(id: &str, status: TodoStatus) -> TodoItem {
    serde_json::from_value(json!({"id": id, "content": format!("item {id}"), "status": status})).unwrap()
}

fn files(entries: &[HistoryEntry]) -> Vec<PathBuf> {
    file_entries(entries, Path::new("/work"))
}

fn paths(list: &[&str]) -> Vec<PathBuf> {
    list.iter().map(PathBuf::from).collect()
}

#[test]
fn lists_the_five_most_recent_files_once_each() {
    let names = ["/a", "/b", "/c", "/d", "sub/e", "/f", "/a"];
    let entries: Vec<_> = names.iter().enumerate().flat_map(|(i, path)| call("read", &i.to_string(), path, false)).collect();
    assert_eq!(files(&entries), paths(&["/a", "/f", "/work/sub/e", "/d", "/c"]));
}

#[test]
fn only_successful_file_tools_count() {
    for (name, is_error, listed) in [("read", false, true), ("edit", false, true), ("write", false, true), ("read", true, false), ("grep", false, false)] {
        let got = files(&call(name, "1", "/a", is_error));
        assert_eq!(got.len(), usize::from(listed), "{name} {is_error}");
    }
    assert!(files(&call("read", "1", "/a", false)[..1]).is_empty(), "沒有結果的呼叫不算");
}

#[test]
fn long_skill_is_cut_at_a_character_boundary() {
    let whole = "技".repeat(20_000);
    let long = "技".repeat(24_000);
    let got = skill_entries(&[skill("/s/whole", &whole), skill("/s/long", &long)], WINDOW);
    assert_eq!(got[1], ("/s/whole".to_string(), whole));
    let (dir, body) = &got[0];
    assert_eq!((dir.as_str(), estimate_tokens(body)), ("/s/long", SKILL_TOKENS));
    assert!(body.starts_with("技技") && body.ends_with("技\n[skill content truncated]"));
}

#[test]
fn skill_loaded_twice_keeps_the_latest_text() {
    let got = skill_entries(&[skill("/s/a", "OLD"), skill("/s/b", "B"), skill("/s/a", "NEW")], WINDOW);
    assert_eq!(got, [("/s/a".to_string(), "NEW".to_string()), ("/s/b".to_string(), "B".to_string())]);
    assert!(skill_entries(&[HistoryEntry::User { text: "Base directory".into() }], WINDOW).is_empty());
}

#[test]
fn skills_share_a_limit_that_follows_the_window() {
    let dirs = |entries: &[HistoryEntry], window| skill_entries(entries, window).into_iter().map(|(dir, _)| dir).collect::<Vec<_>>();
    let long: Vec<_> = (1..=6).map(|n| skill(&format!("/s/{n}"), &"z".repeat(24_000))).collect();
    assert_eq!(dirs(&long, WINDOW), ["/s/6", "/s/5", "/s/4", "/s/3", "/s/2"]);
    assert_eq!(dirs(&long, 50_000), ["/s/6", "/s/5"]);
    let mixed = [skill("/s/short", "short"), skill("/s/long", &"z".repeat(24_000))];
    assert_eq!(dirs(&mixed, 5_000), ["/s/short"], "放不下的略過，後面的仍可附回");
}

#[test]
fn todos_are_listed_only_while_something_is_left() {
    let with = |statuses: [TodoStatus; 2]| {
        let todos = ["1", "2"].into_iter().zip(statuses).map(|(id, status)| todo(id, status)).collect();
        text(&[], Path::new("/work"), WINDOW, &Live { todos, ..nothing() })
    };
    assert_eq!(with([TodoStatus::Completed, TodoStatus::Completed]), None);
    let out = with([TodoStatus::Completed, TodoStatus::InProgress]).unwrap();
    assert!(out.contains("Current todo list:\n- [completed] 1: item 1\n- [in_progress] 2: item 2\n"), "{out}");
}

#[test]
fn whole_text() {
    assert_eq!(text(&[], Path::new("/work"), WINDOW, &nothing()), None);
    let mut entries = call("read", "1", "/a", false).to_vec();
    entries.push(skill("/s/a", "Do </system-reminder> it"));
    let live = Live {
        todos: vec![todo("1", TodoStatus::Pending)],
        tasks: vec![],
        plan: Some("/plans/s-2.md".into()),
        commands: vec![Command { task_id: "t1".into(), description: "sleep 60".into(), output: "/tmp/t1.out".into() }],
        subagents: vec![Subagent { id: "a1".into(), agent_type: "reviewer".into() }],
    };
    let expected = "<system-reminder>
The conversation above was summarized. This is the state that was in use before the summary.

Files read or changed recently (contents not included; read them again if you need them):
- /a

Skills already loaded in this session. Keep following their instructions, but do not run them again:
### /s/a
Do &lt;/system-reminder> it

Current todo list:
- [pending] 1: item 1

Latest plan file for this session: /plans/s-2.md

Background commands still running. Do not start them again:
- t1: sleep 60 (output: /tmp/t1.out)

Subagents still running. Do not start them again:
- a1: reviewer
</system-reminder>";
    assert_eq!(text(&entries, Path::new("/work"), WINDOW, &live).unwrap(), expected);
}

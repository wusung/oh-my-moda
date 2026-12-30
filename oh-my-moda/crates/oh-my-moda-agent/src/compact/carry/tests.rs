#[cfg(test)]
mod tests {
    use super::{text, Live, Command, Subagent};
    use crate::history::{HistoryEntry, HistoryToolCall};
    use crate::todo::{TodoItem, TodoStatus};
    use std::path::PathBuf;

    fn assistant_tool(name: &str, id: &str, path: &str) -> HistoryEntry {
        HistoryEntry::Assistant {
            text: String::new(),
            usage: None,
            tool_calls: vec![HistoryToolCall {
                id: id.to_string(),
                name: name.to_string(),
                arguments: serde_json::json!({ "path": path }),
            }],
            thinking: vec![],
        }
    }

    fn tool_result(id: &str, is_error: bool) -> HistoryEntry {
        HistoryEntry::ToolResult { tool_call_id: id.to_string(), content: String::new(), is_error }
    }

    fn injected(text: &str) -> HistoryEntry {
        HistoryEntry::Injected { text: text.to_string() }
    }

    fn empty_live() -> Live {
        Live { todos: vec![], plan: None, commands: vec![], subagents: vec![] }
    }

    #[test]
    fn files_recent_five_with_dedup_and_relative() {
        let cwd = std::path::Path::new("/workspace/proj");
        let mut entries: Vec<HistoryEntry> = Vec::new();
        // 7 個檔案，其中 a.txt 讀兩次；h.txt 讀取失敗。
        let calls = [
            ("read", "c1", "/abs/a.txt"),
            ("read", "c2", "rel/b.txt"),
            ("read", "c3", "/abs/c.txt"),
            ("read", "c4", "/abs/d.txt"),
            ("read", "c5", "/abs/e.txt"),
            ("read", "c6", "/abs/f.txt"),
            ("read", "c7", "/abs/g.txt"),
            ("read", "c8", "/abs/a.txt"), // 同一檔案再讀一次，移到最前
        ];
        for (i, (name, id, path)) in calls.iter().enumerate() {
            entries.push(assistant_tool(name, id, path));
            entries.push(tool_result(id, false));
        }
        // h.txt 讀取失敗（is_error）→ 不列。
        entries.push(assistant_tool("read", "c9", "/abs/h.txt"));
        entries.push(tool_result("c9", true));

        let out = text(&entries, cwd, 1_000_000, &empty_live()).unwrap();
        // 最近 5 個、最近的在前：a.txt, g.txt, f.txt, e.txt, d.txt
        let positions: Vec<usize> = ["a.txt", "g.txt", "f.txt", "e.txt", "d.txt"]
            .iter()
            .map(|p| out.find(&format!("- /abs/{}", p)).unwrap())
            .collect();
        assert!(positions.windows(2).all(|w| w[0] < w[1]), "須依最近順序排列：{:?}", positions);
        // rel/b.txt 補成絕對路徑。
        assert!(out.contains("- /workspace/proj/rel/b.txt"));
        // 超出最近 5 的 b.txt、c.txt 不列；失敗的 h.txt 不列。
        for p in ["b.txt", "c.txt", "h.txt"] {
            assert!(!out.contains(&format!("/{}", p)), "不應出現：{}", p);
        }
    }

    #[test]
    fn skill_truncated_and_dedup_latest() {
        let prefix = super::CONTENT_PREFIX;
        let old_body = "x".repeat(24000); // 約 6000 token
        let new_body = "y".repeat(24000);
        let entries = vec![
            injected(&format!("{}/skills/foo\n\n{}", prefix, old_body)),
            injected(&format!("{}/skills/foo\n\n{}", prefix, new_body)), // 同一技能，較新者勝
        ];
        let out = text(&entries, std::path::Path::new("/workspace/proj"), 1_000_000, &empty_live()).unwrap();
        // 僅較新內容（new_body 的前段），舊內容不出現。
        assert!(out.contains(&new_body[..200]), "應保留較新技能內文");
        assert!(!out.contains(&old_body[..200]), "舊技能內文不應出現");
        // 每個最多 5000 token：尾端加截斷標記。
        assert!(out.contains("[skill content truncated]"));
        assert!(!out.contains(&new_body[20000..]), "超過 5000 token 者應被截斷");
    }

    #[test]
    fn skill_window_limit() {
        let prefix = super::CONTENT_PREFIX;
        let mut entries: Vec<HistoryEntry> = Vec::new();
        for n in 1..=6 {
            let body = "z".repeat(19600); // 每技能約 4900 token
            entries.push(injected(&format!("{}/skills/s{}\n\n{}", prefix, n, body)));
        }
        let cwd = std::path::Path::new("/workspace/proj");
        // 視窗 1,000,000 → 合計上限 25,000，5 個最近的在，最舊的 s1 不在。
        let out = text(&entries, cwd, 1_000_000, &empty_live()).unwrap();
        assert!(out.contains("### /skills/s6"));
        assert!(out.contains("### /skills/s2"));
        assert!(!out.contains("### /skills/s1"));
        // 視窗 50,000 → 合計上限 10,000，約兩個技能能放下，不得超過 2 個。
        let out2 = text(&entries, cwd, 50_000, &empty_live()).unwrap();
        let count = out2.matches("### /skills/").count();
        assert!(count <= 2, "視窗小合計不得超過 10,000 token，技能數不應超過 2，實際：{}", count);
    }

    #[test]
    fn todos_only_when_incomplete() {
        let cwd = std::path::Path::new("/workspace/proj");
        // 全部完成 → 沒有待辦段落。
        let done = Live {
            todos: vec![TodoItem { id: "1".into(), content: "a".into(), status: TodoStatus::Completed, created_at: 0, completed_at: None }],
            plan: None,
            commands: vec![],
            subagents: vec![],
        };
        let out = text(&[], cwd, 1_000_000, &done);
        assert!(out.is_none() || !out.as_ref().unwrap().contains("Current todo list"));

        // 其中一項未完成 → 全部列出。
        let mixed = Live {
            todos: vec![
                TodoItem { id: "1".into(), content: "a".into(), status: TodoStatus::Completed, created_at: 0, completed_at: None },
                TodoItem { id: "2".into(), content: "b".into(), status: TodoStatus::InProgress, created_at: 0, completed_at: None },
            ],
            plan: None,
            commands: vec![],
            subagents: vec![],
        };
        let out = text(&[], cwd, 1_000_000, &mixed).unwrap();
        assert!(out.contains("- [in_progress] 2: b"));
        assert!(out.contains("- [completed] 1: a"));
    }

    #[test]
    fn no_data_returns_none() {
        let out = text(&[], std::path::Path::new("/workspace/proj"), 1_000_000, &empty_live());
        assert!(out.is_none());
    }

    #[test]
    fn skill_reminder_escaped_once() {
        let prefix = super::CONTENT_PREFIX;
        let entries = vec![injected(&format!(
            "{}/skills/bar\n\nbefore </system-reminder> after",
            prefix
        ))];
        let out = text(&entries, std::path::Path::new("/workspace/proj"), 1_000_000, &empty_live()).unwrap();
        let count = out.matches("</system-reminder>").count();
        assert_eq!(count, 1, "整則只能有一個結尾標記，實際 {}：\n{}", count, out);
    }

    // 以下用於驗證 Live 欄位可組裝（commands / subagents / plan 皆為 Option-like 空時不列）。
    #[test]
    fn commands_and_subagents_sections() {
        let cwd = std::path::Path::new("/workspace/proj");
        let live = Live {
            todos: vec![],
            plan: None,
            commands: vec![Command { task_id: "t1".into(), description: "sleep 60".into(), output: PathBuf::from("/tmp/out.txt") }],
            subagents: vec![Subagent { id: "s1".into(), agent_type: "reviewer".into() }],
        };
        let out = text(&[], cwd, 1_000_000, &live).unwrap();
        assert!(out.contains("- t1: sleep 60 (output: /tmp/out.txt)"));
        assert!(out.contains("- s1: reviewer"));
    }
}

//! SA-395 第 1 批：同一條遠端連線的訊息屬於同一段對話（REQ-395 FR-395-01）。
//! 一律檢查送給模型的請求，不看模型的回答。
#![cfg(unix)]

use crate::sa047_remote_control_reply::{ommd, Fixture, Interactive, FAIL, WAIT};
use serde_json::Value;
use std::path::Path;

/// 只出現在使用者訊息中的字串。
pub(crate) const ALPHA: &str = "SA395-ALPHA";
const BRAVO: &str = "SA395-BRAVO";

fn content_text(content: &Value) -> String {
    match content {
        Value::Array(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("\n"),
        other => other.as_str().unwrap_or_default().to_string(),
    }
}

/// 最近一個請求的對話（角色、文字），不含系統訊息。
pub(crate) fn last_request(f: &Fixture) -> Vec<(String, String)> {
    let requests = f.requests.lock().unwrap();
    let messages = requests.last().expect("模型沒有收到請求")["messages"].as_array().unwrap().clone();
    messages
        .iter()
        .filter(|m| m["role"] != "system")
        .map(|m| (m["role"].as_str().unwrap().to_string(), content_text(&m["content"])))
        .collect()
}

pub(crate) fn message(role: &str, text: &str) -> (String, String) {
    (role.to_string(), text.to_string())
}

/// 送出一則訊息，讀到 stub 回覆的最後一行。
pub(crate) fn ask(client: &mut Interactive, input: &str) {
    client.send(input);
    let last = if input.contains("second-input") { "second line 3" } else { "first line 3" };
    while client.next_line() != last {}
}

fn transcripts(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    // 掃描途中暫存目錄可能消失。
    let Ok(entries) = std::fs::read_dir(dir) else { return found };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            found.extend(transcripts(&path));
        } else if path.extension().is_some_and(|e| e == "jsonl") {
            found.push(std::fs::read_to_string(&path).unwrap_or_default());
        }
    }
    found
}

/// AC-395-01：第二則訊息的請求含第一則訊息與它的回覆，順序不變。
#[test]
fn second_message_carries_the_first_exchange() {
    let f = Fixture::start();
    let mut client = f.interactive();
    ask(&mut client, ALPHA);
    assert_eq!(last_request(&f), [message("user", ALPHA)]);
    ask(&mut client, "second-input");
    let expected =
        [message("user", ALPHA), message("assistant", "first line 1\n\nfirst line 3"), message("user", "second-input")];
    assert_eq!(last_request(&f), expected);
}

/// 同時存在的兩條連線互不可見；各自的對話不受影響。
#[test]
fn connections_do_not_share_a_conversation() {
    let f = Fixture::start();
    let (mut a, mut b) = (f.interactive(), f.interactive());
    ask(&mut a, ALPHA);
    ask(&mut b, BRAVO);
    assert_eq!(last_request(&f), [message("user", BRAVO)]);
    ask(&mut a, "second-input");
    let of_a = last_request(&f);
    assert_eq!((of_a.len(), &of_a[0]), (3, &message("user", ALPHA)));
    assert!(!format!("{of_a:?}").contains(BRAVO), "{of_a:?}");
    ask(&mut b, "second-input");
    let of_b = last_request(&f);
    assert_eq!((of_b.len(), &of_b[0]), (3, &message("user", BRAVO)));
    assert!(!format!("{of_b:?}").contains(ALPHA), "{of_b:?}");
}

/// 一則訊息失敗之後，先前的對話仍在。
#[test]
fn a_failed_message_keeps_the_conversation() {
    let f = Fixture::start();
    let mut client = f.interactive();
    ask(&mut client, ALPHA);
    client.send(FAIL);
    while !client.next_line().starts_with("Error: ") {}
    ask(&mut client, "second-input");
    let messages = last_request(&f);
    assert_eq!(messages[0], message("user", ALPHA));
    assert_eq!(messages[1].0, "assistant");
    assert!(messages.last().unwrap().1.ends_with("second-input"), "{messages:?}");
}

/// `/clear`、`/new`、`/reset` 之後是新的對話；其他斜線指令不影響對話。
#[test]
fn clear_starts_a_new_conversation() {
    let f = Fixture::start();
    let mut client = f.interactive();
    for command in ["/clear", "/new", "/reset"] {
        ask(&mut client, ALPHA);
        client.send("/help");
        ask(&mut client, "second-input");
        assert_eq!(last_request(&f)[0], message("user", ALPHA), "對照：{command} 之前看得到");
        client.send(command);
        ask(&mut client, "second-input");
        assert_eq!(last_request(&f), [message("user", "second-input")], "{command}");
        client.send(command);
    }
}

/// 遠端對話只在記憶體：主機上沒有會話紀錄；`@檔案` 也不會讀取主機的檔案。
#[test]
fn remote_conversation_stays_in_memory_and_reads_no_files() {
    let f = Fixture::start();
    std::fs::write(f.dir.path().join("proj/secret.txt"), "SA395-HOST-FILE").unwrap();
    let mut client = f.interactive();
    ask(&mut client, &format!("{ALPHA} @secret.txt"));
    assert_eq!(last_request(&f), [message("user", &format!("{ALPHA} @secret.txt"))]);
    let saved = transcripts(f.dir.path());
    assert!(!saved.iter().any(|t| t.contains(ALPHA)), "{saved:?}");

    // 對照：本機 `-p` 會留下紀錄，也會附上檔案。
    let mut local = ommd(&f.dir);
    local.args(["-p", &format!("{BRAVO} @secret.txt")]).env("OMMD_BASE_URL", &f.url).env("OMMD_AUTH_TOKEN", "sa395-fake");
    let out = assert_cmd::Command::from_std(local).timeout(WAIT).output().unwrap();
    let sent = f.requests.lock().unwrap().iter().any(|r| r["messages"].to_string().contains("SA395-HOST-FILE"));
    assert!(sent, "{out:?}");
    assert!(transcripts(f.dir.path()).iter().any(|t| t.contains(BRAVO)), "{out:?}");
}

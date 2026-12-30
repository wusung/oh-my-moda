//! SA-346 第 3 批（REQ-309 FR-309-22）：遠端控制的 `UserPromptSubmit` hook。
#![cfg(unix)]

use crate::sa047_remote_control_reply::{Fixture, Interactive};
use crate::sa346_prompt_support::block;
use serde_json::{json, Value};

/// 重新啟動伺服器，並設定只擋下含 `BLOCK-ME` 訊息的 hook。
fn start() -> Fixture {
    let mut f = Fixture::start();
    let home = f.dir.path().join("home/.ommd");
    std::fs::create_dir_all(&home).unwrap();
    let reply = home.join("hook-out");
    std::fs::write(&reply, block("WHY")).unwrap();
    let command = format!("case \"$(cat)\" in *BLOCK-ME*) cat '{}';; *) echo '{{}}';; esac", reply.display());
    let settings = json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": command}]}]}});
    std::fs::write(home.join("settings.json"), settings.to_string()).unwrap();
    f.restart();
    f
}

fn requests(f: &Fixture) -> Vec<Value> {
    f.requests.lock().unwrap().clone()
}

/// 讀到內容是 `last` 的那一行為止。
fn read_until(client: &mut Interactive, last: &str) -> Vec<String> {
    let mut lines = Vec::new();
    while lines.last().map(String::as_str) != Some(last) {
        lines.push(client.next_line());
    }
    lines
}

/// 用戶端收到完整的理由；被擋下的訊息不進入對話，之後的訊息在歷史中只出現一次。
#[test]
fn a_blocked_remote_message_is_explained_and_left_out_of_the_history() {
    let f = start();
    let mut client = f.interactive();
    client.send("BLOCK-ME secret");
    let reply = read_until(&mut client, "Original prompt: BLOCK-ME secret");
    assert_eq!(reply[..2], ["UserPromptSubmit operation blocked by hook:", "WHY"]);
    assert_eq!(requests(&f).len(), 0);

    client.send("second-message");
    read_until(&mut client, "first line 3");
    client.send("third-message");
    read_until(&mut client, "first line 3");
    let sent: Vec<String> = requests(&f).iter().map(|r| r["messages"].to_string()).collect();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert!(sent.iter().all(|m| !m.contains("BLOCK-ME")), "{sent:?}");
    assert_eq!(sent[0].matches("second-message").count(), 1, "{sent:?}");
    assert_eq!(sent[1].matches("second-message").count(), 1, "歷史沒有重複：{sent:?}");
    assert_eq!(sent[1].matches("third-message").count(), 1, "{sent:?}");
}

# D-244（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-244（High）：收到 `message_stop` 就視為回覆完成，不等連線關閉（REQ-327 FR-327-14）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd`（分支 `D-244-swe-ommd`，已建好）。

## 需求
- `message_stop` 之後的讀取錯誤不影響結果，也不重送請求。
- 端點保持連線時，不等連線關閉就完成。
- `message_stop` 之前中斷仍為錯誤。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd/oh-my-moda/crates/oh-my-moda-model/tests/d244_message_stop.rs`
```
//! D-244（REQ-327 FR-327-14）：收到 `message_stop` 就完成，不等連線關閉。
//!
//! 以 `content-length` 大於實際內容後斷線，重現沒有 `close_notify` 時的讀取錯誤。

use oh_my_moda_model::traits::{Generation, Model};
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, RetryPolicy};
use serde_json::json;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// 讀完一個請求，避免關閉時還有未讀的資料。
fn read_request(stream: &TcpStream) {
    let mut reader = BufReader::new(stream);
    let mut length = 0;
    for line in reader.by_ref().lines().map_while(Result::ok) {
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
    }
    reader.read_exact(&mut vec![0; length]).unwrap();
}

/// 送出一段回覆（`stop` 為真時含 `message_stop`），等 `hold` 後斷線。回傳結果與請求數。
async fn generate(stop: bool, hold: Duration) -> (anyhow::Result<Generation>, usize) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let count = Arc::new(AtomicUsize::new(0));
    let counter = count.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            counter.fetch_add(1, Ordering::SeqCst);
            read_request(&stream);
            let head = ["HTTP/1.1 200 OK", "content-type: text/event-stream", "content-length: 100000", ""];
            head.iter().for_each(|line| writeln!(stream, "{line}").unwrap());
            let mut events = vec![
                json!({"type": "message_start", "message": {"usage": {"input_tokens": 7, "output_tokens": 1}}}),
                json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "hello"}}),
                json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"}, "usage": {"output_tokens": 5}}),
            ];
            events.extend(stop.then(|| json!({"type": "message_stop"})));
            for event in events {
                let _ = writeln!(stream, "data: {event}");
                let _ = writeln!(stream);
            }
            std::thread::sleep(hold);
        }
    });
    let timeouts = ClientTimeouts { connect: Duration::from_secs(2), read: Duration::from_secs(20) };
    let model = AnthropicModel::with_timeouts(address, Some("test-key".into()), "test-model".into(), timeouts)
        .with_default_max_tokens(32_000)
        .with_retry_policy(RetryPolicy { max_retries: 2, base_delay: Duration::ZERO });
    let result = model.generate_with_events("hi", None, &mut |_| {}).await;
    (result, count.load(Ordering::SeqCst))
}

#[tokio::test]
async fn disconnect_after_message_stop_is_success() {
    let (result, requests) = generate(true, Duration::ZERO).await;
    assert_eq!(result.unwrap().text, "hello");
    assert_eq!(requests, 1);
}

#[tokio::test]
async fn does_not_wait_for_the_connection_to_close() {
    let start = Instant::now();
    let (result, _) = generate(true, Duration::from_secs(10)).await;
    assert_eq!(result.unwrap().text, "hello");
    assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());
}

#[tokio::test]
async fn disconnect_before_message_stop_is_an_error() {
    assert!(generate(false, Duration::ZERO).await.0.is_err());
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/anthropic/sse.rs`（2 處，用 Edit）

1. 舊：
```
    /// 讀完 SSE 本體並累積到 `acc`。
```
新：
```
    /// 讀取 SSE 本體並累積到 `acc`；收到 `message_stop` 就結束，不等連線關閉（D-244）。
```

2. 舊：
```
                acc.feed_line(&String::from_utf8_lossy(&line), sink)?;
            }
```
新：
```
                acc.feed_line(&String::from_utf8_lossy(&line), sink)?;
                if acc.saw_stop {
                    return Ok(());
                }
            }
```

## 步驟 3：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's{^- [*][*]v0.9.0、v0.10.0：端點送完回覆後直接關閉 TLS 連線時，ommd 不顯示回覆，只顯示讀取失敗（D-244，尚無修正版）。[*][*] }{- **v0.9.0、v0.10.0：端點送完回覆後直接關閉 TLS 連線時，ommd 不顯示回覆，只顯示讀取失敗（D-244）。** v0.11.0 起修正（尚未出版）。}' /home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd diff --stat docs/usage.md`，應為 2 行修改（1 新增、1 刪除）。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd status --short`（應為 2 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd commit -m 'D-244: 收到 message_stop 就完成，不等連線關閉（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-244-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-244-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit b8319e18df822284bd3f7c341440de7410cc8910
第 4 項原始輸出：
git status --short：無輸出
git show --stat HEAD：commit b8319e18df822284bd3f7c341440de7410cc8910 ... 3 files changed (85 insertions(+), 2 deletions(-))
測試：未跑測試

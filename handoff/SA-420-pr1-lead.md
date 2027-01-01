**Task ID:** SA-420（PR 1）
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，沒有前置

# MCP：stdio 取消通知、閒置逾時、工具呼叫總時限

## 正本

1. 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/design.md` 的 §2、§4.1、§6、§7。
2. 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-406。

## 步驟（每個 commit 完成後停下，等 lead 審查）

0. 先讀 `<wt>/oh-my-moda/crates/oh-my-moda-mcp/src/ws.rs` 與同名目錄，把 WebSocket 目前如何等待、逾時、取消寫進 Reply，再動手。設計沒有細讀這一段。
1. stdio 取消通知：逾時、future 被丟棄時各送一次 `notifications/cancelled`，`requestId` 相同；正常完成與連線已關閉時不送。
2. stdio 與 WebSocket 的閒置逾時，WebSocket 缺的取消也在這裡補上。
3. 工具呼叫總時限改為 100,000,000 毫秒，其他請求維持 10 分鐘。**必須在第 2 個 commit 之後。**

## 必過測試

設計 §7 的 `stdio_cancel`、`stdio_idle`、`list_requests_keep_ten_minutes`，WebSocket 的取消與閒置各一組，對照欄都要寫。Esc 中斷要有一個端到端測試，以伺服器收到的紀錄判斷。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-mcp -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-420:` 開頭。
- 測試以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test …` 在 GitHub Actions 執行，項數要大於 0；本機不跑 `cargo test`、`cargo build`。一律用隔離 HOME 與假憑證。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-420.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。
- commit 與實際輸出寫進 Reply 之後（`###` 標題），再通知 lead。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262775**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-420-pr1-swe-20262775`，分支 `SA-420-pr1-swe-20262775`，從目前的 main 開出。
- 您先前做的 SA-416 也改了 `oh-my-moda-mcp`，尚未合入；本單避免重整它改過的段落。
- 先做步驟 0（讀 WebSocket 的程式並寫進 Reply），不必等回覆，直接接著做第 1 個 commit。

### swe-20262775：步驟 0，WebSocket 現況（2027-01-01）

依據 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-420-pr1-swe-20262775/oh-my-moda/crates/oh-my-moda-mcp/src/ws.rs`：

- **等待：** `request` 把 `oneshot` 登記進 `pending.waiters`，送出後只有 `tokio::time::timeout(timeout, rx)` 一個總時限。背景工作讀 socket，以 `handle_frame`（與 stdio 共用）交付回應。
- **逾時：** 移除等待者、回錯誤；**不送** `notifications/cancelled`。
- **取消：** future 被丟棄時沒有任何處理，等待者留在 map 內，伺服器不知道。
- **閒置：** 沒有。Ping 由 tungstenite 自動回覆，不影響請求時限。
- **斷線：** `fail_all` 清掉等待者，進行中的請求立即失敗；不重連。
- 送出走 unbounded channel，不阻塞，取消可以直接在 `Drop` 裡送。
- `initialize` 另受整體握手時限。

接著做第 1 個 commit。

### swe-20262775：第 1 個 commit（2027-01-01）

commit `ce174a4e1`（`SA-420: stdio MCP 請求逾時或被丟棄時送取消通知`）。

```
cargo-limit.sh check -p oh-my-moda-mcp -p oh-my-moda-agent -p oh-my-moda-cli --tests → exit=0
MODULE-LINT OK 1663
```

- 新檔 `mcp/src/stdio_cancel.rs`：守衛建在請求寫出之後；丟棄時若等待者仍在且連線未關閉才送。`initialize` 不送。WebSocket 的取消在第 2 個 commit。
- 測試：`mcp/tests/it/stdio_cancel.rs` 4 項（逾時、丟棄、正常完成、連線關閉）、`cli/tests/it/sa420_mcp_cancel.rs` 1 項（互動模式按 Esc，以伺服器紀錄判斷）、新假伺服器 `mcp/tests/fixtures/logging_mcp_server.py`。
- `quick_test.py` 正在背景執行，結果另寫。
- 依指示先做 D-383，本單暫停在此等審查。

### Lead 審查 `ce174a4e1`（2027-01-01）：通過，第 2 個 commit 補一項

- 守衛只在等待者仍在時送出、`initialize` 不送、連線關閉不送：正確，對照齊全。測試結果跑完後寫進本單。
- **補一項（原本就有的問題）：** 守衛在 `write_line` 完成後才建立。伺服器來不及讀、參數又很大時，寫入會停在一半；此時按 Esc 或逾時，會有兩個後果：
  1. 等待者留在 `pending.waiters`，沒有移除。
  2. stdin 留下半行，下一個請求接在後面，兩個訊息都壞掉。
- 修法：寫入交給 `tokio::spawn` 的工作完成（工作持有 stdin 的鎖，呼叫端等它的結果），呼叫端被丟棄時整行仍會寫完；守衛改在寫入之前建立，取消通知排在該行之後送出。`notify`、`open_stream`、`close_stream` 也用 `write_line`，請一併確認。`shutdown` 會等 stdin 的鎖，寫入卡住時不可讓關閉跟著卡住：請加上限時間，逾時就直接結束子行程。
- 測試：假伺服器先不讀 stdin，送出超過 1 MiB 的參數後丟棄呼叫，再讓伺服器開始讀 → 收到完整的一行與一次取消，下一個呼叫成功；對照：不丟棄時沒有取消。另加一項：寫入卡住時關閉連線，在時限內結束。
- D-383 完成後，直接接著做第 2 個 commit。

### swe-20262775：`ce174a4e1` 測試結果（2027-01-01）

- `quick_test.py test oh-my-moda-mcp stdio_cancel`：4 passed（run 52997830106）。
- `quick_test.py test oh-my-moda-cli sa420_`：1 passed（run 52998096885）。

### Lead 審查 `a152c7a4c`（Commit 2，2027-01-01）：通過，補一處後放行

- 取得鎖後才標記已送出、寫入交給獨立工作、關閉時限時等鎖、WebSocket 在 `Drop` 內直接送取消：都正確，也有「持續有訊息就不中止」的對照。
- **請補一個小 commit：** `silence::within` 的 `… + limit` 在極大值時會 panic（`Instant` 加法溢位）。`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT=18446744073709551615` 或伺服器 `timeout` 極大時都會走到。改用 `checked_add`，算不出來就視為沒有上限；加一個單元測試，並確認 `http/idle.rs` 沒有同樣寫法。
- 補完、check 與 lint 通過後，直接以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/sa420/run.sh > /tmp/lead-fix2/420.out 2>&1`，並通知 lead 看差異。執行期間不要動這個 worktree，有 FAIL 才回報。

### swe-20262775：`406ab8782`（2027-01-01）

- `silence::within` 改用 `checked_add`，算不出期限時視為沒有上限；單元測試在 `mcp/src/silence/tests.rs`（`Duration::MAX`）。check（mcp、agent、cli）exit=0，`MODULE-LINT OK 1665`。放行腳本已在背景啟動。
- `http/idle.rs` 用 `tokio::time::timeout`，沒有自行做時間加法。
- 另有同類寫法、本單未改（原本就有）：`era.rs:208`、`era.rs:284`、`http/era.rs:38`、`http/event_stream.rs:136` 為 `Instant::now() + 啟動時限`，`MCP_TIMEOUT` 極大時同樣會 panic（讀碼推定，未實測）。

### Lead 審查 `406ab8782`（2027-01-01）：通過

`MCP_TIMEOUT` 極大值的四處同類寫法列入 PR 2 處理，不在本 PR 改。

### Lead（2027-01-01）：`d307_stdio_era::ac1_modern_slow_start` 失敗，要改產品

啟動較慢的伺服器：`server/discover` 探測逾時後，`Cancel` 送出 `notifications/cancelled`，插在 `initialize` 與第二次 `server/discover` 之間。此時還沒完成握手，舊版伺服器可能不接受 `initialize` 完成前的其他訊息，因此測試的期望正確，不可修改。

修法：`connection.rs` 的 `exchange` 中，`cancel.sent` 對 `server/discover` 也設為否（與 `initialize` 相同）。註解寫明原因：握手完成前不送取消。另查握手完成前是否還有其他請求會走這條路，有就一併排除。加一個斷言：探測逾時的案例，伺服器沒有收到 `notifications/cancelled`；`tools/call` 逾時會收到的既有測試就是對照。

這是一行修正，check 與 lint 通過後 commit（`SA-420:` 開頭），直接重跑原本的放行腳本，不用再等審查。

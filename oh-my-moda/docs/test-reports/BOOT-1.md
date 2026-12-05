# 測試報告：BOOT-1 ommd 接上模型（--print / --interactive 非 slash 輸入）

## 測試環境
- 分支：`BOOT-1-swe-1056`
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1-swe-1056`
- 基底：`d642243`（develop）
- 日期：2026-12-05

## Wire format 探測（Step 3，僅此一次）

對本機端點（`http://127.0.0.1:4000`）以 curl 各送一個最小請求，僅記錄狀態碼：

| 請求 | 狀態碼（model=`probe`） | 狀態碼（真實 model） |
|------|--------------------------|----------------------|
| `POST /v1/messages`（Anthropic Messages API） | 400 | 200 |
| `POST /v1/chat/completions`（OpenAI 相容） | 400 | 200 |

400 為 `model=probe` 不存在所致，兩種格式在伺服器端皆有路由；真實 model 下兩者皆 200。
**選擇：(a) Anthropic Messages API**（`POST {base}/v1/messages`，`x-api-key` + `anthropic-version: 2023-06-01`）。
400/400 無法單獨判定 → 以 200/200（真實 model）佐證兩者皆可用，擇 (a)。
探測未讀取、未記錄 token 與回應 body。

## fallback 鏈實作

- 端點：ommd settings `model.endpoint` → env `ANTHROPIC_BASE_URL` → `~/.claude/settings.json` `env.ANTHROPIC_BASE_URL` → 內建預設 `http://127.0.0.1:4000`（取代 `https://api.moda.ai/v1`）
- 認證：settings `model.api_key` → env `ANTHROPIC_AUTH_TOKEN` → env `ANTHROPIC_API_KEY` → `~/.claude/settings.json` `env.ANTHROPIC_AUTH_TOKEN` / `env.ANTHROPIC_API_KEY` → 既有 `MODA_API_KEY`（相容保留）
- 模型名：settings `model.name` → env `ANTHROPIC_MODEL` → `~/.claude/settings.json` `env.ANTHROPIC_MODEL` → `moda`

## AC 驗證（PM 將以已部署執行檔逐項實測；此處為開發端實測）

### AC-1 `ommd --print` 印出模型回答而非 echo
- 新測試 `boot1_model::print_outputs_model_answer`：mock Anthropic Messages API 回固定 text `2`；斷言 stdout 含 `2`、不含原 prompt。
- 手動 smoke（真實端點）：
  ```
  $ printf '' | timeout 30 ./target/debug/ommd --print "請只回答數字：1+1=?" </dev/null 2>&1 | head -100
  2
  ```
  exit=0。**✅ PASS**

### AC-2 `--interactive` 非 slash 輸入得到模型回答，`/exit` 正常結束
- 新測試 `boot1_model::interactive_prints_model_answer_and_exits`：stdin 餵 `請只回答數字：1+1=?\n/exit\n`，斷言 stdout 含 `2`、不含舊佔位字串 `Non-slash input`、exit 0。
- 手動 smoke（真實端點，piped stdin）：
  ```
  Starting interactive session. Type /help for available commands.
  Suggestions: ...
  > 2
  ...
  > Goodbye!
  ```
  第一個 `>` 後印出 `2`（模型回答），`/exit` 印 `Goodbye!`。**✅ PASS**

### AC-3 端點不可達：明確錯誤、exit ≠ 0、不 panic
- 新測試 `boot1_model::print_unreachable_endpoint_fails_cleanly`：`ANTHROPIC_BASE_URL=http://127.0.0.1:1`，斷言 exit ≠ 0、stderr 含 `ommd:` 與 `127.0.0.1`、不含 `panic`。
- 手動 smoke：
  ```
  $ ANTHROPIC_BASE_URL=http://127.0.0.1:1 timeout 30 ./target/debug/ommd --print "hello" </dev/null 2>&1 | head -20
  ommd: request to 127.0.0.1 failed: error sending request for url (http://127.0.0.1:1/v1/messages)
  ```
  exit=1；錯誤含端點 host、無 token、無 panic。**✅ PASS**

### AC-4 `cargo test --workspace` 全綠，新測試涵蓋 1–3（fake server）
- 新增 `crates/oh-my-moda-cli/tests/boot1_model.rs`（3 個測試，皆打本機 `std::net::TcpListener` mock，零真實網路）。
- 既有整合測試（`safe_mode`、`background_mode`、`session_id`、`session_no_persistence`、`worktree`）原本依賴 `--print` 的 echo 行為，已改為經 `tests/common/mod.rs` 的 `start_echo_mock()`（echo last user message）+ `with_mock_env()`（注入 `ANTHROPIC_BASE_URL`/`ANTHROPIC_AUTH_TOKEN`、隔離 `HOME`/`OMD_SESSIONS_DIR`）在假端點下運行。
- **✅ PASS（見下方總結）**

## 測試執行

### 指令
```
cd /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1-swe-1056/oh-my-moda && cargo test --workspace --no-fail-fast
```
### 結果
- `exit=0`；`grep "^test result" | awk ...` → **passed: 201, failed: 0**
- 新增測試：`print_outputs_model_answer ... ok`、`interactive_prints_model_answer_and_exits ... ok`、`print_unreachable_endpoint_fails_cleanly ... ok`（`cargo test -p oh-my-moda-cli --test boot1_model`：3 passed）

### 誠實揭露：一次性 flaky
首次完整跑 `cargo test --workspace`（無 `--no-fail-fast`）時，`oh-my-moda-agent` 之 `skills::tests::execute_skill_timeout` 失敗（該測試 script 內 `sleep 10`、`timeout_secs: 1`，斷言錯誤訊息含 "timed out"；當次錯誤訊息不符，0.00s 即返回，疑似負載下 spawn 即時失敗）。該模組與本次改動無關（未觸碰 `oh-my-moda-agent`）。後續連續 5 次單獨執行與一次完整 `--no-fail-fast` 全綠；該測試在本次改動前已存在。

## 未涵蓋 / 備註
- `stream()` 未實作（依交接單規格，不需實作）。
- 真實端點 smoke 僅供 smoke，斷言皆以 mock 測試為準。
- SA-056 session 持久化、`/exit`、EOF、slash 行為：未更動相關邏輯；session 相關整合測試（session_id / session_no_persistence）在 mock 下全綠。

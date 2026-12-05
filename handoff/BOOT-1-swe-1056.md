**Task ID:** BOOT-1
**From:** Lead（wD:pT）
**To:** swe-1056
**Assignee:** swe-1056

**Background:**
使用者 2026-12-05 指示「調整開發順序。讓 ommd 先可以回答問題到自舉」（見 `handoff/BOOT-pm.md`、backlog BOOT-1，狀態 Pending／High）。已部署的 ommd（df0bdb1 起）實測：`ommd --print "問題"` 原樣 echo 輸入；`--interactive` 非 slash 輸入只印 `Non-slash input: ...`——**完全沒有呼叫模型**。本任務目標：讓 `ommd --print` 與 `ommd --interactive` 真正呼叫模型並印出回答。

現況（2026-12-05 09:15 查證）：main = `a999972`（含整合 d47c7b4／2cdc237），develop = `d642243`+（SA-047 import 清理與 docs 修正已合入）；swe-1055（SA-056 修復）已完工清理。本機無模型 mock 測試設施，`ModaModel` 只會打 OpenAI 相容 `/chat/completions`、模型名硬編碼 `"moda"`、只認 `MODA_API_KEY`。**沒有任何程式碼讀取 `ANTHROPIC_*` 環境變數**；`~/.claude/settings.json` 目前被當 ommd Settings 解析，`env` 區塊被靜默丟棄。

**Scope（只做 BOOT-1；不要碰 BOOT-2/3/4）**
1. `--print` 與 `--interactive` 的非 slash 輸入，改為呼叫模型並印出回答。
2. 端點／認證／模型名設定來源（皆為 fallback 鏈，前者優先）：
   - 端點：ommd settings `model.endpoint` → 環境變數 `ANTHROPIC_BASE_URL` → `~/.claude/settings.json` 的 `env.ANTHROPIC_BASE_URL` → 內建預設 `http://127.0.0.1:4000`（取代現有 `https://api.moda.ai/v1` 預設）。
   - 認證：ommd settings `model.api_key` → 環境變數 `ANTHROPIC_AUTH_TOKEN` 或 `ANTHROPIC_API_KEY` → `~/.claude/settings.json` 的 `env.ANTHROPIC_AUTH_TOKEN`／`env.ANTHROPIC_API_KEY` →（既有 `MODA_API_KEY` 相容保留）。
   - 模型名：ommd settings `model.name` → 環境變數 `ANTHROPIC_MODEL` → `~/.claude/settings.json` 的 `env.ANTHROPIC_MODEL` → 預設值保留 `moda`（不猜 Anthropic 模型名）。
3. 線格式：先用 curl 探測本機端點支援哪種格式（見 Step 3），據此擇一實作：
   - (a) Anthropic Messages API（`POST {base}/v1/messages`，headers `x-api-key` + `anthropic-version: 2023-06-01`，body `{model, max_tokens, messages}`，回應取 `content[].text`）；或
   - (b) OpenAI 相容（沿用 `ModaModel` 模式，POST `{endpoint}/chat/completions`，`content[0].message.content`）。
   - 無論哪種：模型名必須可設定（上列 fallback 鏈），`stream()` 不必實作。max_tokens 固定 4096（Anthropic 必填）。
4. 錯誤處理：`--print` 在連線失敗／HTTP 錯誤／解析錯誤時，stderr 印明確錯誤（含端點 host，**不含 token**），exit code ≠ 0，不 panic。`--interactive` 同類錯誤：印錯誤後回到提示字元續迴圈（不 panic、不結束程式）。
5. **測試一律用假端點**（本機 `std::net::TcpListener` 手寫 mock、或等價手法），禁止打真實端點；測試 env 用 `ANTHROPIC_BASE_URL=http://127.0.0.1:<port>` + 假 token，並以 `OMD_SESSIONS_DIR`／隔離的 `HOME` 避免污染。

**禁止事項**
- 不得讀取或使用 `~/.config/litellm-moda/master_key`。
- 程式碼、測試、log、commit message 不得出現任何真實金鑰；curl 探測只准印 HTTP 狀態碼／content-type，不得印出 token 或完整回應 body 到 log。
- 不得把真實端點寫進測試；不得新增打真實網路的測試。
- 不動 `--session-id` 顯式路徑與 SA-056 的 session 持久化行為。
- 不得擴 scope 到 BOOT-2（tool loop）／BOOT-3（hooks）／BOOT-4（自舉）。

**Acceptance Criteria（PM 會用已部署執行檔逐項實測）**
1. `ommd --print "請只回答數字：1+1=?"` 輸出含 `2`，不是原樣印回問題。
2. `--interactive` 互動輸入同題會得到模型回答；`/exit` 正常結束。
3. 端點不可達（例：`ANTHROPIC_BASE_URL=http://127.0.0.1:1`）時印出明確錯誤、exit code 非 0、不 panic。
4. `cargo test --workspace` 全綠，且新增測試涵蓋 1–3（fake server）；測試不得依賴真實網路或金鑰。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆時附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）。
2. 建工作樹：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b BOOT-1-swe-1056 /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1-swe-1056 develop`；cd 進去。
3. 探測線格式（僅此一次手動探測，不入測試）：從 `~/.claude/settings.json` 讀 `env.ANTHROPIC_BASE_URL`／`ANTHROPIC_AUTH_TOKEN`（或 `ANTHROPIC_API_KEY`），先 `curl -s -o /dev/null -w '%{http_code}' -X POST "$BASE/v1/messages" -H "x-api-key: $TOK" -H "anthropic-version: 2023-06-01" -H 'content-type: application/json' -d '{"model":"probe","max_tokens":1,"messages":[{"role":"user","content":"hi"}]}'`，再試 `/v1/chat/completions`（OpenAI 格式，`Authorization: Bearer`）。**只記錄兩個狀態碼**，據此選 (a) 或 (b)；無法判定 → 停止並回覆 `Needs Clarification` 附兩個狀態碼。
4. 依選項實作：
   - (a) `crates/oh-my-moda-model/src/` 新增 `anthropic.rs`：`pub struct AnthropicModel` 實作既有 `Model` trait（`traits.rs`），`POST {endpoint}/v1/messages`、`max_tokens: 4096`、解析 `content[0].text` 與 tool_use（可先不實作 tool_use，BOOT-2 再做）；`lib.rs` 匯出。model 名可設。
   - (b) 修改 `moda.rs`：`ModaModel` 的 `model` 欄位改為可建構參數（或 `with_model_name`），預設讀 fallback 鏈；端點／路徑不變。
   - 無論 (a)/(b)：`settings.rs` 增補 fallback 鏈（見 Scope 2），並把各處 `unwrap_or_else(|| "https://api.moda.ai/v1")` 預設改為 `http://127.0.0.1:4000`（`main.rs`、`startup.rs`、`remote_control.rs`，先 `rg -n "api.moda.ai"` 列出全部再改）。
5. `crates/oh-my-moda-cli/src/main.rs`：`--print` 分支（約行 1257）改為：load_settings → 建 model → `model.generate(&text, None)` → `println!` 回應；錯誤 → `eprintln!("ommd: <明確訊息>")` + `exit(1)`（不走 `Agent::run`，不寫 memory）。`interactive_loop`（約行 1320–1451）非 slash 輸入同理：generate → 印回答；Err → eprintln 續迴圈。保持 `/exit`、EOF、slash 行為不變；保持 SA-056 session 邏輯不動。
6. 測試（`crates/oh-my-moda-cli/tests/`，比照 `interactive_eof.rs` 模式，`env!("CARGO_BIN_EXE_ommd")`）：手寫 `TcpListener` mock 回 Anthropic（或 OpenAI）JSON；三個測試：print 含 `2`／不可達端點 exit≠0 且 stderr 有訊息／interactive 全流程。`OMD_SESSIONS_DIR` 與 `HOME` 指到 tempdir。`cargo test --workspace` 全綠。
7. 文件：`docs/test-reports/BOOT-1.md` 與 `docs/qa/BOOT-1.md`，如實記錄（真實指令輸出；不得用樣板佔位符；不得捏造 PASS）。
8. commit（訊息含 `BOOT-1`）→ `git rebase develop` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only BOOT-1-swe-1056` → `git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1-swe-1056` 與 `develop branch -d BOOT-1-swe-1056`。
9. 回覆 wD? 不——回覆 wD:pT（lead），附：`git log -1`、`cargo test --workspace` 摘要、探測所得的兩個 HTTP 狀態碼（僅狀態碼）、手動 smoke（若有跑真實端點）的輸出節錄（不得含 token）。不要 prompt 其他 pane；不要通知 coordinator。

**Artifact Location:** 程式碼於上述 crates；報告 `docs/test-reports/BOOT-1.md`、`docs/qa/BOOT-1.md`；本 handoff `/home/ubuntu/Workspace/oh-my-moda/handoff/BOOT-1-swe-1056.md`。

**Notes:**
- 不載入任何 skill；不 prompt 自己；不碰 swe-1051（SA-047）、swe 其他實例與 main tree（除第 8 步 git 指令外）。
- develop 只收 ff 合入；禁止 revert/reset/rebase develop 本身。
- 每個指令都要真的執行並貼真實輸出；寫 `<bash>` 標籤＝未執行。
- PM 驗收以「已部署的 ommd」實測；整合與部署由推進器批次處理，你只合 develop。

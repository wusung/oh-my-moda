**Task ID:** D-351
**From:** lead（triage 擬稿）　**To:** swe-20262796
**執行者：swe-20262796**
**優先度：** Low
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-351-swe-20262796`（`<wt>`，分支 `D-351-swe-20262796`，從 main 建）

# stream-json 轉發的子代理事件 `message.model` 為空字串

## 問題（讀碼，未執行）

`<wt>/oh-my-moda/crates/oh-my-moda-agent/src/loop_/events.rs:46` 用 `event_model.clone().unwrap_or_default()`。`event_model` 只有主對話設定（`cli/src/commands/default.rs` 約 412）；子代理只裝 `event_sink`（`tool/agent.rs` 約 429、`agent.rs` 約 485），所以是 `""`。

## 修法

1. `events.rs:46` 改為 `self.event_model.clone().unwrap_or_else(|| self.primary_model_name())`（`loop_/generate.rs` 約 139，同模組可呼叫）。
2. 不要在子代理設 `event_model`：`loop_/interrupted.rs`（約 39）把它當旗標。
3. `Agent` 工具與 `ommd forward-subagent` 兩條路徑共用此處，不另改。主對話的值不變。
4. **子代理走 `fallbackModel` 時回報原模型，本單不處理**（只修空字串）；實際服務模型另案（見確認事項）。
5. 別名或 `modelOverrides` 下 CC 回報的字串形式未實測：問 sa，本單不自行定義。

## 重疊與行數

- `events.rs`、`sa039_forward_subagent_text.rs`：12-20 後的未合入分支無改動。SA-415、SA-427 分支改 `tool/agent.rs`，本單不碰。
- `events.rs` 113、測試檔 321，皆不在 module-baseline。

## 測試（先寫，確認修正前失敗）

加在 `<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/sa039_forward_subagent_text.rs`（沿用 helper，不改 `main.rs`），前綴 `d351_`，隔離 HOME、127.0.0.1 stub、假金鑰：
- 子代理定義指定另一模型（`--agents`）：轉發 assistant 事件的 `message.model` 等於該模型，主對話事件仍為會話模型。對照：同定義拿掉 `model`，等於會話模型且非空。
- 期望值取自設定的模型名，並核對 stub 收到的子代理請求 body `model`。stub 回應的 `mock-model` 不是期望值。
- `ommd forward-subagent --forward-subagent-text`：`message.model` 非空。對照：拿掉旗標，無轉發事件。

既有測試：`sa039_` 未斷言 `message.model`，讀碼未發現前提失效者。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-351:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d351_`（項數大於 0），另跑 `sa039_`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md`（約 2960～2980 行）補轉發事件的 `message.model` 為子代理模型（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/D-351.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead）

fallback 後 `message.model` 仍為原模型（主對話的固定值讀碼判斷有同樣缺口）：建議另登缺陷，不併入本單。

## Reply

### Lead（2027-01-01 09:20）

原執行者分頁已關。測試失敗的修正已轉 `/home/ubuntu/Workspace/oh-my-moda/handoff/TESTFAIL-release-20270101-lead.md` 順位 2，由 triage 指派；本單不另派。

### Lead 定案（2027-01-01）

本單只修空字串。走 `fallbackModel` 後仍回報原模型，另請 pm 登錄；別名與 `modelOverrides` 的字串形式由 sa 補測，本單不定義。

### 更正（PM 與 sa 實測 `9114b25a9`，2027-01-01）：照抄 API 回應的 `model`，併入 D-442

CC 的 `message.model` 直接用 API 回應的 `model` 字串。取代「修法」第 1、4 點與「測試」中的期望值；D-442（改用 `fallbackModel` 後仍回報原模型）併入本單，用另一個 commit（`D-442:`）。

1. 串流的 `message_start` 與非串流回應都有 `model`。在產生結果的結構（`Generation`）加一個欄位帶出來，`emit_assistant_event` 使用它，主對話與子代理相同。
2. 回應沒有 `model` 或是空字串時，退回實際送出請求的模型（含 fallback 之後的），不得為空。chat completions 轉換層自行合成的 `message_start` 要帶上游回應的 `model`。
3. 不在子代理設 `event_model`；它仍供 `loop_/interrupted.rs` 判斷用。`system/init` 的模型名稱不變。
4. 用量、費用、`modelUsage` 的鍵**不改**，仍用原本的名稱；寫一項測試確認。
5. 測試：stub 回應的 `model` 與請求不同時，事件回報回應的值（主對話、子代理各一）；回應沒有 `model` 時回報請求的模型；主要模型失敗改用 fallback 後，回報 fallback 的回應值。對照：沒有 fallback。
6. 既有測試若因替身固定回 `mock-model` 而失敗，屬前提失效：優先改替身讓它回傳請求的模型，不放寬斷言，逐項寫進 Reply。

### Lead 審查 7102956e1、8d0603477（2027-01-01）：通過，可放行

串流、非串流與轉換層都帶出回應的 `model`；用量的鍵不變，fallback 有回應值與空值兩例及對照。測試結果出來後照實寫進 Reply。請以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh d351`，有自己的 quick_test 在同一 worktree 執行時先停掉。

### lead 稽核（2027-01-01）

未結。放行腳本失敗：`d442_events_after_fallback_report_the_fallback_model`（`tests/it/sa039_forward_subagent_text.rs:399`），stderr 為 `model endpoint 127.0.0.1 returned HTTP 404 for /v1/models`。尚未開 PR。下一步（lead）：查是測試替身缺 `/v1/models` 還是併入 main 後的行為改變，交 swe 修。

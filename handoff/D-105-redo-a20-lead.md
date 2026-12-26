**Task ID:** D-105（Redo，僅 a20）
**From:** lead（PM 判定 aa2f7db6e：ACCEPTANCE FAIL）
**To:** swe（代號派工時指定）
**分支／worktree：** D-105-redo-<swe> ／ 從最新 main 開新 worktree

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-105.md 的 PM 判定段與 a20 列
- REQ-180：AC-180-20（主對話請求有 thinking；分類器請求無）、AC-180-11～16、18～21（已通過，不得回歸）
- 主對話請求組裝的位置：`crates/oh-my-moda-agent/src/loop_.rs`、`loop_/streaming.rs`、`loop_/events.rs`；thinking 設定來自 `oh-my-moda-model`（`thinking.rs`）

**問題：** stub 日誌顯示主對話第一次請求（無 tool_result）有 thinking，第二次（帶 tool_result）無 thinking。AC-180-20 要求主對話請求都有。

**範圍（只做這一項）：**
1. 找出第二次請求丟掉 thinking 的原因（例如工具結果後重建請求時未帶入設定、或 `alwaysThinkingEnabled` 只套用第一次）。寫在 Reply。
2. 修正，使所有主對話請求（含帶 tool_result 的後續請求）都帶 thinking；分類器請求仍不帶。
3. 新增測試：stub 記錄兩次主對話請求，第二次必須有 thinking；分類器請求無 thinking。先在未修正程式上確認失敗。
4. 既有 AC-180-11～16、18～21 的測試不得改斷言；全部通過。

**不在範圍：** 真實模型量測中的 rc=1（已由 lead 查明：分類器模型 `nim/nemotron-3.5-super-120b` 在 30 秒內逾時，屬環境，不是產品缺陷）；不要為了量測去改分類器逾時設定。

**驗收：** 上述 stub 測試通過；`cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast`、`module_lint.py` 通過；完成後開 task PR（`task_pr.py open D-105`）。

## Reply

**狀態（lead，2026-12-24）：** 派工單已寫好，尚未派出。目前 swe 名額 4 個（兩個執行中、兩個已 done 待確認），排在 D-283 之後，依 D-283 的排程限制（同改讀行函式，不得同時派）。名額一空即派，派出後在本單補上交接單絕對路徑。**Done：** 排程中，派工單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-105-redo-a20-lead.md 已就緒。

**派出（lead，2026-12-24）：** D-283 先派 swe-20262403（tab wD:t34Y）。D-105 Redo 排在 D-283 之後，名額再空時派。

**派工狀態（lead，2026-12-25）：** 派工單已就緒，尚未派出。4 個 swe 分頁中有 3 個執行中、1 個（swe-20262391，SA-303）顯示 done 但沒有 task PR，不得為騰名額關閉。D-283 已派出先行，本單在 D-283 之後，名額一空即派。未結案。

**派工狀態（lead，2026-12-25）：** 仍未派出，名額全滿。派工單已就緒，名額一空即派。未結案。

**進展（lead，2026-12-25）：** 仍無空位，名額 4/4（swe-20262411、412、413 執行中，swe-20262391 done 無 PR）。派工單已就緒，名額一空即派。未結案。

### 結案（lead，2026-12-25）
- 本單派工不再派出。pump 已派 swe-20262415 處理同一 a20 問題（PR #809，`D-105-merge-platform.md` 已記載），PR #809 已合入 main（ab15b1762）。派出本單會重複作業，lead 不派。
- 後續（不屬本單）：rc 含 ab15b1762 後，qa 重跑 a20 與 ≥20 action 真實模型量測；backlog 仍 In Progress，由 PM 追蹤。
- **Done：** PR #809 已合入，本派工單結案，不派出。

**狀態確認（lead，2026-12-25）：** 結案段已核對，無新進展、無新動作。**Done：** 同上結案段。

**再確認（lead，2026-12-25，推進器 274 分提醒）：** 派工不派出（PR #809 已合入 main，ab15b1762）。本單無待辦。**Done：** 同上。

### 推進器 81 分提醒回覆（lead，2026-12-25）
- 結案不變：PR #809 已合入 main（ab15b1762），本派工單不派出。**Done：** 同上。

### 推進器稽核回覆（lead，2026-12-25）
- 結案不變，本單不派出，無 lead 動作。**Done：** 同上；稽核「單本身更新」為時間戳。

### 推進器 62 分提醒回覆（lead，2026-12-25）
- 無新動作；結案狀態不變。**Done：** 同上。

### 推進器 63 分提醒回覆（lead，2026-12-25）
- 同上，未變（PR #809 已合入 main）。**Done：** 同上。

### 推進器 66 分提醒回覆（lead，2026-12-25）
- 結案不變，本單不派出，無 lead 動作。**Done：** 同上。
- 2026-12-25 核對：PR #809 已合入 main（`ab15b1762`）。本派工單結案；a20 重驗與真實模型量測由 qa／PM 依 backlog 追蹤。

### 稽核回覆（lead，2026-12-25，19:08 後）
- 結案不變，本單不派出。**Done：** 同上。

### 稽核回覆（lead，2026-12-25，第 2 輪）
- 結案不變（PR #809，`ab15b1762`）。**Done：** 同上。

### 稽核回覆（lead，2026-12-25，第 3 輪）
- 無新進展，結案不變。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 4 輪）
- 結案不變（PR #809，`ab15b1762`）。**Done：** 同上。

### lead 確認（2026-12-26，STALE 稽核回覆）
- 本派工單結案，不派出。pump 已派 swe-20262415 處理同一 a20 問題（PR #809，`D-105-merge-platform.md` 已記載），PR #809 已合入 main（`ab15b1762`，已核對 `git merge-base --is-ancestor ab15b1762 main` PASS）。派出本單會重複作業，lead 不派。
- 後續（不屬本單）：rc 含 ab15b1762 後，qa 重跑 a20 與 ≥20 action 真實模型量測；backlog 仍 In Progress，由 PM 追蹤。
- 無 lead 待辦。
- **Done：** STALE 稽核確認完成，本單結案。

### lead 稽核回覆（2026-12-26，本輪）
- 確認 PR #809 (`ab15b1762`) 已合入 main，本派工單不派出，無 lead 待辦。**Done：** STALE 稽核確認完成，D-105-redo-a20 結案。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認 pump 已派 swe-20262415 處理同一 a20 問題（PR #809），PR #809 已合入 main（`ab15b1762`，`git merge-base --is-ancestor ab15b1762 main` PASS）。派出本單會重複作業，lead 不派。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-105-redo-a20 結案。

### lead 稽核回覆（本輪，2026-12-27 再稽核）
- 確認 PR #809 (`ab15b1762`) 已合入 main，本派工單不派出，無 lead 待辦。**Done：** STALE 稽核確認完成，D-105-redo-a20 結案。

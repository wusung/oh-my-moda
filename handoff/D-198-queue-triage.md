**Task ID:** D-198（REQ-308 FR-308-10、FR-308-11；AC-308-11、AC-308-12）
**來源：** 驗收實測 D-198（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-198.md`）：#11 FAIL（工具執行期間排入的 m1、m2 另起一回合，完成摘要 2 列）；#12 FAIL（`/compact` 為 Unknown command，m1、m3 各自獨立請求）；其餘 PASS；#15 SKIP
**Triage 日期：** 2026-12-26
**Backlog 狀態：** D-198 為 Deployed（Highest）。本次為部署後的功能缺陷。

## 判定

**需修，兩項。** 分類：實作缺陷。

### 缺陷 A：工具期間排入的訊息未隨工具結果送出（#11、#12 的 m1、m3）

根因（程式碼讀取，未實跑）：
- 佇列只在回合結束後由 CLI 取出：`crates/oh-my-moda-cli/src/interactive.rs:229` 與 `:400`（`earlier.into_iter().chain([input])`）是回合開始時把 `earlier` 一併交給 `handle_input_line`，回合中途沒有取出點。
- Agent 迴圈 `crates/oh-my-moda-agent/src/loop_.rs`（工具結果組裝約 `:223-235`）沒有讀取佇列的介面。`loop_/user_messages.rs` 的 `start_user_turn` 只在回合開頭消化 `earlier_prompts`。
- 因此工具結果送出後，排隊訊息成為新回合，完成摘要印兩列（QA #11 的觀察）。

修正方向：
- 在 AgenticLoop 工具結果組裝完成、下一次模型請求之前，取出排隊中的一般訊息，與工具結果放入同一則 user 請求（REQ-308 FR-308-10）。
- 取出的訊息需同時寫入會話紀錄與畫面（與 `echo_queued` 一致），且該回合仍只印一列完成摘要。
- `/` 開頭的斜線命令不在此路徑處理，維持回合結束後執行（FR-308-11）。

### 缺陷 B：`/compact` 為未知命令（#12）

根因：`crates/oh-my-moda-agent/src/tool/skill/cli_commands.rs:9` 把 `compact` 列為 CLI 命令名稱，但互動模式的斜線命令分派沒有對應處理（`compact` 在 `history/compaction.rs` 有實作，未接上互動分派）。

修正方向：互動模式 `/compact` 接到既有壓縮實作；回合中排入的 `/compact` 在回合結束後執行（AC-308-12）。對標 Claude Code：`/compact` 為互動內建命令。

## 不改

- #14（--resume 後歷史順序）目前因 #11 的歷史已含 m1、m2 而通過；修正後需重驗。
- #15 SKIP 維持，非串流路徑不含佇列，不以 PASS 代替。

## 驗證（swe 必做，貼實跑輸出）

1. 測試：工具執行期間排入 m1、m2 → 工具結束後的下一個請求同時含 tool_result、m1、m2；完成摘要一列。
2. 測試：排入 m1、`/compact`、m3 → m1、m3 隨工具結果送出；`/compact` 在回合結束後執行。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 D-198 #11、#12、#14。

## 派工

- verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-198-verify-fail.md`（重驗段，`**分類：** 實作缺陷`）。推進器依 verify-fail 規則開 dev-N，在 D-198 原分支修。
- Highest 優先，swe 名額滿時排在最前。
- PM：D-198 狀態改回 In Progress 或登錄新 defect。

## Reply

- 決定：需修，兩項實作缺陷；修正方向如上。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-198-verify-fail.md`（重驗段）。
- 未實跑：本次未執行 cargo 或驗收腳本；根因為程式碼讀取。

**Task ID:** D-195（AC-207-16 #3；FR-207-15）
**來源：** 驗收實測 D-195（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-195.md`）：#1～2、4～7 PASS；#3 FAIL（`/resume done` 回 `Unknown command: /resume`，上分隔線未變為 ` done ─`）
**Triage 日期：** 2026-12-26

## 判定

**需修。** 分類：實作缺陷。

## 根因（程式碼讀取，未實跑）

- `crates/oh-my-moda-cli/src/interactive/session_switch.rs:53` 的分派只認 `("/resume", "")`（無參數）。帶參數的 `/resume done` 落到 `_ => return false`，之後被判為未知命令。
- 分隔線名稱的更新流程本身（`/clear` 已正確）不在此處；修正後需確認 `/resume <名稱>` 成功時分隔線更新。

## 修正方向

- 接受 `/resume <名稱或識別>`，與 Claude Code 行為一致（CC 2.1.357 實測結果見 REQ-207 變更紀錄）。
- 找不到對應會話時：輸出說明並維持原會話，不回報未知命令。
- 會話切換後上分隔線右端更新為該會話名稱；FR-207-15 其他條文不變。
- 語意細節（名稱比對、找不到的文字）若與 REQ-207 不符，由 PM 裁決，swe 在 Reply 列出疑點。

## 驗證（swe 必做，貼實跑輸出）

1. 測試：`/resume <名稱>` 切換成功後分隔線為 ` <名稱> ─`；找不到時不回未知命令。
2. 既有 `/resume`（無參數）行為不變。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 D-195 #3。

## 派工

- verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-195-verify-fail.md`（`**分類：** 實作缺陷`）。推進器依 verify-fail 規則開 dev-N，在 D-195 原分支修。
- swe 名額滿時排隊。
- PM：D-195 狀態改回 In Progress 或登錄新 defect。

## Reply

- 決定：需修，實作缺陷。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-195-verify-fail.md`。
- 未實跑：本次未執行 cargo 或驗收腳本。

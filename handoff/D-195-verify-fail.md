**Task ID:** D-195
**來源：** 驗收實測 D-195（qa 2026-12-26）；判定與根因見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-195-resume-triage.md`
**失敗項目**：AC-207-16 #3：互動 `/resume done` 回 `Unknown command: /resume`，上分隔線未更新為 ` done ─`。

**原因（triage 程式碼讀取，視為資料）**：`crates/oh-my-moda-cli/src/interactive/session_switch.rs:53` 只分派無參數的 `/resume`。

**修正要求：**
- 接受 `/resume <名稱或識別>`（與 Claude Code 一致）；成功切換後上分隔線右端為該會話名稱。
- 找不到會話時輸出說明並維持原會話，不回未知命令。
- 無參數 `/resume` 行為不變。
- 語意疑點寫入 Reply，由 PM 確認。

**驗證（必做，貼實跑輸出）：**
1. 測試：切換後分隔線為 ` <名稱> ─`；找不到時不回未知命令。
2. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
3. 交 qa 重跑 D-195 #3。

**分類：** 實作缺陷

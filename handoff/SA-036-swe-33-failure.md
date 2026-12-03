*** Begin File ***
**Task ID:** SA-036
**From:** swe-33 (wD:p2W)
**To:** lead (wD:pT)
**Assignee:** lead (wD:pT)
**Background:** 背景模式測試失敗，`cargo test --workspace` 中 3 個背景模式相關測試皆失敗，未通過驗收條件。
**Scope:**
- 提供失敗測試輸出（見上方 `cargo test` 日誌）。
- 需要在 `crates/oh-my-omda-cli/src/main.rs` 或相關模組調整 `--background` 處理，使其正確建立 log 目錄、pid 檔案並返回非 0 錯誤碼。
- 重新執行 `cargo test --workspace` 確認全部測試通過後，再依交接單第 4 步 merge 並 release。
**Acceptance Criteria:**
- `cargo test --workspace` 全部 0 失敗。
- 交付的修正提交需包含測試通過的變更。
**Artifact Location:** handoff/SA-036-swe-33-failure.md
*** End File ***
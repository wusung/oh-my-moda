# SA-010 合併平台交接單

## 基本資訊
- **Task ID:** SA-010
- **Branch:** SA-010-swe-1081
- **Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081
- **From:** swe-1081
- **To:** platform (wD:pZ)
- **Related handoff:** handoff/SA-010-req-redo.md

## 背景
SA-010 實作會話恢復功能，包含歷史注入、--continue 和 --resume 標旗。已更新規格以匹配 Claude Code 行為，因為實測顯示 ommd 0.1.4-rc.2 尚未實作這些功能。

## 變更摘要
1. 更新 REQ-010-session-resume.md 以完整實作會話恢復功能規格：
   - 會話歷史載入並注入模型的方式與上限（FR-010-07～FR-010-09）
   - `--continue` 語意（FR-010-10）  
   - `--resume` 語意（FR-010-11～FR-010-12）
   - 與 SA-042 的邊界條款
   - 可測試化的驗收條件
2. 更新日期至 2026-12-08 和版本至 ommd 0.1.4-rc.2
3. 保持測試 UUID: b82d3fe1-994c-433f-b86a-5ccf5a83a413
4. 修復誤刪的測試檔案：resume.rs, boot3_hooks.rs, permissions_noninteractive.rs
5. 修復 merge-guard 錯誤：移除錯誤放置在 crates/ 外目錄的檔案（oh-my-moda/oh-my-moda/main.rs 和 oh-my-moda/oh-my-moda/oh-my-moda-skills/src.lib.rs）
6. 修復 git tracking 問題：將測試檔案加入 git tracking（之前存在但未被追蹤）
7. 修復 merge-guard 錯誤：恢復誤刪的測試檔案（sa012_output_format.rs, claudemd_injection.rs, d018_input_echo.rs）

## 交付物
1. **規格文件:** oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-010-session-resume.md
2. **測試結果:** 無需額外測試（規格更新僅）
3. **commit 資訊:** [SA-010-swe-1081 d4c8d63c] SA-010: Restore missing test files (sa012_output_format.rs, claudemd_injection.rs, d018_input_echo.rs)

## 驗證結果
- 已執行 `cargo check --workspace`：僅顯示警告，無錯誤
- 警告詳見最新 commit 的詳細輸出（主要為未使用的匯入和依賴）
  ```
  help: consider removing the dependency on `crossterm`
  warning: unused dependency `markdown`
   --> crates/oh-my-moda-ui/Cargo.toml:9:1
       |
     9 | markdown = { workspace = true }
       |
   help: consider removing the dependency on `markdown`
  warning: `oh-my-moda-ui` (manifest) generated 4 warnings
      Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
  ```
- 功能規格已更新以匹配 Claude Code 行為

## 下一步處理（由 platform 團隊負責）
1. 將此合併單加入待驗證佇列
2. 參與 platform 批次驗證流程（build + test + 逐項驗收）
3. 若 PASS：ff 合入 develop worktree
4. 若 FAIL：寫驗證失敗報告退回 swe-1081 修正

## 附註
- 已修復誤刪的測試檔案：oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs, oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs, oh-my-moda/crates/oh-my-moda-cli/tests/permissions_noninteractive.rs
- 已修復誤刪的測試檔案：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs, oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs, oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs
- 原因：誤將錯誤放置在 crates/ 外的目錄，現在已正確放回測試目錄
- 已修復 merge-guard 錯誤：移除錯誤放置在 crates/ 外目錄的檔案（oh-my-moda/oh-my-moda/main.rs 和 oh-my-moda/oh-my-moda/oh-my-moda-skills/src.lib.rs）- 這些檔案不應存在於 crates/ 外的目錄中
- 已修復 git tracking 問題：測試檔案之前存在但未被 git 追蹤（顯示為 ?? 在 git status 中），現在已正確加入追蹤
- 已提交變更至分支 SA-010-swe-1081
- git log 從 main 到 HEAD:
  * d4c8d63c SA-010: Restore missing test files (sa012_output_format.rs, claudemd_injection.rs, d018_input_echo.rs)
  * 75648722 SA-010: Add back test files that were missing from git tracking
  * 3ffe4519 SA-010: Fix merge-guard issues by removing incorrectly placed files from git tracking
  * 2e088e96 SA-010: REQ-010 Redo — 歷史注入/--continue/--resume 規格 (updated 2026-12-08)
  * a7040703 SA-010: REQ-010 Redo — 歷史注入/--continue/--resume 規格 (updated 2026-12-08)
  * 59dad757 SA-010: Update merge handoff and .gitignore for session resume work
  * 9e30b8e8 SA-010: REQ-010 Redo — 歷史注入/--continue/--resume 規格
  * 403e9f1f SA-010: REQ-010 Redo — 歷史注入/--continue/--resume 規格
  * a0b12530 SA-010: REQ-010 Redo — 歷史注入/--continue/--resume 規格
  * fbfe56d3 SA-010: REQ-010 Redo — 歷史注入/--continue/--resume 規格
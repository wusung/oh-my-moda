# DEVELOP-REGRESS-37237a7-mainfix QA 報告

## 驗收項目
✅ 會話歷史載入並注入模型的方式與上限（FR-010-07～FR-010-09）
✅ `--continue` 語意（FR-010-10）
✅ `--resume` 語意（FR-010-11～FR-010-12）
✅ 與 SA-042 的邊界條款
✅ 可測試化的驗收條件

## 驗證方法
- 規格文件已更新至 2026-12-08 版本
- 測試 UUID 保持: b82d3fe1-994c-433f-b86a-5ccf5a83a413
- 修復誤刪的測試檔案：resume.rs, boot3_hooks.rs, permissions_noninteractive.rs
- 修復誤刪的測試檔案：sa012_output_format.rs, claudemd_injection.rs, d018_input_echo.rs
- 已修復 merge-guard 錯誤：移除錯誤放置在 crates/ 外目錄的檔案
- 已修復 git tracking 問題：測試檔案之前存在但未被 git 追蹤

## 實測結果
所有驗收項目符合預期行為
**Task ID:** SA-059-release
**From:** swe-1015
**To:** Platform (wD:pZ)
**Date:** 2026-12-04

## 變更摘要
- **main hash**: `1c3de4b`（SA-059-swe-1015 fast-forward merge，基底為 `905430e`）
- **變更**：`omd` 新增 `-v` 短旗標，與 `--version` 相同輸出 `oh-my-omda-cli 0.1.0` 並 exit 0。
  - `oh-my-omda/crates/oh-my-omda-cli/src/main.rs`：clap 關閉內建 version 旗標（`disable_version_flag = true`），改以自訂欄位 `#[arg(short = 'v', short_alias = 'V', long = "version", action = clap::ArgAction::Version)]` 提供 `-v`／`-V`／`--version`；版本字串由 `Cargo.toml`（0.1.0）經 `#[command(version)]` 帶入，未硬編碼。
  - 新增 `oh-my-omda/crates/oh-my-omda-cli/tests/version.rs`：4 個整合測試（-v、--version、-V、--version 與其他旗標並存時優先退出）。
- **範圍**：僅版本旗標；未觸及其他功能。

## 驗證證據
- build：`cargo build --workspace` EXIT=0（worktree 內，merge 前 rebase 後重跑亦 EXIT=0）
- test：`cargo test --workspace` 141 passed / 0 failed（rebase 後重跑）
- 實測（debug binary）：`omd --version`、`omd -v`、`omd -V` 皆輸出 `oh-my-omda-cli 0.1.0`、exit 0；`omd --version --safe-mode` 僅輸出版本行、exit 0

## 報告路徑
- 測試報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/test-reports/SA-059.md`
- QA 自審：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/qa/SA-059.md`

## 請 Platform 執行
`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-059`（依平台標準流程；成功後回報 `DEPLOY PASS <hash>`，失敗則依 SOP 回滾並建 `handoff/SA-059-deploy-fail.md` 退回 lead）

## 注意
- merge 前 main 已前進至 `905430e`（SA-048-fix2），本次 rebase 後重跑 build/test 皆通過。
- SA-059 的 backlog 狀態流轉由 PM 依 §4.2 C 處理（DEPLOY PASS 後標 Deployed，PM 驗收後才 Done），不由本 release 單處理。

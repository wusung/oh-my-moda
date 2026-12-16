**Task ID:** SA-089
**PR:** #218 https://github.com/wusung/oh-my-moda/pull/218
**分支：** SA-089-swe-20261509
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261509
**Head：** 4439bdacd063af8576947ff761f9707d72b29886
**標題：** SA-089 Purge command
**開立：** task_pr.py 2026-12-16 20:52:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

修正 SA-089 task PR #218 與 main 的合併衝突，重推 `ommd purge [path]` 子命令（REQ-069），不另開新 PR。

## 執行環境

- Task ID：SA-089
- 分支：SA-089-swe-20261509
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261509
- 派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-swe-20261512.md
- 退回單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-verify-fail.md（原因：衝突，分類：實作缺陷）
- PR 紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-merge-platform.md

## 本次修正與原因

推進器將 SA-089 PR #218 退回：head 與 main 衝突，GitHub 無法合併。依退回單建議，在 worktree 以 `git merge main` 併入 main（不 rebase，不 force），僅 `args.rs` 產生內容衝突：分支在 `Commands` 列舉新增 `Purge(PurgeArgs)`，main 在同一區塊新增 `import`（REQ-068），以 Edit 工具保留兩者並存；`app.rs` 與 `commands/mod.rs` 自動合併，未衝突。本機先驗證再提交，修正與筆記同一個提交 `4439bdac`。

## 本機驗證結果

- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：`oh-my-moda-cli` bin 測試 58 通過、1 失敗；失敗為 `commands::import::tests::build_plan_codex_extracts_model_from_toml`，係 main 併入之 import 功能（REQ-068）預先存在的測試缺陷（比較兩個獨立 TempDir 路徑），非 SA-089 purge 程式碼，依「只修本任務的問題」範圍規則未修；purge 5 組 AC-069-01~05 測試通過。CI 仍為最終判定。

## git log --oneline main..HEAD

4439bdac SA-089: 合併 main 並解決衝突，重推 purge 子命令 PR（#218）
670c374c SA-089: 實作 ommd purge [path] 子命令（REQ-069）

## 變更檔與原因

- `oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`：新增，REQ-069 purge 核心實作（--all/--dry-run/-i/--interactive/-y、~/.claude.json .purge.bak 備份）
- `oh-my-moda/crates/oh-my-moda-cli/tests/purge.rs`：新增，AC-069-01~05 整合測試 5 組
- `oh-my-moda/crates/oh-my-moda-cli/src/args.rs`：註冊 `Commands::Purge(PurgeArgs)`；合併解決與 main 的 `import` 註冊衝突
- `oh-my-moda/crates/oh-my-moda-cli/src/app.rs`：分派 `Commands::Purge` 至 `commands::purge::run`
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/mod.rs`：宣告 `pub(crate) mod purge`
- `oh-my-moda/docs/notes/swe/SA-089.md`：追加 2026-12-16 swe-20261512 筆記（結果／根因／教訓）
- 其餘檔：由 `git merge main` 帶入 main 端內容（SA-088 驗收文件、import 子命令、相關 docs/handoff/scripts 變更）

## 未做項目與原因

- main 預先存在之 import 測試失敗（REQ-068）：屬其他任務／REQ，範圍規則不實作；PR 說明已逐條列出。若 CI 因此失敗，交由 triage／lead 裁決修復。

## 驗收條件（REQ-069）

AC-069-01~05 由 `tests/purge.rs` 5 組整合測試覆蓋，本機 `cargo test` 通過。

**已合入：** PR #218 41b923d90cb2b06a80f8cb738f91f87f629a0829（pr_merge.py）

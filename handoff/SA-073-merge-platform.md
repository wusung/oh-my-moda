**Task ID:** SA-073
**PR:** #164 https://github.com/wusung/oh-my-moda/pull/164
**分支：** SA-073-swe-20261401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401
**Head：** 4eac9117dc192769916cfe46c38e48a099279901
**標題：** SA-073 Max tokens
**開立：** task_pr.py 2026-12-16 15:54:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-073 Max tokens：實作 `--max-tokens` 旗標（REQ-015）

**Task ID:** SA-073
**分支:** SA-073-swe-20261401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401/oh-my-moda
**派工單:** handoff/SA-073-swe-20261401.md

## 變更摘要
實作 REQ-015-max-tokens.md：`--max-tokens <num>` 旗標，限制回應生成的最大 token 數，支援輸入驗證（值小於 1 或非整數回報 `Error: invalid max-tokens value`，退出碼非 0）。

改動檔案：
- `crates/oh-my-moda-cli/src/args.rs`：新增 `--max-tokens` CLI 參數定義
- `crates/oh-my-moda-cli/src/main.rs`：將 `--max-tokens` 傳遞至模型呼叫
- `crates/oh-my-moda-cli/src/max_tokens.rs`：新增 max_tokens 參數處理模組
- `crates/oh-my-moda-model/src/anthropic.rs`：將 max_tokens 傳遞給 Claude API
- `crates/oh-my-moda-model/src/moda.rs`：max_tokens 參數傳遞鏈
- `docs/notes/swe/SA-073.md`：swe 實作筆記
- `docs/requirements/sa/REQ-015-max-tokens.md`：純文字錯誤訊息例外註記（以 AC-015-02 為準，NFR-015-02 與 AC-015-02 衝突經 PM 2026-12-15 11:42 釐清後以純文字為準）

## 驗收條件
- AC-015-01：`ommd --max-tokens 50 --print "test"` 回應 token 數不超過 50，退出碼 0。
- AC-015-02：`ommd --max-tokens -5 --print "test"` 回報 `Error: invalid max-tokens value`，退出碼非 0。

## 驗證
- `cargo check --workspace --tests`：通過（EXIT: 0）
- `cargo test --workspace --no-fail-fast`：全部通過（0 失敗）

**範圍規則：** 僅修本任務的問題；不寫測試報告／QA、不合併、不移除 worktree。

**已合入：** PR #164 074f3d673ef87f879a0ed4dee3cef7b5fb8af8d5（pr_merge.py）

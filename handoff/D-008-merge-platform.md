**Task ID:** D-008
**PR:** #426 https://github.com/wusung/oh-my-moda/pull/426
**分支：** D-008-swe-20261886
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-008-swe-20261886
**Head：** c40926e30bf7930df9c694118aecf1f5967d6686
**標題：** Redo --resume <id> 無 prompt 非互動續接成功
**開立：** task_pr.py 2026-12-20 03:36:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-008（Redo）
**Branch:** D-008-swe-20261886
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-008-swe-20261886
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-008-swe-20261886.md

```
c40926e30 D-008: Redo --resume <id> 無 prompt 且 stdin 非終端時非互動續接成功
```

## 逐條對應退回原因（docs/acceptance/D-008.md，部署 @ ea688b711）

| # | 退回原文 | 處置 |
|---|---|---|
| 1 | `ommd session list` 輸出 `No background sessions.`，未列出該 session | **已在 main**：PR #407（e4117e3bc）已讓 `session list` 列出 Stored sessions（id、起訖時間）。受測部署 ea688b711 不含該修正（`git merge-base --is-ancestor e4117e3bc ea688b711` → 否）。本 PR 不重工，需重新部署後重驗。整合測試 `tests/session.rs::d008_print_session_listed_and_resumable_by_id` 通過。 |
| 2 | `ommd --resume <id>` rc=2，`no prompt given and stdin is not a terminal` | **本 PR 修正**：`commands/default.rs::resume_without_prompt` — 已載入既有 session（`--resume <id>`／`--continue`）、無 prompt、stdin 非終端時：stdin 為空 → stdout 印 `Session <id> resumed …` 與續接指令，rc=0；stdin 有內容 → 作為 prompt 改走 `--print` 續接（注入歷史）。其他情況維持原 exit 2。 |

## 驗收條件
1. `ommd --print "ping"` 後 `ommd session list` 可見該 session 並取得 id
2. `ommd --resume <id> </dev/null` rc=0（新測試 `tests/d008_resume_no_prompt.rs` 逐字重現此指令形態，另驗 piped stdin 續接並注入歷史）

## 測試
- `cargo check --workspace --tests`：Finished
- `cargo test -p oh-my-moda-cli --test d008_resume_no_prompt --test session`：`2 passed`、`8 passed`
- `cargo test --workspace --no-fail-fast`：除 `oh-my-moda-agent` `tool::todo::tests::{mark_complete_sets_completed,remove_removes_item}` 外全過（`test result: FAILED. 313 passed; 2 failed`）；此二測試為既有平行共享狀態 flaky，本 PR 未改 agent crate，`--test-threads=1` 下 `6 passed; 0 failed`。
- `scripts/py/module_lint.py`：MODULE-LINT OK（`default.rs::run` 維持基準 287 行）

## 範圍外
- 無（#1 已由 PR #407 處理，僅待部署）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #426 b0fc28f205e1395f5d76fd583b9b34b013edaece（pr_merge.py）

**Task ID:** SA-347
**PR:** #964 https://github.com/wusung/oh-my-moda/pull/964
**分支：** SA-347-swe-20262602
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262602
**Head：** 356d2d81fbfa4a6a7821b26b64f0bc71c1fbef6b
**標題：** 取消 32,000 token 歷史預算（批次 2b）
**開立：** task_pr.py 2026-12-29 13:27:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
# SA-347 批次 2b：取消 32,000 token 歷史預算，`/context` 改用端點快取模型上限

## 內容

分支 `SA-347-swe-20262602`（worktree root `/home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262602/oh-my-moda`），已將 main 合入（HEAD `356d2d81f`），無衝突。

對應需求：REQ-310 批次 2b（FR-310-29、AC-310-18、FR-310-06、AC-310-05 中關於 `/context` 的部分、REQ-080 相容性表）。

## 行為變更

1. **取消歷史預算**：`resolve_history_budget()` 對 unset、空字串、`0` 與無效值皆回傳 `u64::MAX`（不限歷史）；無效值仍在 stderr 印「不限制歷史」警告。刪除 `DEFAULT_CONTEXT_WINDOW`、`DEFAULT_HISTORY_BUDGET`、`default_history_budget()` 與 32,000 的相關常數／註解。主請求不再因歷史超過 32,000 token 而截斷，全部歷史送入。
2. **`/context` 視窗**：`known_context_window(agent)` 與狀態列共用，優先採端點已快取的模型上限，不發 API 請求（NFR-080-01）；未快取時以 128,000 假設，並在標題旁獨立一行註明「假設值：端點尚未回報」。互動 `/context` 與 `ommd context` 子命令同一條路徑。
3. **提示文字**：「已超過上線」改為「已超過上限」；使用率超過閾值時建議 `/compact` 壓縮對話，或 `/clear` 開啟新對話（不保留內容）；`DISABLE_COMPACT`（僅看變數是否存在，`=0` 也算停用）時只建議 `/clear`。

## 測試（GitHub，全部通過）

| 測試組 | 項數 | run 編號 |
|---|---:|---|
| agent --lib history | 56 passed | 52453875045 |
| agent --lib context_command | 17 passed | 52452354342 |
| cli sa347_ | 36 passed | 52454079861 |
| cli d316_ | 10 passed | 52454362324 |
| cli resume | 64 passed | 52455809222 |
| cli context | 19 passed | 52456053163 |
| cli fork_session | 6 passed | 52456304625 |
| cli d124_ | 16 passed | 52452773656 |
| cli d243_ | 15 passed | 52453038372 |

本機 `check oh-my-moda-agent` 與 `check oh-my-moda-cli` 均 QUICK PASS；`module_lint.py` 不調高基準。

## 未涵蓋

批次 3～7（由 lead／pm 排程）：上下文超限後的重送（FR-310-08）、hook、技能與待辦附回、Ctrl+O、子代理壓縮。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #964 77e70c27a913091715d194be8d5ba0096e4a96dc（pr_merge.py）

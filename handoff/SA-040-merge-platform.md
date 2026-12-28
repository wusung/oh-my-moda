**Task ID:** SA-040
**PR:** #944 https://github.com/wusung/oh-my-moda/pull/944
**分支：** SA-040-swe-20262575
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-040-swe-20262575
**Head：** bb82b4f261a7f1c167af1f2eeb740d5ffdb4cf20
**標題：** SA-040: --from-pr 恢復對話並呼叫模型
**開立：** task_pr.py 2026-12-29 05:59:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

`--from-pr <PR>` 找到會話後改為與 `--resume <uuid>` 相同：載入對話；帶 `-p` 時呼叫模型，不帶時進入互動模式（REQ-040「恢復」語義，lead 裁決 2026-12-28）。抽審 FAIL（docs/qa/audit/SA-040.md）的原因是舊實作只印會話 ID 與 `Print output`，不呼叫模型。

## 每條 AC 對應的測試

| 驗收條件 | 測試 |
|---|---|
| AC-040-01 有效 PR 號恢復對話並呼叫模型（最後請求含前次 FIRST 與本次 SECOND，stdout 只有模型回覆） | `sa040_from_pr::from_pr_resumes_history_and_calls_model`；`from_pr::from_pr_restores_tagged_session` |
| AC-040-02 找不到會話 rc=1 且 0 個模型請求；格式錯誤 rc=2 | `sa040_from_pr::from_pr_missing_session_exits_1_without_request`；`from_pr::from_pr_empty_store_errors`、`from_pr::from_pr_invalid_identifier` |
| AC-040-03 PR URL 恢復同一會話 | `sa040_from_pr::from_pr_url_query_resumes_same_session`；`from_pr::from_pr_url_query_matches_number_tag` |
| 裁決 3 併用錯誤 rc=2 且 0 個模型請求 | `sa040_from_pr::from_pr_conflicts_exit_2_without_request` |
| `--fork-session` 產生新會話，原 messages 不變 | `sa040_from_pr::from_pr_fork_session_keeps_original_messages` |
| stdin 非終端、不帶 prompt（同 `--resume`） | `sa040_from_pr::from_pr_reads_prompt_from_stdin_like_resume` |
| 互動模式進入輸入列，送出後請求含前次對話 | `sa040_from_pr::from_pr_interactive_continues_restored_session` |
| 信任：`--from-pr 1` 需要、`--from-pr 1 -p x` 不需要 | `workspace_trust::tests`（兩個既有測試已依裁決 4 修改） |
| 驗收腳本 | `oh-my-moda/tests/acceptance/SA-040.sh`（`bash -n` OK） |

## 行為變更（請審）

- `Restored session:`、`Print output:` 不再輸出；找到會話時 stderr 印 `Session: <id> (loaded)`，`-p` 的 stdout 只有模型回覆。
- 互動模式的 `--from-pr` 會先詢問資料夾信任（與 `--resume` 相同）；`-p` 不詢問。
- 新增命令列錯誤（結束碼 2，早於信任詢問）：`--from-pr` 與 `--resume`、`--continue`、`--session-id`、`--cloud`、`--teleport` 併用；與 `--no-session-persistence` 併用。
- 尚未支援（與 Claude Code 的差異）：`--from-pr` 不帶值時的清單選擇與搜尋、自動關聯 PR。

## 測試（GitHub QUICK，合併 main 後 HEAD bb82b4f26）

- `sa040_`：7 passed（https://github.com/wusung/oh-my-moda/actions/runs/52392523059）
- `from_pr`：15 passed（https://github.com/wusung/oh-my-moda/actions/runs/52392866706）
- `fork_session`：4 passed（https://github.com/wusung/oh-my-moda/actions/runs/52393200263）
- `d113_`：33 passed（https://github.com/wusung/oh-my-moda/actions/runs/52393512924）
- `d114_`：63 passed（https://github.com/wusung/oh-my-moda/actions/runs/52393849802）
- `d245_`：17 passed（https://github.com/wusung/oh-my-moda/actions/runs/52394148841）

本機未跑 cargo test／build；完整 CI 為最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #944 19ecbc39d11ccc81a6d7799135d469aeb69724c4（pr_merge.py）

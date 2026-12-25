**Task ID:** D-284
**PR:** #813 https://github.com/wusung/oh-my-moda/pull/813
**分支：** D-284-swe-20262418
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**Head：** 554d4872183600a7a44e5c1b7779a0353b78305b
**標題：** D-284／D-285: 子代理的 worktree 進入不改主 session 目錄，結果冒泡到主 TUI
**開立：** task_pr.py 2026-12-25 08:35:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 內容
- D-284（第 3 輪退回修正，head 40c83b834 的 review agent FAIL 一項）：
  1. 子代理沿用主 session 狀態：`oh-my-moda-agent/src/tool/worktree_access/state.rs` 的 `scope_unit` 把沿用的 worktree 狀態降為 `Entry::Existing`。原先主 session 的 `Entry::Created` 被原樣複製，子代理 `ExitWorktree {action:"remove"}` 會刪除主 session 仍在使用的目錄與分支，主 session 的 exec_cwd 指向已刪目錄，之後 Bash 失敗。降權後子代理只能 `keep` 離開；子代理自己 `EnterWorktree` 建立的 worktree（`Created`）仍可移除。
- 新增測試：`tool::worktree_access::tests::test_subagent_cannot_remove_worktree_created_by_main_session`（子代理 remove 被拒、worktree 目錄仍存在、主 session 目錄與狀態不變）。
- 第 2 輪（hook 子行程、/code-review 改讀執行單元目錄）與第 1 輪（環境區塊）維持不變。
- 原因：`scope_unit` 複製狀態時未區分建立者，上一輪只驗證子代理 enter，未驗證 remove 路徑。

## 未做項目（逐條說明）
- 退回檔 `handoff/D-284-verify-fail.md` 第 3 輪所列 (1) 已實作。該段原文在檔案中被截斷，未見 (2)；若有 (2)，需退回檔補全後另行處理（本輪未見其內容，未實作）。
- 其他仍讀行程目錄的每回合系統提示來源 `code_conventions/prompt.rs:141`（`system_prompt_segment`）：不在退回檔範圍，本 PR 不修；需另開任務。
- 驗收 #7a／#7b（`.worktreeinclude` 複製）：屬 SA-189，未在本 PR，不實作。

## 本地驗證
- `cargo check --workspace --tests`：`Finished`（僅既有 warning）。
- `cargo test --workspace --no-fail-fast`：4566 passed，0 failed（exit 0）。
- `cargo test -p oh-my-moda-agent worktree_access`：29 passed，0 failed（含新測試）。

## 提交
- 554d48721 D-284: 子代理沿用的 worktree 降為 Existing，不得移除主 session 建立的 worktree（本次修正＋swe 筆記）
- 40c83b834、243916fe9、baef5d32d（前次 D-284 修正）、748663283、293903f52、899cdbddd（前次 D-284／D-285 內容）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**Task ID:** D-284
**PR:** #813 https://github.com/wusung/oh-my-moda/pull/813
**分支：** D-284-swe-20262418
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**Head：** 40c83b8341a5b7634afa30dd83c7ba05a87367d1
**標題：** D-284／D-285: 子代理的 worktree 進入不改主 session 目錄，結果冒泡到主 TUI
**開立：** task_pr.py 2026-12-25 07:14:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 內容
- D-284（第 2 輪退回修正，head baef5d32d 的 review agent FAIL 兩項）：
  1. hook 子行程：`oh-my-moda-hooks/src/hook/spawn.rs` 的 `command()` 設定 `current_dir` 為事件 `cwd`（執行單元目錄，與 stdin 的 cwd 一致）。原先繼承行程目錄，主 session `EnterWorktree` 後 PostToolUse 等 hook 仍在原專案目錄執行（例：`git add -A` 改到主工作樹）；子代理同樣。事件 `cwd` 不存在或不是目錄時維持原行為。
  2. `/code-review`、`/review`：`oh-my-moda-agent/src/code_review/git.rs` 的 `ReviewEnv::from_cwd()` 改讀 `exec_cwd::current()`，審查 worktree 的變更，不是主工作樹。
- 第 1 輪（環境區塊 cwd／branch／dirty 改讀 exec_cwd）維持不變。
- 原因：上一輪只修環境區塊，未盤點其餘讀取行程目錄的呼叫點。

## 未做項目（逐條說明）
- 退回檔 `handoff/D-284-verify-fail.md` 第 2 輪所列 (1)、(2) 已實作。
- 其他仍讀行程目錄的每回合系統提示來源 `code_conventions/prompt.rs:141`（`system_prompt_segment`）：不在退回檔範圍，本 PR 不修；需另開任務。
- 驗收 #7a／#7b（`.worktreeinclude` 複製）：屬 SA-189，未在本 PR，不實作。

## 新增測試
- `hook::spawn::tests::hook_runs_in_the_event_cwd`：hook 子行程的 `pwd -P` 等於事件 `cwd`。
- `code_review::tests::review_env_follows_the_unit_directory`：於 `exec_cwd::scope` 內 `ReviewEnv::from_cwd()` 指向單元目錄。

## 本地驗證
- `cargo check --workspace --tests`：通過（`Finished`，僅既有 warning）。
- `cargo test --workspace --no-fail-fast`：4565 passed，0 failed。
- 新增兩則測試皆 ok。

## 提交
- 40c83b834 D-284: hook 子行程與 /code-review 改讀執行單元目錄（本次修正＋swe 筆記）
- baef5d32d、243916fe9、748663283、293903f52、899cdbddd（前次 D-284／D-285 內容）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

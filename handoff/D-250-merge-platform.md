**Task ID:** D-250
**PR:** #780 https://github.com/wusung/oh-my-moda/pull/780
**分支：** D-250-swe-20262384
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-250-swe-20262384
**Head：** acaf21c483a8b8ce92e20ee3f2f2837ba4dcd54f
**標題：** D-250: 進入 worktree 後檔案工具不能寫入主工作樹（第 1 批）
**開立：** task_pr.py 2026-12-24 17:18:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
以 `--worktree` 或 `EnterWorktree` 進入 worktree 的會話，Write、Edit 不能再寫入主工作樹（REQ-189 FR-189-22、23，AC-189-26、27）。

**這是第 1 批，只處理檔案工具。** 第 2 批（Bash 與 git，FR-189-24、25）沒有做，Bash 寫入主工作樹的結果不變。

## 行為變更

- 進入的會話：Write、Edit 寫入主工作樹（含被忽略的檔案、`.claude/`）、git 目錄與其他 linked worktree 時拒絕。`--add-dir`、`additionalDirectories`、允許規則、acceptEdits、bypassPermissions 都不能放行。
- 在詢問核准之前就拒絕；核准之後、執行之前仍重驗一次。
- 訊息寫出目前的 worktree 與其中對應的檔案。
- 自行在 worktree 目錄內啟動的會話不變，仍可寫入主工作樹（D-034）。
- 子代理、`/clear` 之後、`--background --worktree` 與 `respawn` 同樣受限。

## 做法

- `worktree_access.rs`：目前目錄所在的 worktree 與會話狀態記錄的相同時，才算進入的會話；目標在 worktree 之外時以 `state::verify` 驗證，驗證不過就拒絕。
- `worktree_access/repo.rs`：判斷主工作樹的位置。bare 庫沒有主工作樹，只保護 git 目錄；submodule 與 `--separate-git-dir` 的登記清單列出的是 git 目錄，另外查出工作樹。
- `pre_tool_hook.rs`：Write、Edit 一律在詢問之前檢查。

已知限制：`--separate-git-dir` 的庫從另一個 linked worktree 進入時，git 沒有記錄主工作樹的位置，只保護 git 目錄。

`d248_support/mod.rs` 的一行與 #779 相同，用來修正 main 當時的測試編譯失敗；併入目前的 main 後沒有差異。

## 測試

- 新增 14 項測試，全部通過。
- 併 main 後執行 52 個整合測試程式（455 項）與 agent 單元測試（688 項），0 失敗；既有測試的期待值沒有修改。
- `cargo check --workspace --tests` 與 `module_lint.py` 通過。
- 完整的 workspace 測試沒有在本機執行，以 CI 為準。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #780 ae9de3e7a371c48d59f5ec638bb8b3c7e8836030（pr_merge.py）

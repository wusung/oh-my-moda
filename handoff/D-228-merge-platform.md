**Task ID:** D-228
**PR:** #742 https://github.com/wusung/oh-my-moda/pull/742
**分支：** D-228-swe-20262353
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-20262353
**Head：** 469f2c1d087f48a01dd1d1995b8fdba79ca2d3d3
**標題：** D-228: worktree 以解析符號連結後的位置判斷
**開立：** task_pr.py 2026-12-24 00:16:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-228
**分支：** D-228-swe-20262353
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-228-swe-20262353
**原交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-228-swe-20262353.md

## 問題
repo 的內容可以帶符號連結，但 `EnterWorktree` 只比對路徑文字，`-p` 會經連結直接進入專案外。`EnterWorktree` 以名稱建立，以及 `ommd --worktree`，也會經連結把 worktree 或狀態檔建在專案外。

## 改動
- `tool/worktree_access/location.rs`（新檔）：解析符號連結後判斷位置，兩個呼叫端共用。無法解析（包括斷掉的連結）視為在專案外。
- `enter_worktree_tool.rs`：`path` 在專案外時，互動模式詢問、`-p` 拒絕；`name` 在專案外時直接拒絕。檢查、狀態檔、切換目錄與訊息使用同一個解析後的路徑。
- `setup.rs`：`--worktree` 在執行 git 之前套用同一個判斷。
- `worktree_access.rs`：`write_state` 改收已檢查的狀態檔路徑，狀態檔不會寫到專案外。同意進入外部 worktree 而無法寫狀態檔時，訊息會說明 `ExitWorktree` 無法自動返回。
- `docs/usage.md`：新行為與 v0.10.0 以前的已知限制。

## 驗收條件（REQ-189 FR-189-16）
- AC-189-13：指向專案外 worktree 的連結，`-p` 拒絕；真實 worktree 照常進入。→ `l1_*`
- AC-189-14：`.claude` 或 `.claude/worktrees` 連到專案外時，進入與建立都拒絕。→ `l2_*`
- AC-189-15：預置的 `worktree-<名稱>` 連結、名稱中間層的連結都拒絕，專案外沒有新內容，也沒有新分支。→ `l3_*`
- AC-189-16：`.ommd-worktrees` 或狀態檔目錄在專案外時，`--worktree` 拒絕；互動同意進入時不寫狀態檔，寫入隔離仍有效。→ `l4_*`、`l6_*`
- 不誤擋：`l5_*`

## 測試
`d228_worktree_symlink` 修正前 14 項失敗，修正後 17 項全部通過。併入 main 後，`cargo check --workspace --tests`、agent 與 cli 的 `--lib`、交接單列出的 8 個測試檔、`module_lint` 都通過。

## Commits
1b34bbee9 D-228: worktree 以解析符號連結後的位置判斷，不經連結進入或建立到專案外

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #742 6cb2513ad7abaf70fa44f8a047d53ba85d422d41（pr_merge.py）

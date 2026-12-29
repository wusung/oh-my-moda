**Task ID:** SA-353
**PR:** #952 https://github.com/wusung/oh-my-moda/pull/952
**分支：** SA-353-swe-20262583
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-353-swe-20262583
**Head：** 21cf22547d13c7e9efefb0968a36ae09b31a8403
**標題：** SA-353 sandbox: 沙箱內 git 目錄的寫入範圍（REQ-073 FR-073-19）
**開立：** task_pr.py 2026-12-29 09:27:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-353
**分支：** SA-353-swe-20262583
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-353-swe-20262583

<!-- task_pr.py：以下為 PR 說明 -->
REQ-073 FR-073-19（git repo 與 worktree）的實作。沙箱內可提交與操作分支，但會讓 git 執行其他程式的設定位置一律唯讀。

**本次修正（CI FAIL `sa093_sandbox_fs::settings_files_cannot_be_written`）**
- 原因：加入者以 `mark == GitDir` 取得可刪權，使用者自己的空 `.git/hooks`、`worktrees`、`modules` 在沙箱命令結束後被 `rmdir`。
- 更正：目錄佔位只有建立者在最後離開時刪除（所有種類一樣）；加入者只持鎖，永不刪除。原先 PR 說明與筆記的「最後離開者刪除」一併更正。
- 代價：建立者先離開、加入者仍在時目錄留下；空目錄對 git 沒有影響。
- 測試：`placeholder/tests.rs` 兩種離開順序、使用者空目錄三個名稱；`sa353_sandbox_git.rs` 新增 `sa353_users_empty_git_dirs_are_kept`（含對照組）。`sa093_sandbox_fs.rs` 未改動。

**Commits（`main..HEAD`）**
```
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-353-swe-20262583 log --oneline main..HEAD
```

**範圍**
- linked worktree 的 `add`、`commit`、`branch`、`tag`、`stash`、`gc`、`status` 可用；主工作樹的其他檔案唯讀。
- 受保護位置：`.git` 內的 `config`、`config.worktree`、`commondir`、`gitdir`、`hooks`、`worktrees/`、`modules/`、`objects/info/alternates`；子模組工作目錄的 `.git` 檔。
- 巢狀 repo 與子模組：掃描一次（每個會話），每個命令重新確認仍存在的項目。
- 寫入被拒時的說明逐行判斷，指出該行的完整路徑；從子目錄啟動時指出要從根目錄啟動。
- 文件：正本 `docs/usage.md` 的 Bash 沙箱節；筆記 `docs/notes/swe/SA-353.md`。

**已知限制（文件已寫明）**：`rebase-merge/git-rebase-todo` 與新建巢狀 repo 的索引兩條途徑擋不住；`denyWrite` 列入 `.git` 可防範。

**驗證**
- 快速執行器（GitHub）：`oh-my-moda-agent --lib placeholder` 11 passed（QUICK PASS）。
- 快速執行器沒有 `socat`，`sa353_`、`sa093_` 的沙箱測試會顯示 `SKIPPED` 且仍算 `ok`，這不代表通過。審查時請以完整 CI 的 log 確認 `sa353_`、`sa093_` 沒有 `SKIPPED`，且全部通過。
- module_lint OK。

**與 SA-336 的關係**：SA-336 也在改沙箱並會移除 `socat` 條件；兩者的衝突由後合入的一方處理。

不是修正 main 既有的漏洞；這是 REQ-073 FR-073-19 的新增範圍。

**lead 確認（2026-12-29）：** head 21cf22547 完整 CI（job 162171248501）5765 項全過；bwrap 與 socat 已安裝、自我檢查 PASS、`OMMD_TEST_REQUIRE_BWRAP=1`（缺工具時測試會失敗，不會略過）。`sa353_` 18／18、`sa093_` 25、`d226_` 28、`d256_` 30、`sa340_` 29、`sa317_` 12 全過。可以合併。

**已合入：** PR #952 708e7d57b881c718f683361f5f84ee83260d7857（pr_merge.py）

**Task ID:** SA-353
**PR:** #952 https://github.com/wusung/oh-my-moda/pull/952
**分支：** SA-353-swe-20262583
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-353-swe-20262583
**Head：** a8cbb1eaf161eb948f9927d3e43968f2367459ec
**標題：** SA-353 sandbox: 沙箱內 git 目錄的寫入範圍（REQ-073 FR-073-19）
**開立：** task_pr.py 2026-12-29 08:56:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
REQ-073 FR-073-19（git repo 與 worktree）的實作。沙箱內可提交與操作分支，但會讓 git 執行其他程式的設定位置一律唯讀。

**範圍**
- linked worktree 的 `add`、`commit`、`branch`、`tag`、`stash`、`gc`、`status` 可用；主工作樹的其他檔案唯讀。
- 受保護位置：`.git` 內的 `config`、`config.worktree`、`commondir`、`gitdir`、`hooks`、`worktrees/`、`modules/`、`objects/info/alternates`；子模組工作目錄的 `.git` 檔。
- 巢狀 repo 與子模組：掃描一次（每個會話），每個命令重新確認仍存在的項目。
- 寫入被拒時的說明逐行判斷，指出該行的完整路徑；從子目錄啟動時指出要從根目錄啟動。
- 文件：正本 `docs/usage.md` 的 Bash 沙箱節；筆記 `docs/notes/swe/SA-353.md`。

**已知限制（文件已寫明）**：`rebase-merge/git-rebase-todo` 與新建巢狀 repo 的索引兩條途徑擋不住；`denyWrite` 列入 `.git` 可防範。巢狀 repo 愈多，每個命令愈慢（4 項清單，20 個約多 57 毫秒，200 個約多 1.3 秒，負載約 7 的機器上量測）。

**驗證**
- 快速執行器（GitHub）：`oh-my-moda-agent --lib sandbox` 106 passed；`oh-my-moda-cli sa353_` 17 passed；`check` QUICK PASS。
- **快速執行器沒有 `socat`，`sa353_` 的沙箱測試會顯示 `SKIPPED` 且仍算 `ok`。** 這不代表通過。審查時請以完整 CI 的 log 確認 `sa353_` 沒有 `SKIPPED`，且全部通過。
- 每個逃逸途徑的測試註解寫明「拿掉哪個保護，哪個斷言會失敗」。

**與 SA-336 的關係**：SA-336 也在改沙箱並會移除 `socat` 條件；兩者的衝突由後合入的一方處理。

不是修正 main 既有的漏洞；這是 REQ-073 FR-073-19 的新增範圍。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 要先從完整 CI 的 log 確認 sa353_ 沒有 SKIPPED 且全部通過；確認後由 lead 移除本行。

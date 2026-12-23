**Task ID:** D-183
**PR:** #682 https://github.com/wusung/oh-my-moda/pull/682
**分支：** D-183-swe-20262291
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-183-swe-20262291
**Head：** 1b0bbfac0e9b2dbec4a4b493d54b17b662a9d055
**標題：** D-183: hook 的 tool_input 欄位名稱對齊 Claude Code
**開立：** task_pr.py 2026-12-23 09:41:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
PreToolUse hook 與 `--permission-prompt-tool` 收到的 Read、Write、Edit 輸入加上 Claude Code 的 `file_path`（一律為絕對路徑）。先前只有 `path`，照 Claude Code 文件寫的檢查腳本讀不到路徑，可能因此放行。

**行為**
- `file_path` 與工具實際開檔的路徑用同一個正規化函式；模型自帶的 `file_path` 會被覆寫，不能騙過檢查。
- `path` 只為相容既有腳本保留一版。
- 核准工具可用 `updatedInput.file_path` 改寫路徑。只改一欄時以該欄為準；兩欄改成不同檔案時拒絕，不執行工具。
- 改寫後的路徑仍受 deny 規則、工作目錄圍欄與 PreToolUse hook 檢查。
- 其他工具的欄位、送給模型的 schema 與工具收到的參數不變。

**驗證**
- 新增 25 項測試（單元 13、整合 12），全部通過。
- `cargo test --workspace --exclude oh-my-moda-config`：2220 通過、2 失敗；兩項都是已知的測試互擾，單獨重跑通過。這輪在併入 #679 之前執行。
- 併入 #679 後補跑 `cargo test -p oh-my-moda-config`：536 通過。合併後的整體結果由 CI 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #682 d9f551f5f24e076f1632e544e2eb3a9dc39c6a61（pr_merge.py）

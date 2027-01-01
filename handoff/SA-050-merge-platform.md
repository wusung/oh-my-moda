**Task ID:** SA-050
**PR:** #1184 https://github.com/wusung/oh-my-moda/pull/1184
**分支：** SA-050-swe-20262795
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795
**Head：** 71497156f99d7e90056c75efa943cf12e56b3e5a
**標題：** --restricted 不使用使用者與專案的設定與內容（修正 PR #1184 與 main 的衝突）
**開立：** task_pr.py 2027-01-01 14:55:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-050
**分支:** SA-050-swe-20262795
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-swe-20262910.md

REQ-050 第 2 批：`--restricted`（或 `OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1`）不再使用使用者與專案提供的內容。

- 設定檔：不讀使用者、專案、local 三層；`--settings` 與受管設定照常。
- 自動探索：不載入指示檔、`REVIEW.md`、自動記憶、skills、commands、代理檔、output style、各範圍的 MCP 伺服器與已安裝的外掛；命令列明確指定的照常。
- 寫入：會改寫設定或登錄檔的子命令結束碼為 1，檔案不變；會話內的變更只影響本次會話。
- 權限：拒絕 `bypassPermissions`；使用者受理過的程式清單不再放行呼叫；repo 的 git 設定不能執行程式。
- 背景工作階段：子行程沿用同樣的限制。

檔案工具的可讀寫範圍尚未限制，屬第 3 批；`--restricted` 不是安全邊界，說明已寫入 `docs/usage.md`。

本次修正與原因：
- PR #1184 與 main 衝突（head c1fbe466ae），GitHub 無法合併，退回原因：衝突（SA-050-verify-fail.md，分類：實作缺陷）。
- 在 worktree 內 `git merge main` 解決衝突（不 rebase），唯一衝突檔 `oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/state.rs`...（實際為 hook_notice.rs）→ 修正後 commit 71497156f9。
- `hook_notice.rs`：`mark_notified` 維持分支版單一參數，受 `restricted::check_write()` 守護，並寫入 `hooks_notified` 欄位（合併時誤殘留 main 的未定義 `field`）。
- 同步補入 `docs/notes/swe/SA-050.md` 第 2027-01-01 swe-20262910 筆記（退回項目、根因、教訓）。

`git log --oneline main..HEAD`：
71497156f9 SA-050: 合入 main 解決 PR #1184 與 main 的衝突
c1fbe466ae SA-050: 審查請求測試不要求結束碼 0，另斷言送出差異
447b51d80a SA-050: 修正審查與沙箱兩項測試的前提
（其餘為本分支既有的 SA-050 實作提交，見 PR 紀錄原本說明）

驗收條件：見 SA-050-merge-platform.md 原有條件；PR #1184 原 CI 已過 oh-my-moda-config/agent/cli --lib 與 sa050_ 測試，本次僅為衝突解決與主線同步，未改動受限模式行為。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

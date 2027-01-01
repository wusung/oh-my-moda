**Task ID:** SA-050
**PR:** #1184 https://github.com/wusung/oh-my-moda/pull/1184
**分支：** SA-050-swe-20262795
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795
**Head：** b920ae46209be15b92a8d0f9f52d86a438ffe523
**標題：** SA-050: 修正 plugin MCP 告知未寫入 mcp_notified（swe-20262988）
**開立：** task_pr.py 2027-01-01 21:05:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-050
**分支:** SA-050-swe-20262795
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-swe-20262988.md（swe-20262988）

REQ-050 第 2 批：`--restricted`（或 `OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1`）不再使用使用者與專案提供的內容。

本次修正與原因：
- PR #1184 CI FAIL：`sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start` 失敗（CI NEWFAIL run=53125042228／53136147358）。
- 根因：與 main 解衝突後，`hook_notice::mark_notified` 維持分支版單一參數並寫入 `hooks_notified`；`plugin_mcp.rs::notify` 呼叫 `mark_notified(&notified)` 標記外掛 MCP 告知，實際未寫入登錄檔的 `mcp_notified` 欄位，測試斷言 `mcp_notified == true` 因而失敗。
- 修正：`hook_notice.rs` 保留單一參數 `mark_notified`（寫 `hooks_notified`，供 session_plugins），內部共用私有 `mark_field`，並新增 `mark_mcp_notified`（寫 `mcp_notified`）；`plugin_mcp.rs` `notify` 改呼叫 `mark_mcp_notified`。
- `docs/notes/swe/SA-050.md`：追加 `## 2027-01-01 swe-20262988` 筆記（退回項目、根因、教訓）。

`git log --oneline main..HEAD`：
b920ae4620 SA-050: 修正 plugin MCP 告知未寫入 mcp_notified（swe-20262988）
310bc6a3df SA-050: 記錄 swe-20262980 退回根因與教訓（衝突解決後需再確認編譯）
8ce9f58bcf SA-050: 與 main 合併並修正 mark_notified 引數錯誤
71497156f9 SA-050: 合入 main 解決 PR #1184 與 main 的衝突
c1fbe466ae SA-050: 審查請求測試不要求結束碼 0，另斷言送出差異
447b51d80a SA-050: 修正審查與沙箱兩項測試的前提
（其餘為本分支既有的 SA-050 實作提交，見 PR 紀錄原本說明）

驗收條件：見 SA-050-merge-platform.md 原有條件；PR #1184 原 CI 已過 oh-my-moda-cli --lib 與 sa050_ 測試，本次僅為衝突解決與主線同步，未改動受限模式行為。本次 `quick_test.py check oh-my-moda-cli` QUICK PASS local b920ae462；`quick_test.py test oh-my-moda-cli sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start` QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53142236393。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

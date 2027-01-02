**Task ID:** SA-050
**PR:** #1184 https://github.com/wusung/oh-my-moda/pull/1184
**分支：** SA-050-swe-20262795
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795
**Head：** 9dc58024fa4ea6b3aaf84e23a0546a50e4b0a217
**標題：** SA-050: 修正 plugin MCP 告知寫入 mcp_notified（swe-20263094）
**開立：** task_pr.py 2027-01-02 15:32:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-050
**分支:** SA-050-swe-20262795
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-050-swe-20262795
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-swe-20263094.md（swe-20263094）

REQ-050 第 2 批：`--restricted`（或 `OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1`）不再使用使用者與專案提供的內容。

本次修正與原因：
- PR #1184 與 main 衝突（head b920ae4620...），經 `git merge main` 解衝突並 commit（9dc58024fa）。
- `crates/oh-my-moda-agent/src/repo_git.rs`：受信任資料夾在 `--restricted` 時仍走 `restricted(dir)` 安全過濾（SA-050 裁決 6），避免 repo git 設定執行程式；並採用 `internal_git_command()`（D-368，移除自訂標頭）。
- `crates/oh-my-moda-cli/src/commands/plugin/hook_notice.rs`：保留單一參數 `mark_notified`（寫 `hooks_notified`），新增 `mark_mcp_notified`（寫 `mcp_notified`）。
- `crates/oh-my-moda-cli/src/plugin_mcp.rs`：`notify` 呼叫 `mark_mcp_notified`，將外掛 MCP 告知寫入登錄檔 `mcp_notified` 欄位，使 `sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start` 斷言 `mcp_notified == true` 通過。
- `docs/notes/swe/SA-050.md`：追加 `## 2027-01-02 swe-20263094` 筆記（退回項目、根因、教訓）。

驗證：
- `quick_test.py check oh-my-moda-cli` QUICK PASS local 9dc58024f。
- `quick_test.py test oh-my-moda-cli sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start` QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53266342880。

`git log --oneline main..HEAD`：
9dc58024fa SA-050: 修正 plugin MCP 告知寫入 mcp_notified，並與 main 解衝突
b920ae4620 SA-050: 修正 plugin MCP 告知未寫入 mcp_notified（swe-20262988）
310bc6a3df SA-050: 記錄 swe-20262980 退回根因與教訓（衝突解決後需再確認編譯）
8ce9f58bcf SA-050: 與 main 合併並修正 mark_notified 引數錯誤
71497156f9 SA-050: 合入 main 解決 PR #1184 與 main 的衝突
c1fbe466ae SA-050: 審查請求測試不要求結束碼 0，另斷言送出差異
447b51d80a SA-050: 修正審查與沙箱兩項測試的前提
c2366476c0 Merge branch 'main' into SA-050-swe-20262795
fb50390922 Merge branch 'main' into SA-050-swe-20262795
bd3481ecd8 SA-050: 受理清單測試改用 --tools bash，失敗訊息壓成單行
476737f022 Merge branch 'main' into SA-050-swe-20262795
a5255ecbf1 Merge branch 'main' into SA-050-swe-20262795
d63d22157d SA-050: 補受理程式清單的受限模式測試
19d7dd73e1 SA-050: 受限模式不自動載入使用者與專案內容
03873f47de SA-050: --restricted 拒絕 bypassPermissions 與寫入設定，背景工作階段沿用限制
f7e949cb9e SA-050: --restricted 不讀使用者、專案、local 設定檔
（其餘為本分支既有的 SA-050 實作提交，見 PR 紀錄原本說明）

驗收條件：見 SA-050-merge-platform.md 原有條件；PR #1184 原 CI 已過 oh-my-moda-cli --lib 與 sa050_ 測試，本次為衝突解決與主線同步，並修正 sa384 mcp policy 單一測試失敗，未改動受限模式行為。

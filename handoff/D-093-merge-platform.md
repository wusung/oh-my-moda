**Task ID:** D-093
**PR:** #591 https://github.com/wusung/oh-my-moda/pull/591
**分支：** D-093-swe-20262183
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-093-swe-20262183
**Head：** 5474f35a967db0146ebef09b87af2edfb6ce9fc8
**標題：** plugin install 單段名稱先查 marketplace，找不到回非零
**開立：** task_pr.py 2026-12-22 11:08:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-093 task PR

Task ID: D-093
分支: D-093-swe-20262183
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-093-swe-20262183/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-093-swe-20262183.md
Commit (git log --oneline main..HEAD):
5474f35a9 D-093: plugin install 純名稱先查 marketplace，查無則 rc=1 並拒絕寫 registry

改動檔與原因：
- crates/oh-my-moda-cli/src/commands/plugin/install.rs：純外掛名稱（無 @marketplace）分支在寫入 registry 前先查 marketplace；查無則以 CC 2.1.353 文案「✘ Failed to install plugin \"<name>\": Plugin \"<name>\" not found in any configured marketplace.\」寫入 stderr，退出碼 1，不寫 registry、不出現在 plugin list；name@marketplace 保留既有行為（SA-130，不回歸）。
- crates/oh-my-moda-cli/src/commands/plugin/install/tests.rs：補單元測試 is_plugin_in_marketplace 樁碼回傳 false。
- crates/oh-my-moda-cli/tests/d093_plugin_install_marketplace.rs：新增整合測試，不存在的純名稱 rc≠0、stderr 含 not found in any configured marketplace、registry 未建立、plugin list 無 source=default。

驗收條件：
- `ommd plugin install <不存在的單段名稱>`：rc≠0，stderr 含 not found in any configured marketplace，registry 不變。
- `ommd plugin install <存在於 marketplace 的單段名稱>`：正常註冊（marketplace 客戶端落地後；name@marketplace 保留既有行為，SA-130 不回歸）。
- `cargo check --workspace --tests`：無 error、無新增 warning（worktree 內已通過）。
- `cargo test --workspace --no-fail-fast`：D-093 相關測試全通過（install:: 24、d093 1、sa130 2、d092 7）；auth/d018/d089/sa201 等與 D-093 無關的目標因環境（PTY/憑證）失敗為預存在，與本改動無關。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #591 92e6cd0708c466c65662254a72e424b802900d8b（pr_merge.py）

**已合入：** PR #591 92e6cd0708c466c65662254a72e424b802900d8b（pr_merge.py）

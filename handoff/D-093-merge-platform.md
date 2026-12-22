**Task ID:** D-093
**PR:** #587 https://github.com/wusung/oh-my-moda/pull/587
**分支：** D-093-swe-20262171
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-093-swe-20262171
**Head：** c955df534ad27ccadeb327292ffbe99f42175b63
**標題：** plugin install 單段名稱先查 marketplace，找不到回非零
**開立：** task_pr.py 2026-12-22 08:55:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-093 task PR

Task ID: D-093
分支: D-093-swe-20262171
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-093-swe-20262171/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-093-swe-20262171.md
Commit (git log --oneline main..HEAD):
c955df534 D-093: plugin install 單段名稱先查 marketplace，找不到回非零

改動檔與原因：
- crates/oh-my-moda-cli/src/commands/plugin/install.rs：純外掛名稱（無 @marketplace）分支在寫入 registry 前先查 marketplace；查無則以 CC 2.1.353 文案「✘ Failed to install plugin \"<name>\": Plugin \"<name>\" not found in any configured marketplace.\」寫入 stderr，退出碼 1，不寫 registry、不出現在 plugin list；name@marketplace 保留既有行為（SA-130，不回歸）。
- crates/oh-my-moda-cli/src/commands/plugin/install/tests.rs：補單元測試 is_plugin_in_marketplace 樁碼回傳 false。
- crates/oh-my-moda-cli/tests/d093_plugin_install_marketplace.rs：新增整合測試，不存在的純名稱 rc≠0、stderr 含 not found in any configured marketplace、registry 未建立、plugin list 無 source=default。

驗收條件：
- `ommd plugin install <不存在的單段名稱>`：rc≠0，stderr 含 not found in any configured marketplace，registry 不變。
- `ommd plugin install <存在的市場名稱>`：rc=0、正常註冊（name@marketplace 保留既有行為，SA-130 不回歸）。
- cargo check --workspace--tests 與 cargo test --workspace --no-fail-fast 在 worktree 內通過（僅既有 auth/憑證目標因環境失敗，與 D-093 無關）。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #587 7beca136c0547832cb8a50bbdc4133e5e16e42ba（pr_merge.py）

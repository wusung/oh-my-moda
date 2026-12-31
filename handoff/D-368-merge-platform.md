**Task ID:** D-368
**PR:** #1195 https://github.com/wusung/oh-my-moda/pull/1195
**分支：** D-368-swe-20262819
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-368-swe-20262819
**Head：** 22ea9340ec7f01e03747fd26613acde5f490f215
**標題：** D-368: 內部 git/gh 不帶自訂標頭（REQ-303 FR-303-D368-1～2）
**開立：** task_pr.py 2027-01-01 07:16:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-368（REQ-303 FR-303-D368-1～2，PM 2026-12-31 採用）：自訂標頭在 Bash、hook、stdio MCP 保留（照 CC），ommd 內部 git/gh 不帶；金鑰維持移除。

變更：
- crates/oh-my-moda-config/src/env/subprocess.rs：新增 CUSTOM_HEADER_ENV_VARS、remove_inherited_credentials_and_custom_headers、remove_custom_headers、internal_git_command；sensitive_command（Bash/hook/stdio MCP）不動自訂標頭，照 CC 保留。
- crates/oh-my-moda-agent/src/repo_git.rs：內部 git 呼叫改用 internal_git_command。
- crates/oh-my-moda-agent/src/code_review/git.rs：內部 gh/glab 移除自訂標頭。
- crates/oh-my-moda-config/src/local_rules/ignore.rs：內部 git check-ignore/config 改用 internal_git_command。
- 測試：subprocess/tests.rs 新增 4 個 D-368 單元測試（4 passed）；tests/it/d368_git_env.rs（新，已註冊 main.rs）假 git/gh 記錄環境斷言內部呼叫不帶自訂標頭與 API 金鑰。
- docs/notes/swe/D-368.md：做法與測試結果。

驗收：
- cargo test -p oh-my-moda-config d368：4 passed。
- oh-my-moda-agent --test it d368：受 forward_subagent_test.rs 預存在的 E0433（與 D-368 無關）阻斷編譯；CI 最終判定（cargo-gate）。
- module_lint：MODULE-LINT OK，baseline 未調高。

commit: 22ea9340ec
TASKPR OPEN

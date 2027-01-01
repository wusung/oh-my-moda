**Task ID:** SA-122
**PR:** #1221 https://github.com/wusung/oh-my-moda/pull/1221
**分支：** SA-122-swe-20263013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013
**Head：** e611664db4147d3b73a0b9f9c503b2925a137034
**標題：** 實作 PreSkillShellCommand hook 事件，把關技能內嵌 shell 指令
**開立：** task_pr.py 2027-01-02 01:44:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-122
分支：SA-122-swe-20263013
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013
派工單：/home/ubuntu/Workspace/oh-my-moda-wt/SA-122-swe-20263013/handoff/SA-122-swe-ommd.md
REQ：docs/requirements/sa/REQ-113-preskill-shell-command-hook.md

git log --oneline main..HEAD：
e611664db4 SA-122: 實作 PreSkillShellCommand hook 事件

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/loop_/skill_shell.rs：在 skill_content() 內嵌指令執行前串接 run_pre_skill_shell；拒絕時代入 [not run: blocked by hook: <理由>] 並跳過該條，continue:false 停止回合，其他失敗預設放行（fail-open）。
- crates/oh-my-moda-config/src/settings/hook_events.rs：將 PreSkillShellCommand 從 UNSUPPORTED 移到 SUPPORTED（FR-113-01～08）。
- crates/oh-my-moda-config/src/settings/tool_matcher.rs：將 PreSkillShellCommand 列入 TOOL_EVENTS，使 matcher 正確只對 Bash/"*"/"" 命中。
- crates/oh-my-moda-hooks/src/hook.rs：註冊 pub mod pre_skill_shell。
- crates/oh-my-moda-hooks/src/hook/pre_skill_shell.rs：新增模組（PreSkillShellInput/Decision/Outcome、run_pre_skill_shell、merge、judge、parse），依 CC 2.1.358 實測決策協定。
- crates/oh-my-moda-hooks/src/hook/pre_skill_shell/tests.rs：新增 19 組測試。
- crates/oh-my-moda-hooks/src/hook/timeout.rs：EVENT_DEFAULTS 加入 ("PreSkillShellCommand", 30)。
- crates/oh-my-moda-hooks/src/lib.rs：pub use pre_skill_shell 的三個公開類型。

驗收條件：
- 僅改本 worktree；cargo check --workspace 通過；commit 到自己的分支 SA-122-swe-20263013。
- 不寫合併單、不改 backlog/changelog、不通知 platform。
- cargo test -p oh-my-moda-hooks（272 通過）、-p oh-my-moda-agent（1756 + 290 通過）皆已驗證。

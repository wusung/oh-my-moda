**Task ID:** SA-362
**PR:** #1232 https://github.com/wusung/oh-my-moda/pull/1232
**分支：** SA-362-swe-20263039
**暫緩合併：** lead 審查不通過，見 SA-362-swe-20263039.md 最後一節（2027-01-02）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-362-swe-20263039
**Head：** 74dc467ad6e8b02f052ee00a3a578c4b0884e756
**標題：** SA-362: Bash 工具載入 ~/.bashrc 的別名與函式
**開立：** task_pr.py 2027-01-02 07:14:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-362: Bash 工具載入 ~/.bashrc 的別名與函式

Task ID: SA-362
Branch: SA-362-swe-20263039
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-362-swe-20263039
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-swe-20263039.md

git log --oneline main..HEAD:
74dc467ad6 SA-362: Bash 工具載入 ~/.bashrc 別名與函式快照

Changed files:
- crates/oh-my-moda-config/src/shell/snapshot.rs (new)：~/.bashrc 快照（別名、函式、shopt），0600 暫存檔，10s/1MB 上限
- crates/oh-my-moda-config/src/shell.rs：註冊 mod snapshot，重出 bashrc_snapshot
- crates/oh-my-moda-config/src/permission_rules/bash.rs：FR-320-12，deny/ask 比對別名展開後文字
- crates/oh-my-moda-agent/src/tool/bash.rs：invoke 以 source 快照 + expand_aliases + eval 執行非 bare 命令
- crates/oh-my-moda-cli/tests/it/sa362_bash_bashrc_snapshot.rs (new)：AC-320-15、16
- crates/oh-my-moda-cli/tests/it/main.rs：註冊 sa362 模組

驗收條件：FR-320-11 載入一次 ~/.bashrc，別名/函式/globstar 可用，不帶入 env/PATH，.bash_profile 不載入，exit 3 與語法錯誤仍執行；FR-320-12 deny/ask 比對別名展開後文字。

沿用 repo git config 身分。
Co-Authored-By: Claude Code <noreply@anthropic.com>

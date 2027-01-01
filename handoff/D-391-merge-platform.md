**Task ID:** D-391
**PR:** #1196 https://github.com/wusung/oh-my-moda/pull/1196
**分支：** D-391-swe-20262825
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-391-swe-20262825
**Head：** 865b20b761d656720ffdaa245dc9845c45590f8f
**標題：** Bash 前景 timeout 以毫秒生效（預設 120s）、description 顯示於執行與詢問畫面
**開立：** task_pr.py 2027-01-01 07:52:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-391
分支: D-391-swe-20262825
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-391-swe-20262825
派工單: handoff/D-391-swe-20262825.md
git log --oneline main..HEAD:
865b20b761 D-391: Bash 前景 timeout 以 ms 生效、預設 120s、description 顯示於執行與詢問畫面

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs：前景時限改為 bash_timeout_ms(timeout_ms)（毫秒，預設 120000 ms、上限 600000 ms，依 FR-250-04-01）。優先序：每次呼叫 timeout（ms）＞ OMMD_BASH_TIMEOUT_SECS（秒，保留且優先於預設）＞ 預設 120000 ms；BASH_DEFAULT_TIMEOUT_MS 只能調高預設、BASH_MAX_TIMEOUT_MS 可調高上限、超過上限壓到上限不報錯。input_schema 的 timeout 說明改為毫秒與前景適用；invoke() 改用 Duration::from_millis(bash_timeout_ms(...))。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/proc_group.rs：stop_on_timeout 逾時錯誤訊息改為 "Command timed out after {ms}ms"。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/migrate.rs：移入背景訊息改為 "Command did not complete within its {ms}ms timeout and was moved to the background"。
- oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/about.rs：工具說明前景時限預設 30 seconds -> 120000 ms。
- oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs：tool_description("bash", ...) 納入 description，呈現為 "Execute bash command: <cmd> (<description>)"，顯示於執行與權限詢問畫面（AC-250-04-03）。
- 新增 oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/tests.rs（由 bash.rs 內嵌測試搬移為子模組檔，並補 bash_timeout_ms 解析與優先序測試）、classifier/tests.rs description 測試。
- 更新 tool/bash/proc_group/tests.rs、tests/it/sa191_seg2_foreground.rs 訊息為毫秒。
- docs/notes/swe/D-391.md：開發筆記。

驗收條件：
- AC-250-04-01：前景 timeout（ms）生效；預設 120000 ms；上限 600000 ms；OMMD_BASH_TIMEOUT_SECS 保留；逾時未停用時移入背景、CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1 時終止。
- AC-250-04-03：description 出現在執行與權限詢問畫面。

測試結果：
- cargo test -p oh-my-moda-agent --lib：1736 passed / 0 failed。
- cargo test -p oh-my-moda-agent --test it sa191_seg2_foreground：6 passed。
- cargo test -p oh-my-moda-agent --test it d051_bash_timeout_kills_tree：2 passed。
- cargo check -p oh-my-moda-agent --tests：通過。
- python3 scripts/py/module_lint.py：MODULE-LINT OK。

不含 handoff/；未改 backlog／changelog；未合併 PR；無 amend／rebase／force push。

**Task ID:** RELEASE-v0.9.0-rc.1（卡出版：只擋 v0.9.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.9.0-rc.1（待正式線；基底 切點 main 69ad4f6（cut/v0.9.0，凍結線尚無 rc），切點 main 69ad4f6，分支 release/v0.9.0）失敗：CI FAIL（GitHub Actions run 50610926907，https://github.com/wusung/oh-my-moda/actions/runs/50610926907）：cargo test 失敗：d057_print_permission_mode::d057_print_accept_edits_allows_write d057_print_permission_mode::d057_print_auto_mode_goes_through_classifier d057_print_permission_mode::d057_。主執行檔未變動（0.8.0-rc.13）。本線任務：CC-ALLTOOLS D-008 D-009 D-021 D-025-swe-ommd-handoff-execution-defect D-030 D-031 D-039 D-043 D-044 D-045 D-050 D-052 D-053 D-063 D-066 MAIN-CI-fail-cd682be20296 OMMD-UTF8-ERROR REBRAND-oh-my-jet-1 SA-013 SA-060-swe-ommd-handoff-location-defect SA-060-swe-ommd-verify-fail SA-064 SA-067 SA-121 SA-122 SA-124 SA-133 SA-134 SA-142 SA-206-swe-ommd-task-mismatch-defect SA-209-swe-ommd-edit-failure-defect SA-249 SA-251 SA-252 SA-253 SA-254 SA-261 SA-267 SA-294 SEC-ommd-env；cherry-pick：無；revert：D-023。
**CI：** GitHub Actions run 50610926907（https://github.com/wusung/oh-my-moda/actions/runs/50610926907）：CI FAIL 50610926907 tests=18 d057_print_permission_mode::d057_print_accept_edits_allows_write,d057_print_permission_mode::d057_print_auto_mode_goes_through_classifier,d057_print_permission_mode::d057_；CI 失敗清單：cargo test 失敗：d057_print_permission_mode::d057_print_accept_edits_allows_write d057_print_permission_mode::d057_print_auto_mode_goes_through_classifier d057_print_permission_mode::d057_（工具輸出見下方 Evidence）
**凍結：** v0.9.0 第一次切 release 分支即凍結（切點紀錄 /home/ubuntu/.local/state/oh-my-moda/release/cut/v0.9.0.txt）；重試 rc.1 從切點開始、只 cherry-pick 屬於本線的修正，不從 main 重切。切點之後合入 main 的新任務歸下一個版號（release.sh --lines 的 open=）。
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.9.0`（從 切點 main 69ad4f6（cut/v0.9.0，凍結線尚無 rc） 建分支 <TaskID>-backport-v0.9.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.9.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.9.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.9.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.9.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.9.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.9.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.9.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.9.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
> Preparing worktree (new branch 'release/v0.9.0')
> HEAD is now at 69ad4f641 pm: 登錄 D-075（PreToolUse hook 失敗預設 fail-closed，對標 CC 改 non-blocking，Medium）與 SA-311（REQ-145 onFailure block）；兩者須同 rc 出版
> [release/v0.9.0 923000c53] Revert "Merge pull request #288 from wusung/D-023-swe-20261648"
>  Date: Sun Dec 20 18:02:38 2026 +0800
>  1 file changed, 27 deletions(-)
>  delete mode 100644 docs/notes/swe/D-023.md
> PUSH OK 分支 release/v0.9.0
> RUN 50610926907 commit=923000c53308d3dabb79b981d5206d67710b378d branch=release/v0.9.0
> JOB changes success
> JOB windows-build success
> JOB deps success
> JOB fmt success
> JOB lint success
> JOB scripts-e2e success
> JOB build-test failure
> JOB release-bin skipped
> FAILED d057_print_permission_mode::d057_print_accept_edits_allows_write
> FAILED d057_print_permission_mode::d057_print_auto_mode_goes_through_classifier
> FAILED d057_print_permission_mode::d057_print_plan_mode_refuses_write
> FAILED d057_print_permission_mode::d057_print_without_mode_denies_write
> FAILED d060_max_tokens::a_cli_default_is_32000
> FAILED d060_max_tokens::b_cli_claude_code_max_output_tokens
> FAILED d060_max_tokens::d_cli_flag_wins_over_both_env_vars
> FAILED d060_max_tokens::f_moda_claude_code_max_output_tokens_used
> FAILED d060_max_tokens::f_moda_default_is_32000
> FAILED sa104_background_flow::bg_session_records_output_and_attach_resumes
> FAILED sa133_unchecked_action::sa133_a_json_unchecked_action_fails_run
> FAILED sa133_unchecked_action::sa133_a_stream_json_unchecked_action_fails_run
> FAILED sa133_unchecked_action::sa133_a_text_unchecked_action_exit_1_with_signal
> FAILED sa133_unchecked_action::sa133_b_env_opt_out_restores_previous_behavior
> FAILED sa133_unchecked_action::sa133_c_auto_mode_off_does_not_trigger
> FAILED sa202::ac202_01_tools_line_printed_once_per_turn_and_sorted
> FAILED sa202::ac202_03_04_print_mode_system_has_base_then_agents_md_then_append
> FAILED sa202_interactive_tools::ac202_01_interactive_and_print_print_same_tools_line
> CI FAIL 50610926907 tests=18 d057_print_permission_mode::d057_print_accept_edits_allows_write,d057_print_permission_mode::d057_print_auto_mode_goes_through_classifier,d057_print_permission_mode::d057_print_plan_mode_refuses_write,d057_print_permission_mode::d057_print_without_mode_denies_write,d060_max_tokens::a_cli_default_is_32000,d060_max_tokens::b_cli_claude_code_max_output_tokens,d060_max_tokens::d_cli_flag_wins_over_both_env_vars,d060_max_tokens::f_moda_claude_code_max_output_tokens_used,d060_max_tokens::f_moda_default_is_32000,sa104_background_flow::bg_session_records_output_and_attach_resumes,sa133_unchecked_action::sa133_a_json_unchecked_action_fails_run,sa133_unchecked_action::sa133_a_stream_json_unchecked_action_fails_run,sa133_unchecked_action::sa133_a_text_unchecked_action_exit_1_with_signal,sa133_unchecked_action::sa133_b_env_opt_out_restores_previous_behavior,sa133_unchecked_action::sa133_c_auto_mode_off_does_not_trigger,sa202::ac202_01_tools_line_printed_once_per_turn_and_sorted,sa202::ac202_03_04_print_mode_system_has_base_then_agents_md_then_append,sa202_interactive_tools::ac202_01_interactive_and_print_print_same_tools_line
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

**triage（2026-12-20 18:1x）判定：既知的 D-064 語意衝突（測試未設模型），非新缺陷；以本線 backport 修，只改測試。**
- 18 個 FAILED＝d057_print_permission_mode 4、d060_max_tokens 5、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1，與 main 的 MAIN-CI-fail-b3edeebdc874 完全相同（D-064 #497「未設模型不送請求」與平行合入測試）。
- main 側修正尚未合入、也都在切點 69ad4f641 之後：PR #513（分支 MAIN-CI-fail-b3edeebdc874-swe-20262007，5 支測試各補 `.env("OMMD_MODEL", "moda")`）與 D-060 Redo #514（d060 兩支，與 70759a22c 逐字相同）。
- 不能等 main：#513 的 Task ID `MAIN-CI-fail-…` 不符 release.sh TASK_RE（RELEASE-sha-include-silent），合入後也會被判「不在 backlog」SKIP；D-060／D-064 的原合併已在切點內，用其 Task ID 鍵的 backport 會被 release.sh:240-242 判「任務合併已在本線」不採用。
- 已驗證可套：在 69ad4f641 上 `git apply --check` #513 的測試 diff 與 70759a22c 皆 OK。
- 處置：請 PM 登錄一個標準 ID 作載具（比照 D-062），`--include <ID>@0.9.0`；triage 以該 ID `backport-register.sh <ID> 0.9.0`，套入 #513 測試 diff（逐字）＋70759a22c，跑測試後 --seal。之後 #513／#514 合入 main 時內容相同，挑回不衝突。

**進度（triage，2026-12-20 18:2x）：** PM 給載具 D-076（backlog 830cb3213，Highest），已 `release-plan.sh --include D-076@0.9.0`。triage 已 `backport-register.sh D-076 0.9.0`（BACKPORT OK D-076-backport-v0.9.0 69ad4f641），worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-076-backport-v0.9.0，commit 5aecc7f85（7 檔 +9／−1，只改測試：#513 測試 diff 逐字＋70759a22c）。全 workspace cargo test 與 module_lint 執行中，通過後 --seal 並以 plan-picks 0.9.0 核對；結果補記於此。

**封存（triage，2026-12-20）：** `BACKPORT OK D-076-backport-v0.9.0 5aecc7f85251`。驗證：cargo test --workspace --no-fail-fast passed=1722 failed=0；MODULE-LINT OK 452。plan-picks 0.9.0：`REVERT 8c2e6d9 D-023`（既有）＋`MERGE D-076-backport-v0.9.0@5aecc7f`，picks=1 reverts=1；dry-check `RELEASE WOULD-RUN v0.9.0-rc.1`。PM 交辦單：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-sha-include-silent-coordinator.md（MAIN-CI-fail ID 不被 release.sh 認的根因追蹤）。
**不需修：** 本線已由 D-076 backport 修復，下一輪 release.sh 重試 rc.1。

（release.sh 2026-12-20 18:27:08：v0.9.0-rc.1 出版 PASS，本單結案歸檔）

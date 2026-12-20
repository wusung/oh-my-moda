**Task ID:** MAIN-CI-fail-b3edeebdc874
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50597462531，commit b3edeebdc874f9db26ecf3980082ea1217555467）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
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
> CI FAIL 50597462531 tests=14 d060_max_tokens::a_cli_default_is_32000,d060_max_tokens::b_cli_claude_code_max_output_tokens,d060_max_tokens::d_cli_flag_wins_over_both_env_vars,d060_max_tokens::f_moda_cl
上次綠的 main push run 之後的 commit（上次綠 230e8adcb3df）：
- b3edeebdc wusung：pm: 登錄 D-073（-p 權限提示與實際生效模式不符，Low，v0.9.0）
- 3b078a15f wusung：OMMD-WATCH: SA-136 rc.12 版編譯失敗 3 錯誤，送修正；D-060 未見截斷
- f9c94e26b wusung：handoff: 自動提交 14 張交接單（pump 規則 11）
- 547fdbbb7 wusung：lead: D-060 Redo 裁決（清單上限＋context/2、critique 恢復 rc.11、留 v0.8.0）
- a085f7cd4 wusung：pm: D-060 ACCEPTANCE FAIL（範圍 (1) 模型清單上限／context 未實作，實作缺陷）→ Redo；critique 不讀 CLAUDE_CODE_MAX_OUTPUT_TOKENS
- a29c0bfc3 wusung：驗收實測 D-060: FAIL（qa）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha b3edeebdc874f9db26ecf3980082ea1217555467 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 230e8adcb3df..b3edeebdc874` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-b3edeebdc874-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**triage（2026-12-20）裁決：修正，不 revert。**
- Step 1：`ci-result.sh --sha b3edeebdc874…` → `CI FAIL 50597462531 tests=14`（d060_max_tokens 5、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1），全是 `no model configured`。
- Step 2：230e8adcb3df..b3edeebdc874 共 6 個 commit 皆為 pm／qa／handoff 文件，非肇事者。根因是 D-064（#497，b2edf9b39，已在上次綠燈 230e8adcb 之前合入）「未設模型不送請求」與平行合入的 D-060／SA-104／SA-133／SA-202 測試未設模型的語意衝突（lead 協調；swe-20262002 在 b2edf9b39 實跑同 14 個；triage 在 D-064 backport 重現 d060 5 個）。
- 分工：d060_max_tokens 5 個由 D-060 Redo（swe-20262003）修，內容與 D-064 backport 70759a22c 逐字相同；其餘 9 個（4 支測試補 `.env("OMMD_MODEL", "moda")`，只改測試）由 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-b3edeebdc874-verify-fail.md 派 swe（推進器規則 10 以 swe-fix-start.sh 開）。
- 不需 backport：這 4 支屬 v0.9.0 任務，不在 release/v0.8.0。

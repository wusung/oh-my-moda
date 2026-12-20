**Task ID:** MAIN-CI-fail-28a37c105b61
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50618888413，commit 28a37c105b61c0d5feed1ea1d18a60d09803d927）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d060_max_tokens::a_cli_default_is_32000
> FAILED d060_max_tokens::b_cli_claude_code_max_output_tokens
> FAILED d060_max_tokens::d_cli_flag_wins_over_both_env_vars
> FAILED d060_max_tokens::f_moda_claude_code_max_output_tokens_used
> FAILED d060_max_tokens::f_moda_default_is_32000
> CI FAIL 50618888413 tests=5 d060_max_tokens::a_cli_default_is_32000,d060_max_tokens::b_cli_claude_code_max_output_tokens,d060_max_tokens::d_cli_flag_wins_over_both_env_vars,d060_max_tokens::f_moda_cla
上次綠的 main push run 之後的 commit（上次綠 0af64bbcf009）：
- 28a37c105 wusung：backlog: SA-203 第 2 次 Redo 做法與 loop_.rs 同檔排序（lead）
- b881987ac wusung：驗收實測 SA-142: PASS（qa）
- 244ad7b82 wusung：pm: SA-203 ACCEPTANCE FAIL（v0.9.0-rc.2 #1 #5）→ Redo（第 2 次，plan 短路共用＋plan 檔豁免）
- 43fefd653 wusung：驗收實測 SA-203: FAIL（qa）
- 12a403dc1 wusung：handoff: 自動提交 9 張交接單（pump 規則 11）
- 0888d598c wusung：驗收實測 SA-117: PASS（qa）
- d2cd973ee wusung：驗收實測 SA-104: PASS（qa）
- 28e4bf521 wusung：pm: SA-064 ACCEPTANCE FAIL（#5b Ctrl-C 取消）→ Redo；登錄 D-090（statusline 多字描述、增刪行數）；D-081 併入 cost／api_duration
- 6237938b2 wusung：release plan: 略過 62b367211db6 3a81a6095e01 5e1709f0f010 515e2fc01471 131fbce06222 f96173efe2af ea49ffb9f98a 4143413afab4 6294e46f12c1 3fbdcc120
- 4d3be0ca0 wusung：驗收實測 SA-124: PASS（qa）
- 3276adfd6 wusung：triage: RELEASE-fail v0.8.0-rc.15 裁決（略過 SA-203 Redo 5536e06 於 v0.8.0）
- 984a46c22 wusung：pm: v0.9.0-rc.2 驗收第 5 批：SA-013、SA-016、SA-096 PASS→Done；D-081 擴充 statusLine context_window
- 2c622c1e2 wusung：驗收實測 SA-064: FAIL（qa）
- d376c27ff wusung：驗收實測 SA-096: PASS（qa）
- 603e2d9fd wusung：backlog: D-089 lead 設計裁決（thinking 型別／請求／解析／回送 signature／stream-json／轉發；D-077 後派）
- bdcbbefa4 wusung：pm: SA-039 ACCEPTANCE FAIL（01(b) thinking）→ Redo [no-redo-dispatch]；登錄 D-089（模型層不解析 thinking）；D-074 附註轉發事件空 model
- 1105fcbc9 wusung：驗收實測 SA-039: FAIL（qa）
- 2b4e33119 wusung：OMMD-WATCH: 派 D-077 試跑（anthropic 路徑）
- bbf8c4cbb wusung：驗收實測 SA-013: PASS（qa）
- cc0810ead wusung：Merge PR #512 merge 3319376 into main（本機 main 同步，pr_merge.py）
- 3319376ac Wusung Peng：Merge pull request #512 from wusung/D-071-swe-20262002
- 136375965 wusung：驗收實測 SA-016: PASS（qa）
- 0de0b1b71 wusung：pm: SA-073 ACCEPTANCE PASS → Done（rc.14 6ea70c357、v0.9.0-rc.2 b2581e467）
- 88a6f578a wusung：handoff: SA-210／SA-305 衝突退回 lead 處置（等 swe 名額＋main 互鎖）
- 73fe361f1 wusung：OMMD-WATCH: D-060 第四階段一次正確（3df299cbc），D-060 試跑結束
- a8ef52205 wusung：驗收實測 SA-073: PASS（qa）
- e13e8a165 wusung：handoff: 自動提交 7 張交接單（pump 規則 11）
- 999db91e0 wusung：Merge origin/main into D-071-swe-20262002（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
- 794d80309 wusung：D-071: killpg 改核對 supervisor 目前 pgid（daemonize setsid 後再 fork，supervisor 非 leader）
- 47cb18c77 wusung：Merge origin/main into D-071-swe-20262002（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 28a37c105b61c0d5feed1ea1d18a60d09803d927 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 0af64bbcf009..28a37c105b61` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-28a37c105b61-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**triage 裁決（2026-12-20）：不另派、不 revert；修正已在 PR #514（D-060 Redo，swe-20262003）內，等它合入。**

- Step 1：`ci-result.sh --sha 28a37c105b61…` → build-test failure，lint／scripts-e2e／deps／windows-build success；FAILED 5 項皆 `oh-my-moda-cli::d060_max_tokens`。log：`panicked at crates/oh-my-moda-cli/tests/d060_max_tokens.rs:78:5` …`ommd: no model configured, and the list of available models could not be fetched`。`oh-my-moda-model::d060_max_tokens` 4 項 PASS。
- Step 2：0af64bbcf..28a37c105 的 first-parent 只有 cc0810ead（PR #512 D-071）一個程式合併，其餘都是 backlog、驗收、handoff 文件 commit，都不是肇事者。main push run 從 3319376ac 起連續 failure（3319376ac、12a403dc1、28a37c105），0af64bbcf 的「綠」不能當作肇事區間的起點。
- 根因：與 MAIN-CI-fail-b3edeebdc874 同類，是 D-064 的語意衝突。D-060 首版 PR #487（61eb29946）新增的 CLI 測試沒設模型；D-064（PR #497）起，沒設模型就不送請求，所以失敗。b3edeebdc874 協調時，lead 已裁決這支測試的 main 側修正由 swe-20262003 在 D-060 Redo 內套用（與 v0.8.0 backport 70759a22c 同修法）。PR #513 只修了 4 支測試與 d057，沒有包含 d060。
- 核對 PR #514（OPEN、MERGEABLE、build-test 進行中）：diff 中 `crates/oh-my-moda-cli/tests/d060_max_tokens.rs` 第 79 行 `+        .env("OMMD_MODEL", "moda") // D-064：未設模型不送請求`，common/mod.rs 的 stub 也補了 GET /v1/models 處理。#514 合入後，這 5 項會一起修好。
- 後續：#514 build-test 若失敗或延宕，再由 lead 決定是否把 d060 測試的一行修正拆成獨立 PR 先合入，讓 main 先恢復綠燈。已知會 lead。

**不需修：** 修正已由 PR #514（D-060 Redo）涵蓋，不開 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-28a37c105b61-verify-fail.md、不派 swe。

**Task ID:** MAIN-CI-fail-93a593a0b9cf
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 50639156141，commit 93a593a0b9cfe879d79e7789f7409cbbebb941a9）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d060_max_tokens::a_cli_default_is_32000
> FAILED d060_max_tokens::b_cli_claude_code_max_output_tokens
> FAILED d060_max_tokens::d_cli_flag_wins_over_both_env_vars
> FAILED d060_max_tokens::f_moda_claude_code_max_output_tokens_used
> FAILED d060_max_tokens::f_moda_default_is_32000
> CI FAIL 50639156141 tests=5 d060_max_tokens::a_cli_default_is_32000,d060_max_tokens::b_cli_claude_code_max_output_tokens,d060_max_tokens::d_cli_flag_wins_over_both_env_vars,d060_max_tokens::f_moda_cla
上次綠的 main push run 之後的 commit（上次綠 be80dd119241）：
- 93a593a0b wusung：handoff: PUMP-deployed-check-backport Done（#511）；TASKID-REQID-mismatch 進度；USAGE-v0.9.0-rc.1 代記 Done
- c07584521 wusung：qa: SA-100 驗收腳本改黑箱實測（v0.9.0-rc.2 重驗，qa 未提交的改寫；qa tab 已關，lead 代提交）
- efdfb487c wusung：backlog: lead 排序 D-101／D-102（D-092 合入後、D-101 先）、D-103（等 SA REQ）
- 5318eb715 wusung：handoff: 自動提交 10 張交接單（pump 規則 11）
- 452f95e7e wusung：Merge PR #522 merge 43143b5 into main（本機 main 同步，pr_merge.py）
- 43143b5f6 Wusung Peng：Merge pull request #522 from wusung/D-082-swe-20262039
- e92caa066 wusung：pm: D-092 驗收調整（載入訊息）；登錄 D-101（-p 不載 --plugin-dir）、D-102（斜線命令看不到外掛技能）、D-103（技能未列給模型，待 SA 對照 CC）
- 2bd2ef2fb wusung：backlog+handoff: D-092 PR #529，lead 核可差異、既有缺口轉 PM
- b2ea172f7 wusung：PR-516 SA-073: 合入收尾報告
- 98e4d5856 wusung：OMMD-WATCH: D-086 試跑結束（1f94cf356）
- bf05e70c6 wusung：D-082: 分類器 prompt 改送完整工具參數（截斷＋機密遮罩，debug log 維持摘要）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 93a593a0b9cfe879d79e7789f7409cbbebb941a9 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' be80dd119241..93a593a0b9cf` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-93a593a0b9cf-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**triage 裁決（2026-12-20 22:5x）：不另派、不 revert；與 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-28a37c105b61-triage.md 同一根因，修正在 PR #514（D-060 Redo），但 #514 已卡 3 小時以上未合入，需要 lead 處理。**

- Step 1：`ci-result.sh --sha 93a593a0b…` → build-test failure，FAILED 同樣是 5 項 `oh-my-moda-cli::d060_max_tokens`（D-064 後 CLI 測試未設模型）。
- Step 2：區間內唯一的程式合併是 PR #522（D-082，43143b5f6），它的 run 同樣失敗在這 5 項。D-082 沒有碰 d060 測試，不是肇事者；其餘都是文件或 handoff commit。
- 「上次綠」不可信：be80dd119 與最新的 815599e00（run 50639582044）的 build-test 都是「略過：只改文件」（cargo test 步驟 skipped）。實際上，main 上有跑 cargo test 的 run 從 D-064 合入後一直是紅燈。
- PR #514 現況：OPEN、MERGEABLE、mergeStateStatus=CLEAN，checks 全 SUCCESS。head 507a56fa1（19:30 重推，併入 #513 與 main、修 d057 stub）。patrol.log 最後一筆是 19:32 `PR WAIT #514`，之後 3 小時以上沒有任何 #514 紀錄；review tab 在 19:29（舊 head）已關閉，新 head 似乎沒有重新進入 review／merge 流程。
- 處置：請 lead 查明 #514 為什麼停在 PR WAIT（新 head 沒有重新開 review？或被 hold？），讓它走完 pr-merge.sh 合入。合入後這 5 項恢復，D-082 等後續合併的 CI 也會轉綠。若推進器有規則漏接（新 head 重推後沒有重新排 review），由 lead 轉 coordinator。

**不需修：** 修正已由 PR #514 涵蓋，不開 verify-fail 單、不派 swe；阻塞點是 #514 卡在合併流程，已交 lead。

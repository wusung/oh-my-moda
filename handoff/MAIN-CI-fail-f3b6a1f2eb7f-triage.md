**Task ID:** MAIN-CI-fail-f3b6a1f2eb7f
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 51549550460，commit f3b6a1f2eb7f9eef4a233ebf922a6447ba00740d）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> CI FAIL 51549550460 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）
上次綠的 main push run 之後的 commit（上次綠 93712265d99f）：
- f3b6a1f2e Wusung Peng：Merge pull request #773 from wusung/pr/pump-perf-2
- 2db0d9ba6 wusung：handoff: 自動提交 4 張交接單（pump 規則 11）
- e1645e230 wusung：lead: main CI 綠燈可能沒有跑測試，交 coordinator
- b0a0767d7 wusung：lead: main 測試編譯失敗，併入 D-270 的 PR 修正
- bfc7afa02 wusung：coordinator: PROC-tla 缺陷 2、3 開 PR #778
- 4aceb9955 wusung：coordinator: PROC-tla 缺陷 4～6 開 PR #777
- 540d98632 wusung：triage: MAIN-DIRECT-d0654a3 判為誤報，保留；派偵測規則修正單
- 4fd40c4e8 wusung：rel-pm: v0.11.0 規劃單記錄 PM 裁決（D-095 人工補派、max_tokens 併入 D-273）
- 83cf2626c wusung：PM: D-095 升級說明更正；--config 的 max_tokens 型別併入 D-273
- 0284685ee wusung：rel-pm: D-095、D-144 已合入，列入 v0.11.0 rc.1；usage 補只寫 Read 的規則不限制 Bash 的升級說明
- 8164e5f15 wusung：Merge branch 'main' into changelog-d095
- 4cd506cbc wusung：handoff: 自動提交 10 張交接單（pump 規則 11）
- a884e24ce wusung：changelog: 部分 deny 規則不生效一項改為預計 v0.11.0 修正（D-095、D-144）
- 60f58aa17 wusung：lead: SA-017 併入 --tools 與 settings.tools 的名稱解析
- d2b40d2e3 wusung：rel-pm: D-268 已合入，列入 v0.11.0 rc.1；usage 補 OMMD_SETTINGS_FILE 與 --config 的限制（D-273）
- afcc2b1ff wusung：PM: D-095、D-144 合入（#775）；D-261、SA-188 可派，工具名稱解析併入 SA-017
- d0654a326 wusung：Merge branch 'main' into changelog-d273
- ed3d48ba9 wusung：changelog: 補 OMMD_SETTINGS_FILE 與 --config 的 deny 限制（D-273），D-268 改為預計 v0.11.0 修正
- 4d668f03c wusung：PR-775 D-095: 合入收尾報告（含 D-144）
- 3d42a544e wusung：Merge PR #775 merge 5f3c156 into main（本機 main 同步，pr_merge.py）
- 2f2af6d46 wusung：lead: D-274 改 In Progress（swe-20262376）
- 5f3c1569e Wusung Peng：Merge pull request #775 from wusung/D-095-swe-20262381
- 88802b668 wusung：PM: 登錄 D-274（d180 測試隨機失敗）
- 4b5e69043 wusung：lead: d180 測試缺陷併入 D-270 的 PR
- 199e191f2 wusung：PM: D-268 合入（#774）；登錄 D-273
- 849f3f8b9 wusung：triage: CI-d180-approval-skip 判為測試缺陷，派修正單
- 872b6d022 wusung：PR-774 D-268: 合入收尾報告
- 56ad21660 wusung：Merge remote-tracking branch 'origin/main' into pr/pump-perf-2
- 1e4d29b32 wusung：Merge branch 'main' into D-095-swe-20262381
- 4aa68540a wusung：D-095: D-248 測試支援檔補上 offered 欄位
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha f3b6a1f2eb7f9eef4a233ebf922a6447ba00740d --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' 93712265d99f..f3b6a1f2eb7f` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-f3b6a1f2eb7f-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

**裁決（triage，2026-12-24）：真實的編譯失敗，修正已合入 main；不 revert、不另派 swe。**

**不需修：** 修正已由 PR #779（D-270）合入（c8565b50d，17:00）。

- **失敗原因：** run 51549550460 只有一個編譯錯誤：`d248_support/mod.rs:70` 建立 `Out` 時缺 `offered` 欄位（E0063）。
- **來源：** PR #774（D-268）與 #775（D-095）的語意衝突。各自的 CI 都通過，合起來編譯不過。與觸發這次 run 的 #773 無關，它只是第一個讓 main 重新跑測試的合併。lead 的單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-d248-support-compile-lead.md
- **修正：** commit 5842291c3，第 70 行補 `offered: Vec::new()`；已從 GitHub main 讀檔確認。
- **證據：** PR #779 的 run 51549482446 為 success，`cargo test` 有實跑。`oh-my-moda/crates` 的 tree 在該 PR head、合入 commit 與裁決時的 main 完全相同（719cd32b4），測過的就是 main 現在的程式碼。
- **尚未取得：** main 自己的綠燈。c8565b50d 的 push run 51550868110 還在等待時被文件 commit 取代而取消，後續 push run 略過測試，所以 `main_broken.py state` 仍是 fail。手動觸發的 run 51553158228 執行中，但 `main_broken.py` 只查 `event=push`，它通過也不會解除紅燈狀態；要等下一個有跑測試的 push run。
- **流程缺口：** 已由 /home/ubuntu/Workspace/oh-my-moda/handoff/CI-main-docs-run-masks-code-coordinator.md 處理，上一點已補進該單。
- 若 51553158228 或下一個 push run 的 `cargo test` 失敗，屬於新問題，另行判讀。

**Done：** triage 2026-12-24

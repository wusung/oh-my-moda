**Task ID:** FIX-LOOP-TEST-FAILURES-001（v0.2.0 出版阻斷，release 線部分）
**From:** coordinator（使用者 2026-12-09 授權直接處理本單）
**To:** triage（wD:pF8）
**Background:** main 的修正已交 platform（handoff/FIX-LOOP-TEST-FAILURES-001-merge-platform.md，分支 FIX-LOOP-TEST-FAILURES-001-coord，d391f3b2）。release/v0.2.0 另有 3 個失敗（loop_ test_no_progress_aborts_on_repeated_identical_tool_calls、test_no_progress_limit_env_override、d023 ac200_07_user_mode_keeps_y_n_prompt），根因是 release 線缺 **b443cb59**（PR#5 解衝突在 run() 重複呼叫 register_tool_call，次數算兩次）。
**實測（coordinator 驗證過）：** 在 release/v0.2.0 上 cherry-pick d391f3b2 有 3 處機械衝突（ci.yml release 上沒有→丟棄；agent/src/lib.rs 一行註解；sa154 測試排版），b443cb59 乾淨套用。解完後 loop 34 passed，boot3／d018／d023／sa012／sa154 全過。已解衝突的參考 commit：57b4389e（d391f3b2 解衝突版）、ba46701b（b443cb59），在本機分支 coord-fixloop-relpick（不得直接合併，只供比對）。
**Steps:**
1. 等 FIX-LOOP-TEST-FAILURES-001 合入 main（batch PASS）後，請 PM 以 release-plan.sh 把 FIX-LOOP-TEST-FAILURES-001 與 b443cb59 所屬任務納入 v0.2.0（若 b443cb59 不屬任何任務，以合併 sha 納入）。
2. 預期 cherry-pick 衝突時：`bash scripts/backport-register.sh FIX-LOOP-TEST-FAILURES-001 0.2.0` 開 backport，派 swe 參照 57b4389e 的解法解衝突（只動上述 3 處），`--seal`。
3. 重跑 rc.1。結果寫 Reply。
**Notes:** 不得合併分支 FIX-LOOP-TEST-FAILURES-001-swe-1341（swe-1354 的版本已作廢：測試套套邏輯）。

**Task ID:** SA-427
**PR:** #1220 https://github.com/wusung/oh-my-moda/pull/1220
**分支：** SA-427-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796
**Head：** 5f9020937ab5f04251b3ac97b7bf4af8d3f91d98
**標題：** SA-427: 子代理 API 錯誤回報
**開立：** task_pr.py 2027-01-02 17:56:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-427
分支: SA-427-swe-20262796
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-427-swe-20262796

本次修正與原因：
CI NEWFAIL 3 項（sa418_subagent_output_scan::sa418_tagged_output_gets_frame_and_neutralized_text、sa427_subagent_api_error::a_finished_agent_is_reported_as_completed、sa427_subagent_api_error::server_and_rate_limit_errors_return_partial_output）。

根因：run_subagent 在合併衝突解決時捨棄 main 端的 `crate::subagent::output_scan::scan` 與 `harness_note`，且不回報 `status` 欄位。導致 sa418 的 `[Subagent hand-back]` 框架與 `<system-reminder>` 中和失效，sa427 的輸出缺少 "completed"/"partial" 狀態字串。

修法：
- tool/agent.rs：成功輸出先經 output_scan 中和並回報 harness_note；依 ended 結果設定 status（completed/partial）。
- loop_/skill_call.rs：Agent 工具結果套用掃描、[Subagent hand-back] 框架、harness_note，並在模型可見輸出附 `status: <狀態>` 行。
- docs/notes/swe/SA-427.md：補 2027-01-02 swe-20263124 筆記（結果、根因、教訓）。
再 `git merge main` 併入最新 main（2027-01-02 17:55，head 5f9020937a），與 main 可自動合併、無衝突。
僅修本任務的問題；不實作退回檔未註明的其他任務變更。

git log --oneline main..HEAD:
5f9020937a Merge branch 'main' into SA-427-swe-20262796
7c3aec6f3f Merge branch 'main' into SA-427-swe-20262796
1e49b61d1c SA-427: 恢復 output_scan 掃描並輸出子代理狀態，修正 sa418/sa427 CI NEWFAIL
e44c1da958 SA-427: 解決 PR #1220 與 main 合併衝突（merge main，tool/agent.rs 保留 SA-427 api_failure 錯誤回報）
06ee6ce14a SA-427: 合入 main 並解決 PR #1220 合併衝突
03064da784 SA-427: 修正 a_dropped_connection_ 測試在斷線時找不到 agent 結果 block
a18f7f7395 SA-427: 修正 sa427_ 測試 CLAUDE_CODE_MAX_RETRIES=0 導致全部失敗
9343bbdf1c Merge branch 'main' into SA-427-swe-20262796
d4ac6a68a9 SA-427: 子代理被 API 錯誤中止時交回部分輸出
198fac7e3f SA-427: 子代理遇 API 錯誤時回報可讀的中止原因

驗收條件：
- oh-my-moda-cli sa427_：11 項通過，0 失敗（GitHub QUICK PASS run 53280905876；本地 63 項 sa4* 通過、0 失敗）
- oh-my-moda-agent --lib：1845 項通過，0 失敗（QUICK PASS，前述 run）

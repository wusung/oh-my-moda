**Task ID:** SA-101
**PR:** #280 https://github.com/wusung/oh-my-moda/pull/280
**分支：** SA-101-swe-20261618
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261618
**Head：** de368375bd80d7f84913c8cd3854b5c0498a6494
**標題：** SA-101: 修正 insights total 被 MAX_SESSIONS 截斷與寫入錯誤被吞掉，對齊 REQ-082 方案 b
**開立：** task_pr.py 2026-12-17 23:10:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-101 PR #280 重推：修正 review agent FAIL 並對齊 2026-12-17 20:54 PM 釐清（REQ-082 方案 b：本機啟發式，不發計費 API，不計入 /usage）。

Task ID：SA-101
分支：SA-101-swe-20261618
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261618
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-101-swe-20261640.md

本次修正（僅修本任務問題）：
1. oh-my-moda/crates/oh-my-moda-cli/src/commands/insights.rs `run()`：`total` 改為統計所有非佔位、尚未分析的會話，不受已分析數上限 `MAX_SESSIONS`（200）截斷；分析件數仍最多 200 件。會話超過 200 時標頭顯示 `200 sessions (N total, N＞200)`（AC-082-04）。
2. 同檔：`save_analyzed` 與 `write_report` IO 錯誤不再被吞掉；寫入失敗時 `eprintln` 回報錯誤並非零結束，不再輸出「報告已寫入」（AC-082-01 不靜默不符）。
3. insights.rs 檔頭與 oh-my-moda/docs/requirements/sa/REQ-082-insights-command.md 對齊已修訂 REQ-082（commit 91c44942 / ac592bf5，方案 b）：報告以本機啟發式生成，不發計費 API 請求，不上傳除分析請求外的資料，token 用量不計入 /usage 統計；移除「待 PM／Lead 裁決後補齊」與 NFR-082-03「如模型錯誤」表述。
4. 新增 oh-my-moda/docs/notes/swe/SA-101.md 第 2026-12-17 swe-20261640 節（結果、根因、教訓）。

驗證（本機）：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：全綠（insights 13 測試通過；d018_input_echo 在此環境亦通過）
- python3 -I scripts/py/module_lint.py --repo <worktree> --report：MODULE-LINT OK 224，無新違規

提交紀錄（git log --oneline main..HEAD）：
de368375 SA-101: 修正 insights run()：total 統計所有非佔位、尚未分析會話，不受 MAX_SESSIONS（200）截斷（AC-082-04）；save_analyzed / write_report IO 失敗回報錯誤並非零結束，不再輸出「報告已寫入」；insights.rs 與 REQ-082 對齊已釐清方案 b（本機啟發式，不發計費 API 請求，不上傳資料，token 不計入 /usage），移除「待 PM／Lead 裁決後補齊」與「如模型錯誤」表述。
66ef8bb3 SA-101: 修正 insights 寫入錯誤被吞掉（review agent FAIL）
9bb84f20 SA-101: 實作 Insights command（REQ-082）

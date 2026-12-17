**Task ID:** SA-101
**PR:** #280 https://github.com/wusung/oh-my-moda/pull/280
**分支：** SA-101-swe-20261618
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261618
**Head：** ce18e73fd7d9a6526647814d254eb736dee62ca7
**標題：** SA-101: 修正 insights total 被 MAX_SESSIONS 截斷與寫入錯誤被吞掉，對齊 REQ-082 方案 b
**開立：** task_pr.py 2026-12-17 23:51:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-101 PR #280 重推：修正 CI lint 失敗並對齊 2026-12-17 20:54 PM 釐清（REQ-082 方案 b：本機啟發式，不發計費 API，不計入 /usage）。

Task ID：SA-101
分支：SA-101-swe-20261618
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261618
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-101-swe-20261644.md

本次修正（僅修本任務問題）：
1. oh-my-moda/crates/oh-my-moda-cli/src/commands/insights.rs `run()`：`total` 改為統計所有非佔位、尚未分析的會話，不受已分析數上限 `MAX_SESSIONS`（200）截斷；分析件數仍最多 200 件（AC-082-04）。
2. 同檔：`save_analyzed` 與 `write_report` IO 錯誤不再被吞掉；寫入失敗時 `eprintln` 回報錯誤並非零結束，不再輸出「報告已寫入」（AC-082-01 不靜默不符）。
3. insights.rs 檔頭與 oh-my-moda/docs/requirements/sa/REQ-082-insights-command.md 對齊已修訂 REQ-082（commit 91c44942 / ac592bf5，方案 b）：報告以本機啟發式生成，不發計費 API 請求，不上傳除分析請求外的資料，token 用量不計入 /usage 統計；移除「待 PM／Lead 裁決後補齊」與 NFR-082-03「如模型錯誤」表述。
4. 本次新增：CI lint 修正 — `oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 合併 main 後達 803 行超過 FILE_MAX 800，觸發 module_lint 新違規；刪除 Insights 子命令 doc 註解與空行（行為不變），降至 800 行；module_lint --base main：MODULE-LINT OK 234，exit 0。
5. 新增 oh-my-moda/docs/notes/swe/SA-101.md 第 2026-12-17 swe-20261644 節（結果、根因、教訓）。
6. 已將 main 合入本分支（b27ae692），使 PR 合併狀態與本地驗證一致（handoff step 13；不 rebase）。

驗證（本機，worktree 內 oh-my-moda/）：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：全綠（insights 13 測試通過）
- python3 -I scripts/py/module_lint.py --repo <worktree> --base main --report：MODULE-LINT OK 234，exit 0；無新違規

提交紀錄（git log --oneline main..HEAD）：
ce18e73fd SA-101: 修正 CI lint 失敗：args.rs 合併 main 後達 803 行超過 FILE_MAX 800，刪除 Insights 子命令 doc 註解與空行降至 800 行（行為不變）；附 docs/notes/swe/SA-101.md 第 2026-12-17 swe-20261644 節（結果、根因、教訓）
b27ae692f SA-101: 同步 main（解決與 main 的 args.rs/commands 衝突，為 CI lint 合併狀態做準備）
de368375b SA-101: 修正 insights run()：total 統計所有非佔位、尚未分析會話，不受 MAX_SESSIONS（200）截斷（AC-082-04）；save_analyzed / write_report IO 失敗回報錯誤並非零結束，不再輸出「報告已寫入」；insights.rs 與 REQ-082 對齊已釐清方案 b（本機啟發式，不發計費 API 請求，不上傳資料，token 不計入 /usage），移除「待 PM／Lead 裁決後補齊」與「如模型錯誤」表述。
66ef8bb3a SA-101: 修正 insights 寫入錯誤被吞掉（review agent FAIL）
9bb84f20d SA-101: 實作 Insights command（REQ-082）

驗收條件（來自 SA-101-merge-platform.md 與 SA-101-verify-fail.md 2026-12-17 釐清）：
- AC-082-01：執行後 ~/.claude/usage-data/report.html 存在；寫入失敗時非零結束、不輸出「報告已寫入」。
- AC-082-04：標頭 total 統計所有非佔位、尚未分析會話，不受 MAX_SESSIONS（200）截斷（超過 200 時顯示 N total, N>200）。
- AC-082-05 / FR-082-05：/insights 報告以本機啟發式生成，不發計費 API 請求，token 用量不計入 /usage 統計；NFR-082-03 移除「如模型錯誤」。
- CI lint：module_lint、clippy、shellcheck、gitleaks 皆 PASS（最終以 CI 為準；本地 cargo-gate 不放行 clippy，以 CI 結果為最終判定）。

**已合入：** PR #280 2445369132df24f2d78d10dc0f6117f1375ef2e3（pr_merge.py）

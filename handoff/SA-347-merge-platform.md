**Task ID:** SA-347
**PR:** #1059 https://github.com/wusung/oh-my-moda/pull/1059
**分支：** SA-347-swe-20262723
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262723
**Head：** bd50e722e91239fc0c19a5f2b8448a6c79d1a1e1
**標題：** 子代理自有對話紀錄與自動壓縮（REQ-310 批次 5b 第 1 個 commit）
**開立：** task_pr.py 2026-12-31 08:55:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-347（REQ-310 批次 5b：子代理自動壓縮）
分支: SA-347-swe-20262723
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262723/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-swe-20262723.md

git log --oneline main..HEAD:
bd50e722e SA-347: 修正子代理自動壓縮整合測試（lead 審查）
22be14af6 SA-347: 修正 auto_compact 單元測試計數（AtomicUsize 取代 usize）
83c4396fa SA-347: 子代理自有對話紀錄（批次 5b 第 1 個 commit）

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/subagent/transcript.rs（新）：recorded() 給子代理獨立的 HistoryRecorder::in_memory()，子代理對話不進主對話（FR-310-30）。
- crates/oh-my-moda-agent/src/subagent.rs：註冊 pub(crate) mod transcript。
- crates/oh-my-moda-agent/src/tool/agent.rs：invoke 用 transcript::recorded 包住 build_exec_subagent 結果。
- crates/oh-my-moda-agent/src/agent.rs：forward_subagent 用 crate::subagent::transcript::recorded 包住 build_exec_agent 結果（完整路徑，不加 use，避免超過 800 行）。
- crates/oh-my-moda-agent/src/loop_.rs：recent_user_context 子代理回空（避免模型委派內容影響 auto 分類器）。
- crates/oh-my-moda-agent/src/loop_/auto_compact.rs：子代理關閉 stream_status::compacting 標籤與 emit_compact_event；檔首註解更新；單元測試拆至 auto_compact/tests.rs（≤30 行內聯測試規範）。
- crates/oh-my-moda-agent/src/loop_/compact_carry.rs：collect_live 子代理只收集 running_commands，todos/plan/subagents 皆空。
- crates/oh-my-moda-agent/src/loop_/overflow_retry.rs：子代理 disabled_text 一律 "Prompt is too long"。
- 測試：loop_/tests/recent_context.rs、loop_/overflow_retry/tests.rs、loop_/compact_carry/tests.rs、loop_/auto_compact/tests.rs（各主/子對照）。
- crates/oh-my-moda-cli/tests/it/sa347_subagent_compact.rs（新）+ tests/it/main.rs 登記：AC-310-23 子代理自壓縮、低門檻對照、超限重送、DISABLE_AUTO_COMPACT、摘要失敗、stream-json 無 compact_boundary、指示檔範圍 explorer。

驗收條件：
- REQ-310 FR-310-30：子代理用量達門檻時只壓縮自己的對話，主對話請求不變。
- AC-310-23：主 Agent → 子 read → 子摘要 → 子 SUB-DONE → 主 MAIN-DONE（5 個請求；第 3 個是子代理摘要）。
- oh-my-moda-agent --lib：QUICK PASS 1504 passed（run 52873578204）。
- oh-my-moda-cli sa347_：QUICK FAIL 75 passed / 3 failed（run 52873894640）。t3/t4/t5 與腳本預期不符，已於交接單 Reply 貼實際輸出（panicked at line 308/345，請求數 3/4 不等於預期 5），未放寬斷言亦未改產品碼，待 lead 審查後續對齊。

本次僅開第 1 個 commit 的 task PR；第 2 個 commit（寫入檔案與清理、文件與筆記）未進行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 審查：bd50e722e 的 cli `sa347_` 有 3 項失敗（run 52873894640），且第 2 個 commit（子代理紀錄檔）未做；修正並審查通過後由 lead 解除。

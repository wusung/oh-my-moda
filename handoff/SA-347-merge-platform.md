**Task ID:** SA-347
**PR:** #1098 https://github.com/wusung/oh-my-moda/pull/1098
**分支：** SA-347-swe-20262770
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262770
**Head：** f9e6e03b23c8f0f49a9729d37fb9e09e7f53aafb
**標題：** 新增 PreCompact hook 與端到端測試
**開立：** task_pr.py 2026-12-31 19:00:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-347
分支：SA-347-swe-20262770
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262770
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-swe-20262770.md

git log --oneline main..HEAD：
f9e6e03b2 Merge branch 'main' into SA-347-swe-20262770
5ba865deb SA-347: 手動壓縮的 PreCompact hook 帶 transcript_path，修正測試
96be926c4 Merge branch 'main' into SA-347-swe-20262770
20bed1403 SA-347: 重寫 PreCompact 端到端測試，補子代理測試與文件
5db67a980 SA-347: 修正 PreCompact 測試編譯錯誤
ff03e23fd SA-347: PreCompact 端到端測試與文件
6511e5645 SA-347: 反覆壓縮只判斷一次，被擋下的不計入
2448a78c7 SA-347: 修正 PreCompact 單元測試
3f88c98e8 SA-347: 壓縮前執行 PreCompact hook
bcfa41203 SA-347: 新增 PreCompact hook 的執行與判定

改了哪些檔與原因：
- crates/oh-my-moda-config/src/settings/hook_events.rs：PreCompact 從 UNSUPPORTED 移到 SUPPORTED，補事件說明。
- crates/oh-my-moda-cli/tests/it/d201_hook_events.rs：不支援事件範例從 PreCompact 換成 PostCompact，兩處斷言同步調整。
- crates/oh-my-moda-hooks/src/hook/matcher.rs：新增 PreCompact 分支，比對 trigger（manual／auto）；函式說明補充。
- crates/oh-my-moda-hooks/src/hook/pre_compact.rs：新增 PreCompact 執行、判定與合併（command 與 HTTP hook 共用）；純文字 stdout 加入摘要指示、10,000 字元截斷、JSON 輸出不加指示、exit 2 一律擋下、onFailure: "block" 時擋下失敗。
- crates/oh-my-moda-hooks/src/hook/pre_compact/tests.rs：單元測試（block/exit 2/exit 1/逾時/純文字/截斷/matcher/payload/has_pre_compact）。
- crates/oh-my-moda-hooks/src/hook.rs、lib.rs：mod pre_compact 與 pub use PreCompactInput/PreCompactOutcome。
- crates/oh-my-moda-agent/src/loop_/pre_compact_hook.rs：新增 AgenticLoop::pre_compact 與 note_compact_hook（子代理只寫 debug log，同一回合相同文字只顯示一次）。
- crates/oh-my-moda-agent/src/loop_.rs、auto_compact.rs、overflow_retry.rs：自動壓縮與超限重送先執行 PreCompact hook；被擋下保留完整歷史、照常送主請求；超限重送被擋則以 Prompt is too long 失敗；反覆壓縮只判斷一次，被擋下的不計入。
- crates/oh-my-moda-agent/src/compact/mod.rs：CompactError 新增 Blocked(String)。
- crates/oh-my-moda-agent/src/agent/compact_entry.rs：手動 /compact 執行 PreCompact hook，使用者指示排在 hook 純文字之後；無對話不執行 hook。
- crates/oh-my-moda-cli/tests/it/sa347_precompact_hook.rs：新端到端測試（三種擋法、沒擋下、matcher、payload 欄位、純文字加入摘要指示、JSON 不加指示、manual 被擋不送請求、無對話不執行、overflow 被擋失敗、重複擋不計入反覆壓縮）。
- crates/oh-my-moda-cli/tests/it/main.rs：登記 sa347_precompact_hook（於 sa347_overflow_retry 之後）。
- docs/usage.md：導重寫文件（PreCompact 章節、支援事件表、逾時與失敗表）。

驗收條件：oh-my-moda-cli sa347_（97 項）、d201_（9 項）、sa346_（115 項）通過；check oh-my-moda-config／oh-my-moda-hooks／oh-my-moda-agent／oh-my-moda-cli 全部 PASS；module_lint 通過。--lib 測試因 quick_test.py 未傳過濾字串，GitHub 未跑到任何測試，非程式碼問題。

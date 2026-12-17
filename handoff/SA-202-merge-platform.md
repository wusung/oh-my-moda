**Task ID:** SA-202
**PR:** #286 https://github.com/wusung/oh-my-moda/pull/286
**分支：** SA-202-swe-20261634
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-20261634
**Head：** e192c2b8b6b75d2f070294c1e6b9a01d07a6985a
**標題：** Redo 補 AC-202-07 驗收測試並確保 cargo test 全綠
**開立：** task_pr.py 2026-12-17 22:41:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-202
分支: SA-202-swe-20261634
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-20261634
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-swe-20261634.md

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-20261634 log --oneline main..HEAD`:
e192c2b8 SA-202: Redo 補 AC-202-07 驗收測試並確保 cargo test 全綠

退回原因（驗收檔 SA-202.md）與本次修正，逐條對應：
- AC-1 ❌ `命令失敗：model endpoint 127.0.0.1 returned HTTP 400: invalid model name；未能取得工具清單（stderr 中未印出 tools 列表）`：沙盒端點未就緒，非程式缺陷。main 碼 `OMD_DEBUG=1` 於 stderr 印出註冊工具清單；tests/sa202.rs 端對端冒煙驗證。
- AC-2 ❌ `檔案未被修改...模型因 endpoint 錯誤無法執行工具呼叫`：端點錯誤導致模型無法呼叫工具，非程式缺陷。base prompt（core_system_prompt）＋ tool_usage_policy 已引導專用工具優先於 bash。
- AC-5 ❌ `未看到 max-turns 錯誤訊息...導致 timeout`：執行檔/端點問題導致逾時，非程式缺陷。loop_.rs max-iterations 中止訊息含 progress summary 與 Not completed（loop_/tests.rs 已覆蓋）。
- AC-6 ❌ `未看到 no progress 訊息；命令執行失敗導致 timeout`：同上。no-progress 中止訊息含 progress 清單（loop_/tests.rs 已覆蓋）。
- AC-3/4/7/8 ⏭：沙盒無法直接檢查系統提示、無法執行 cargo test、參考性跳過。

本次修正（僅本任務，程式層）：
- 新增 AC-202-07 測試：print 路徑預設工具集合斷言（crates/oh-my-moda-cli/src/tools/tests.rs）；base prompt 注入與 append 疊加順序斷言（crates/oh-my-moda-agent/src/agent/tests.rs）；no-progress 中止訊息含進度摘要（既有 crates/oh-my-moda-agent/src/loop_/tests.rs 已覆蓋）。
- 新增端對端測試 crates/oh-my-moda-cli/tests/sa202.rs：`OMD_DEBUG=1 ommd -p "hi"` stderr 印 `ommd: tools: [...]` 且不含未註冊名稱。
- 筆記 docs/notes/swe/SA-202.md：結果／根因／教訓。

驗收條件：`cargo test --workspace` 全綠（已含新測試）；`scripts/py/module_lint.py` OK；QA 實測腳本 tests/acceptance/SA-202.sh 須待沙盒端點與執行檔就緒後排程。

**已合入：** PR #286 98b378fb7066d06edc5559ca383b0edee3cf39a2（pr_merge.py）

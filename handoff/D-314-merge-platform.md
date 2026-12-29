**Task ID:** D-314
**PR:** #962 https://github.com/wusung/oh-my-moda/pull/962
**分支：** D-314-swe-20262594
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-314-swe-20262594
**Head：** 4bef21452ca73c0362a402bbd6085d17e846f82b
**標題：** D-314 plan mode 安全修正：擋 write/edit、放唯讀與計畫檔、MCP readOnlyHint、本會話 scratchpad 可寫
**開立：** task_pr.py 2026-12-29 12:24:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-314
分支: D-314-swe-20262594
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-314-swe-20262594
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-314-swe-20262594.md

## git log --oneline main..HEAD (13 commits)
4bef21452 D-314: plan 模式可寫入本會話的 scratchpad
b14ebd87c D-314: 使用說明縮排與內層說明更正
cabeb7b2f D-314: 修正計畫模式文件位置（根目錄 docs/usage.md）
ab4409d5c Merge branch 'main' into D-314-swe-20262594
fd6d14d63 D-314: 計畫模式說明與文件
2dd3f678b D-314: plan 模式的 MCP、互動與子代理測試
dfb3256f0 D-314: 修正 plan 模式測試的規則寫法與結果比對
2ca39480d D-314: 重寫 plan 模式的 -p 整合測試
7323043ef D-314: plan 模式處理 readOnlyHint 與 auto 核准
ab8e0bff1 D-314: plan 模式判定移到權限閘門
d3f2dbb05 D-314: plan mode gate blocks write tools (step 1)
3c39f65fe Merge main into D-314-swe-20262594
75e8d86b9 D-314 plan mode: block write tools; MCP blocked pending readOnlyHint

## 改了哪些檔與原因
- crates/oh-my-moda-agent/src/loop_/plan_gate.rs（新）：plan_decision，plan 判定移到權限閘門，順序 deny→plan→詢問，被 plan 擋下不出現詢問。
- crates/oh-my-moda-agent/src/loop_/tool_permission.rs：gate_sync 在 hard_denial 之後、計算 own_file 之前呼叫 plan_decision；命中 deny 時不呼叫 plan。
- crates/oh-my-moda-agent/src/loop_/streaming.rs：刪除重複的 plan 檢查（skipped_in_plan_mode）。
- crates/oh-my-moda-agent/src/loop_/tool_call.rs：與 main 相同，移除 plan_gate 分支。
- crates/oh-my-moda-agent/src/tool/enter_plan_mode.rs：給模型的說明改為正確的 plan mode 行為（唯讀 Bash 正常執行，Write/Edit 不執行也不詢問，唯一例外本會話計畫檔）。
- crates/oh-my-moda-agent/src/tool/mcp/server_tool.rs：加 Tool::read_only_hint，McpServerTool 覆寫讀取 annotations.readOnlyHint；false/未宣告擋下。
- crates/oh-my-moda-agent/src/tool/mcp/resources.rs：兩個 MCP 資源工具不再被誤擋。
- docs/usage.md（根目錄正本）：計畫模式段落更新（v0.12.0 起，D-314；安全提醒 D-162）。
- docs/notes/swe/D-314.md（新）：結果、根因、教訓三段。
- docs/usage.md（oh-my-moda 內層）：說明更正指向根目錄。
- tests/it/d314_plan_mode.rs（新）、d314_plan_mode_mcp.rs（新）、d314_plan_mode_tui.rs（新）、d313_subagent_mode.rs：plan 模式整合測試。
- 主要為回溯清理的 handoff/ 與 DEPLOYMENTS.md，不影響行為。

## 並入的主題
同時處理 SA-203（計畫模式驗收 1c、5）與 D-162（plan 模式下 --permission-prompts auto 不自動核准非唯讀 Bash）。

## 驗收條件（9 組回歸，合併後的 HEAD 4bef21452，全部 QUICK PASS，0 項不算）
1. oh-my-moda-agent --lib loop_：102 passed, 0 failed — run 52446327097
2. oh-my-moda-agent plan：13 passed, 0 failed — run 52446554802
3. oh-my-moda-cli d314_：12 passed, 0 failed — run 52446764107
4. oh-my-moda-cli d313_：7 passed, 0 failed — run 52447013667
5. oh-my-moda-cli d057_：4 passed, 0 failed — run 52447264782
6. oh-my-moda-cli d172_：21 passed, 0 failed — run 52447494553
7. oh-my-moda-cli d180_：12 passed, 0 failed — run 52447685080
8. oh-my-moda-cli d095_：16 passed, 0 failed — run 52447916701
9. oh-my-moda-cli sa355_：22 passed, 0 failed — run 52448195214

module_lint: OK 1261（baseline 未調高）。quick_test.py check oh-my-moda-agent: QUICK PASS。

TASKPR OPEN

**已合入：** PR #962 b54c1708505d7c033e8226cb128da02f09e429cc（pr_merge.py）

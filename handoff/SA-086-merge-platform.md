**Task ID:** SA-086
**PR:** #223 https://github.com/wusung/oh-my-moda/pull/223
**分支：** SA-086-swe-20261514
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261514
**Head：** d43c4f66ceb67d86baf8142036f66ae730c4c9a7
**標題：** Redo mcp 子命令驗收修正（add_json 缺 type 預設 stdio，並對齊驗收腳本 #2/#5/#6 與 AC-066）
**開立：** task_pr.py 2026-12-16 21:22:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-086
分支：SA-086-swe-20261514
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261514
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-086-swe-20261514.md

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-086-swe-20261514 log --oneline main..HEAD`：
d43c4f66 SA-086: Redo mcp 子命令驗收修正

退回原因（docs/acceptance/SA-086.md，AC-066-01~06 全 ❌）逐條對應修正：
- 根除原因：部署二進位 ommd @78bf1e5c 不含 mcp 子命令實作（源於 release/v0.6.0，與 main 原始碼版本落後；同 SA-088 部署管線版本同步問題，非需求缺陷）。main 原始碼已完整 wiring clap 解析與全部 mcp 子命令，以單元測試驗證（mcp_subcommand_not_swallowed_by_positional_prompt、mcp_add_stdio_parses_args）。
- 程式缺陷：commands/mcp/add_json.rs JSON 缺 type 欄位時回 invalid transport 錯誤，導致 {"command":"true"} 註冊失敗，違反 AC-066-04。修正為缺 type 時預設 stdio，並新增 add_json_missing_type_defaults_to_stdio 單元測試。
- 驗收腳本 tests/acceptance/SA-086.sh 三條與 AC-066 條文衝突，正確實作亦無法通過，已與條文對齊：
  - #2（AC-066-02）：補上 `mcp remove sentry` 步驟，再 get sentry 須回傳非零與「找不到伺服器」。
  - #5（AC-066-05）：login 前先建立 http 伺服器 test-srv，否則 login 一定 bail「找不到伺服器」，絕不可能印出授權 URL。
  - #6（AC-066-06）：#3 不再刪除 .mcp.json，讓 reset-project-choices 有可重設的伺服器並印出「已重設…狀態」。

驗收條件（REQ-066 AC-066-01~06）：
- AC-066-01：mcp add test-stdio -- node -v 後 mcp list 含 test-stdio。
- AC-066-02：mcp add --transport http sentry … 後 transport 為 http；remove 後 get sentry 非零且「找不到伺服器」。
- AC-066-03：.mcp.json 未核准伺服器 list 顯示 ⏸ Pending approval，不建立連線。
- AC-066-04：add-json ws … 成功註冊；stdin JSON {"command":"true"} 預設 stdio 成功註冊。
- AC-066-05：mcp login --no-browser <name> 印出授權 URL，不開啟瀏覽器。
- AC-066-06：reset-project-choices 清除本專案 .mcp.json 核准/拒絕狀態。

驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 全綠（唯一 import 順序性 flake 與本任務無關，孤立執行通過）。CI release-bin 仍為最終判定，不退回本機編譯。

未合併、不移除 worktree；推送後由推進器處理合併與部署。

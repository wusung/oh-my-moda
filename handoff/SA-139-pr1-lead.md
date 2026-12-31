# SA-139 第 1 張 PR：未宣告的 MCP task 結果改回工具錯誤

- **Task ID**：SA-139
- **執行者**：待派（依補派順序，排在 High、D-407、D-420 之後）
- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-139 改寫」，只做 commit 0。其餘等 SA-420 PR 1～3 合入。

ommd 沒有宣告支援 MCP tasks，但伺服器回 `resultType: "task"` 時，結果會被當成成功交給模型（`crates/oh-my-moda-mcp/src/modern.rs` 第 62～68 行，讀碼，**未重現**）。

1. 先寫測試並取得修正前的結果。若修正前就通過，停下回報，不改程式。
2. 改回工具錯誤 `Unsupported result type 'task' for tools/call`，不送 `tasks/get`。其他未知的 `resultType` 也走同一個錯誤，名稱經既有的外部文字處理後才顯示。
3. 測試：回 `task` → 模型收到錯誤、伺服器沒有收到 `tasks/get`；對照 `complete` → 成功；沒有 `resultType` → 維持現行行為；`input_required` → 維持現行行為。

步驟與限制同 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-409-lead.md`；check 用 `-p oh-my-moda-mcp --tests`。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262792**。worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-139-swe-20262792`（分支 `SA-139-swe-20262792`，從 main 分出）。triage 已複核，可直接做。`check_result_type` 對所有方法生效：改後 `tools/list` 等回未知值也會報錯，符合單內要求，請各加一項測試。

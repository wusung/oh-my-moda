# Release: SA-006 — Subagents（依 REQ-006-subagents.md 正式實作，取代 321c239 的不符實作）

**Task ID:** SA-006
**From:** swe-53
**To:** Platform
**Date:** 2026-12-04

**注意：本 release 為 SA-006 的正式實作，取代 2026-12-04 稍早部署的 321c239（`agent-prompt` 僅列出/過濾 agent types，不滿足 REQ-006，backlog 已於 5bc1302 改回 In Progress）。321c239 的 `omd agent-prompt` 指令保留未刪，行為不變。**

## Main hash
1f0858b26e3e901ffc1b47fcf3230836697e44d8（git merge --ff-only 完成於 /home/ubuntu/Workspace/oh-my-moda main）

## 變更摘要
- `--agent <type>`：指定主代理型別；不存在時回退 `default` 並印出警告。型別的 system prompt 會注入 `run()` 的提示。
- `--agents <JSON|@file>`：載入自訂 agent type（單一物件或陣列），欄位 name/description/prompt/tools(optional)/default_isolation(optional)；同名覆蓋內建；可搭配 `--agents-file` 指定檔案路徑。
- 背景代理：`SubagentManager` 重構為內部可變（Arc<Mutex<..>>），所有工具共享同一實例；建立（UUID、isolation none/worktree/remote）、訊息佇列 + 已收訊息保存、terminate 標記 `Terminated`（不再直接移除）。
- 新增工具（Agent 初始化時自動註冊）：`create_subagent`、`list_subagents`、`get_subagent`（含訊息歷史）、`terminate_subagent`；既有 `sendmessage` 工具納入測試。
- CLI 新增 `omd subagent create|list|status|terminate|send` 子命令；`omd --agent` / `--agents` 全域旗標。
- rebase 解決與 main 上 SA-007（SkillManager 簽名變更）的衝突；`cargo test --workspace` rebase 後重跑全綠。
- `docs/changelog.md` 新增 SA-006 重作條目。

## 測試證據
- docs/test-reports/SA-006.md（rebase 後重跑：cargo build PASS；cargo test --workspace 57 passed / 0 failed；新增 tests/subagent_tools_test.rs 21 tests 全數通過；既有 agent-prompt 4 tests 無回歸）
- docs/qa/SA-006.md（含 REQ-006 FR/AC 逐條對照與限制說明，結論 PASS）

## 已知限制 / 風險
1. CLI `subagent` 子命令狀態僅存於單一進程（in-memory）；跨進程不可見。會話內工具呼叫不受影響。
2. isolation worktree/remote 為記錄語意，未實際 spawn worktree 或遠端環境（REQ-006 對 remote 明示「未來實作」）。
3. 背景代理的 LLM 消費迴圈（讀取 message_queues 並驅動模型）未實作；本次交付為工具介面與生命週期管理層。
4. `Tool` 介面、`SubagentManager` 內部結構改為內部可變；外部行為相容（既有 forward_subagent 測試全綠）。

## 部署指令
bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-omd.sh SA-006

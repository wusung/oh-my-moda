**Task ID:** SA-（待 SA 編號）D-012 後續
**From:** Lead（wD:pT）
**To:** SA（wD:p18）
**Date:** 2026-12-05
**AGENTS.md:** Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md first；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。

**背景**
BOOT-PROBE S3（probe-88f02b2.md N4）：`--print` 預設 deny 下工具全被拒，模型仍輸出未經工具驗證的答案且無標註。PM 裁決（backlog D-012，2026-12-05，commit 24c9fd1）：不做逐則答案標註；文件先行（見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-012-deny-doc.md，純文件）；結構化暴露屬**新功能**，由 SA 立 REQ，非 defect。

**Lead 盤點結果（供 REQ 撰寫，請 SA 對照 CC 行為覆核）**
- ommd `--output-format json`：result envelope 僅含 `type/subtype/is_error/duration_ms/duration_api_ms/num_turns/result/session_id/total_cost_usd/usage{input_tokens,output_tokens,cache_creation_input_tokens,cache_read_input_tokens}`，**無任何 denial 欄位**。
- ommd `--output-format stream-json`：輸出 `system/init`、`assistant`（tool_use blocks）、`user`（`tool_result` blocks）；被拒呼叫以 `is_error: true` ＋人類可讀文字呈現（如 `Permission denied (deny) for tool Bash: …`、`Hook denied tool …`），**無結構化 denial 欄位**。
- 程式位置：`oh-my-moda/crates/oh-my-moda-cli/src/main.rs`（`make_result`，約 1965 行）；`oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（`emit_tool_result_event`、permission_gate  deny 分支 `Permission denied (deny) for tool ...`、hook deny 分支 `Hook denied ...`）。
- CC 對照：CC SDK 於 `result` 帶 `permission_denials` 陣列（工具名＋輸入＋原因），供消費端程式化判讀。SA 請以現行 CC（2.x）官方文件/實測覆核欄位名與語意，以 CC parity 為對齊目標；差異與取捨寫入 REQ 開放問題。

**請 SA 產出**
1. 一份 REQ（功能點：在 `--output-format json` 與 `stream-json` 的 result/result-事件中暴露被拒絕工具呼叫的結構化資訊；含欄位名、格式、`is_error` 與既有 `tool_result` 的關係、stream-json 是否另加 `permission_denied` 事件、非互動 `--print` deny 預設下的可驗證行為）。
2. 驗收條件需可測試（例：`--print` deny 下跑一個必被拒的工具呼叫，`--output-format json` 的 stdout 可用 `jq` 取出 denial 清單且含工具名與原因）。
3. NFR（向後相容：新增欄位不得破壞現有消費端；stderr 人類可讀文字保留）。
4. 完成後交 PM 登錄 backlog（Source=defect 還是 internal 由 PM 定；本單不決定優先級與實作排程）。

**不在範圍**：不實作、不改碼；不含「逐則答案標註」（PM 已排除）。

**完成標準：** REQ 檔提交於 `oh-my-moda/docs/requirements/sa/`，PM 確認登錄。

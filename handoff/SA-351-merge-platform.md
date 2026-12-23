**Task ID:** SA-351
**PR:** #719 https://github.com/wusung/oh-my-moda/pull/719
**分支：** SA-351-swe-20262331
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-351-swe-20262331
**Head：** 8d00ea2adca56b381cdc9983c379fa98c37572e3
**標題：** SA-351: MCP 伺服器使用說明送給模型
**開立：** task_pr.py 2026-12-23 18:02:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-351（REQ-314 批次 1，FR-314-01～05）
**分支：** SA-351-swe-20262331
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-351-swe-20262331
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-351-swe-20262331.md

已連線的 MCP 伺服器若在 `initialize` 回傳 `instructions`，ommd 會把它放進系統提示，讓模型知道如何使用該伺服器的工具。

```
8d00ea2ad Merge branch 'main' into SA-351-swe-20262331
cf69f21d4 SA-351: MCP 伺服器的使用說明送給模型
```

## 改動
- `tool/mcp/instructions.rs`（新）：清理、跳脫、截斷與排版。會話開始時產生一次，之後固定，避免破壞 prompt 快取。
- `tool/mcp/catalog.rs`、`tool/mcp/mod.rs`、`oh-my-moda-mcp/src/client.rs`：連線時取得說明；`--bare` 時不產生。
- `agent.rs`：在技能清單之後、環境資訊之前加入這一段（一行）。
- `prompt_text.rs`：`is_invisible` 改為 `pub(crate)`。
- `docs/usage.md`、`docs/notes/swe/SA-351.md`；測試與 `sa305_mcp_server.py` 的兩個選用變數。

## 審查重點
- **不受信任的內容**：先移除控制字元，再跳脫所有 `<`，以及行首的 `#`、`##`（ommd 以這兩級標題分段）。標題跳脫是 Claude Code 沒有的行為。純文字標籤（例如 `Output style (X):`）沒有跳脫。
- **上限**：預設 4,096 字元，以跳脫後計算；可用 `OMMD_MAX_MCP_DESCRIPTION_LENGTH` 或 `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH` 調整。
- 伺服器的工具全部被 deny 時仍送出說明（PM 裁決 OQ-1）。

## 驗收
- AC-314-01～05 各有端對端測試，檢查 stub 模型實際收到的請求（12 項）；另有 5 項單元測試。
- 沒有說明時，修正前後執行檔的 `-p` 請求逐位元組相同。
- 合併 main 後，CLI、MCP、agent 三個 crate 的測試通過；agent 有一項 1 秒門檻的計時測試在高負載下花了 1.05 秒，重跑通過。
- **未涵蓋**：HTTP 伺服器送出說明。ommd 尚未支援 HTTP MCP 傳輸，只測到未連線時不送出。

**已合入：** PR #719 ae5d083e70aa0845c00954d2275a6bf72fff228f（pr_merge.py）

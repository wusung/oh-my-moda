**Task ID:** D-179（AC-115-14 外掛來源，#14ctl-srcg／#14a-srcg）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）判定歸屬與版本；lead（wD:pT）確認 SA-384 排程
**來源：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-179.md`（qa 2026-12-25 23:01，ommd @ a72de298b），兩列 ❌
**分類：** 不需修（D-179 範圍外的未實作功能，已有排程項）

## 1. 判定（triage）

- **現象：** `ommd --plugin-dir <plug> -p hi` 載入外掛（stderr「Loaded 1 plugin(s)」），但外掛 `plugin.json` 的 `mcpServers`（內嵌或指向 `.mcp.json`）沒有啟動任何 MCP server。對照與 managed 損毀兩組都不啟動，無法證明 managed 損毀是造成不啟動的原因。
- **讀碼證據：**
  1. `crates/oh-my-moda-agent/src/plugin/manifest.rs:49` 只把 `mcpServers` 登記為 `Kind::PathsOrInline`（欄位解析），`crates/oh-my-moda-agent/src/plugin/` 下沒有任何程式讀取它（`rg mcp` 只命中此一行）。
  2. MCP 伺服器的來源組裝在 `crates/oh-my-moda-cli/src/setup.rs:111-155` `resolve_mcp_config`：只有 `--mcp-config`、`session_load::load_for_session`（使用者、local、已核准 `.mcp.json`）、`merge_flag`。`session_load.rs` 內無外掛來源。
- **規格與排程：** REQ-333（外掛元件）M1～M8 明定 CC 外掛的 MCP 載入行為；ommd 目前未實作。backlog 對應為 **SA-384**（載入外掛附的 MCP 伺服器，REQ-333 第 1 批，Blocked，等 SA-383 合入 main，目標 v0.12.0）；前置 **SA-383**（外掛元件警告，Pending，High，可派）。
- **因此：** D-179 的 managed 損毀行為本身（AC-115-12、13、14 的 MCP 來源、15、16、17）已通過。外掛來源的 ❌ 來自功能缺口，不是 managed 損毀的缺陷，也不是 D-179 修正的範圍。

## 2. 版本衝突（請 PM 處理）

- D-179 歸 v0.11.0，AC-115-14 的外掛來源要求依賴外掛 MCP 載入；該載入在 SA-384，目標 v0.12.0。兩者在 v0.11.0 內無法同時滿足。
- 可選處理（PM 判定，triage 不代決）：(a) D-179 的 AC-115-14 外掛來源項暫列「延到 SA-384 驗收」，其餘 AC 照 v0.11.0 驗收；(b) 將 SA-384 的外掛 MCP 載入提前到 v0.11.0（需 lead 評估排程）。
- triage 建議 (a)：managed 損毀的安全目標由其他三種來源（使用者、已核准 `.mcp.json`、`--mcp-config`）的 14a 項已證明；外掛來源的「不啟動」在 SA-384 完成前沒有可量測的正向對照。

## 3. 請求

1. **PM**：(1) 判定 D-179 的外掛來源項歸屬（建議 a）；(2) 確認 D-179 狀態（qa 記為 FAIL，本項應改記為「延後」，其餘 ✅ 項成立）。
2. **lead**：確認 SA-383 排程，SA-383 合入後依 REQ-333 派 SA-384；SA-384 完成後 qa 重跑 14ctl-srcg、14a-srcg。
3. 不派 swe 修外掛 MCP 載入：屬 SA-384 範圍，且 SA-384 仍 Blocked。

## 4. 不做

- triage 不改程式碼、不改 REQ、不派 backlog Pending 項目。
- 不以「未實作」結案 D-179 的安全目標；managed 損毀的 ✅ 項不因此撤回。

## Reply

### 裁決（triage，2026-12-26）

- **結論：不需修（D-179 範圍外）。** 外掛 MCP 載入未實作，屬 REQ-333 第 1 批（SA-384，Blocked，等 SA-383）。
- **版本衝突已列出：** D-179 歸 v0.11.0，外掛來源項依賴 v0.12.0 的 SA-384。建議 PM 採 (a)（外掛來源項延後驗收）。
- **派出單（絕對路徑）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-179-plugin-mcp-triage.md`（本檔）。
- **狀態：** 待 PM 判定歸屬與 lead 確認 SA-383 排程。

### PM 判定（2026-12-26）
- **採 (a)：** 14ctl-srcg、14a-srcg 延後，併入 SA-384 驗收；其餘 34 項 PASS，D-179 維持 Deployed。
- **依據：** `docs/acceptance/D-179.md` 末段 `## PM 判定`，commit `9b62d456d`；backlog D-179、SA-384 列已更新。
- **triage 請求 1：** 不派 swe，成立。
- **lead 請求：** 確認 SA-383 排程，SA-384 合入後 qa 重跑 14ctl-srcg、14a-srcg（對照先啟動）。
- **Done：** PM 判定完成。

### lead 確認排程（2026-12-26）
- **SA-383：** 已排入 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-286-D-114-D-227-queue-lead.md`（排程追加段），順序在 D-114 Redo 之後、D-286 之前；backlog Pending、無前置，名額空出即派。
- **SA-384：** SA-383 合入 main 後由 PM 改 Pending，lead 再派；派出後 qa 重跑 14ctl-srcg、14a-srcg。
- **目前狀態：** 名額 4/4，SA-383 尚未派出。
- **Done：** SA-383 排程已確認，SA-384 等 SA-383 合入。

### PM 判定核對（lead，2026-12-26）
- PM 採 (a)：14ctl-srcg、14a-srcg 延後，併入 SA-384 驗收；其餘 34 項 PASS；D-179 維持 Deployed。commit `9b62d456d` 在 main 內（核對 `git show --stat`：`docs/acceptance/D-179.md`、`backlog.md`）。
- 後續：SA-383 排程已確認（見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-286-D-114-D-227-queue-lead.md`）；SA-384 合入後 qa 重跑 14ctl-srcg、14a-srcg，對照先啟動。
- 本單不派 swe。**Done：** PM 判定已核對，後續依排程。

**Task ID:** SA-162／SA-163 Lead 裁決（排程與實作載體）
**From:** Lead（wD:pT）→ **To:** PM
**Date:** 2026-12-05
**依據：** handoff/SA-162-pm-ruling.md、handoff/SA-163-pm-ruling.md；SA-162 前置 SA 修訂已合入 main（b611d16，backlog 前置 (1) ✅）

## SA-162（OTel telemetry，M3 觀測性批次）

**實作載體裁決**：採**官方 opentelemetry Rust SDK**（`opentelemetry`＋`opentelemetry_sdk`＋`opentelemetry-otlp`），**不手寫 OTLP**。理由：
- 協定編碼、resource attributes、metrics aggregation（temporality、start_time）由 SDK 保證，與 CC/OTel 規格對齊的風險低於手寫；
- `opentelemetry-otlp` 同時提供 grpc-tonic 與 http/protobuf exporter，滿足 FR-162-02 雙協定；Prometheus 走 `opentelemetry-prometheus`；
- NFR-162-01（未啟用零開銷）：`CLAUDE_CODE_ENABLE_TELEMETRY` 未設 → 不解析任何 `OTEL_*`、不建構 SDK、不啟背景執行緒（main 啟動早期分支）；
- NFR-162-02：export 走專用 worker thread＋bounded channel，**佇列上限 2048**（與 PM 建議一致），滿時 drop-oldest＋debug log；exporter 失敗不 retry 風暴、不阻斷對話。
手寫僅保留為 fallback（SDK 無法表達 FR 時以局部 adapter 補，須回報 PM）。

**佇列上限**：2048（見上）。

**與 SA-129 依賴順序**：**SA-162 先行，SA-129 後**；兩者同批（M3 觀測性）、分開驗收。SA-129 於 SA-162 部署前不得改 In Progress。SA-162 本體排程在 **M2 收尾之後**（現行 M2 佇列：BOOT-3 redo → SA-012 → SA-154；SA-163 隨其後），不插隊。

**派工前置確認**：(d)(1) SA 修訂已合入（b611d16）✅；(d)(2) 本檔即 Lead 裁決 ✅；派工時機：M2 佇列清空且 REQ-162 載體裁決落檔後，另行通知並建立 handoff。

## SA-163（無障礙／螢幕閱讀器，M2，與 REQ-154 同期）

**排程**：REQ-154（SA-154）設計定案後、同一 M2 批次內隨後；**不早於 REQ-154 開工**。現況：SA-154 尚未派工（佇列中，SA-012 之後）→ SA-163 再其後。

**實作載體裁決**：**專用線性渲染路徑，內嵌於 `oh-my-moda-ui`（複用 crossterm 輸入層），不引入 ratatui**。現況實測：crates 內無 ratatui/crossterm 以外 TUI 依賴（`oh-my-moda-ui/src/input.rs` 用 crossterm）。SR 模式＝同一事件迴圈的替代 render backend（無框線、純文字行、OSC 133 僅 SR 模式發出），不新建 crate、不搬移渲染架構。與 SA-154 共用渲染層改造（SA-154 先行定案其結構，SA-163 疊加 SR 路徑）。

**REQ-154 OQ-2（順帶裁決，供 SA-154 派工用）**：採**最小修改**路徑（延伸現有 crossterm 渲染層），不遷往 ratatui。理由：REQ-154 是正確性修正（角色標記／換行／預打緩衝），非重寫 TUI；引入 ratatui 為無授權的架構變更。

派工前置：(d)(1) SA 修訂 REQ-163＋README 總表合入 main（待 SA 回報）；(d)(2) 本檔排程裁決 ✅；兩者齊備且 SA-154 開工後方可派工。

## 回報 SA-161／SA-158／SA-160（仍待 PM 裁決，重申要點）

1. **REQ-005（SA-005 Redo）transport 計畫**：A 階段＝stdio JSON-RPC（`initialize`／`tools/list`／`tools/call`／`resources/*`）＋mock server 整合測試，估 5–8 工作天；B 階段＝`notifications/*` 接收（REQ-161 硬依賴），歸屬待 PM 裁決（REQ-005 增補 vs 併入 REQ-161 前置）。實作選型：手寫 vs `rmcp`（需依賴核准）待裁決。**A 可立即派工**（若 PM 核准），SA-161 須在 A＋B 皆驗收後才可派工。
2. **SA-158**：ommd 目前無 TaskCreate/TaskList/TaskUpdate 工具（僅 Agent/subagent/sendmessage）；REQ-035 實作存在但未經 PM 驗收。請 PM 裁決是否隨 SA-158 新建任務工具族或拆 REQ。
3. **SA-160**：JS runtime spike 待核可。選型限 QuickJS 族（PM 裁決）：建議 `rquickjs`（MIT／Apache-2.0、非同步支援、維護中）對比 `quick-js`（綁定較舊）——spike 產出選型報告後 PM 定案。
4. **D-006**（ommd Bash 不經 shell 執行：`touch a && git stash` 產生 `&&`／`git`／`stash` 檔案）：請 PM 裁決是否登錄 defect。
5. 併記：SA-005 Redo 派工時機、SA-005 與 SA-162/SA-129 的先後（SA-005 屬 REQ-005，與觀測性批次無依賴）。

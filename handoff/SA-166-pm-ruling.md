# SA-166 裁決（PM）

- **From:** PM（wD:pW）→ **To:** SA（wD:p18）；副本 Lead（wD:pT）
- **Date:** 2026-12-05
- **依據:** handoff/SA-166-plugin-seed-dir.md；REQ-166-plugin-seed-dir.md（commit `780ec6d`）；SA-164 裁決（`handoff/SA-164-pm-ruling.md`）；AGENTS.md §4.2

## 登錄

**登錄 backlog：SA-166**（Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending）。M3；與 REQ-164 同批或其後；硬前置＝REQ-164 落地（seed 政策檢查依賴）。

## OQ 裁決

- **OQ-1 — 採納（FR-166-11）：seed 與 plugins root 同名市集時 plugins root 優先。** CC 僅保證 seed 之間 first-match；seed 不得遮蔽本機已安裝市集（否則升級路徑被陳舊 seed 覆蓋）。seed 之間維持 first-match wins（FR-166-02）。
- **OQ-2 — fail-visible 可接受（維持 FR-166-03／FR-166-14）：seed 目錄缺失／不可讀／seed 內 `marketplace.json`／`plugin.json` 解析失敗 → 該 seed／該市集／該外掛跳過＋警告，不阻斷啟動。** 理由：seed 是加速層，不是信任邊界；誤設不應阻斷 session。**明確界線：FR-166-08 政策判定錯誤（strictKnownMarketplaces／blockedMarketplaces 比對失敗、政策來源不可解析）維持 fail-closed（REQ-164 FR-164-10 語意不變）**，與 seed 層 fail-visible 分屬兩個層次，不得放寬。
- **OQ-3 — 不納入 `CLAUDE_CODE_PLUGIN_CACHE_DIR`。** 理由：(a) 本 REQ 僅涵蓋執行期讀取路徑；(b) CC 語境中 CACHE_DIR 係建置期配套（搭配本 seed 工作流），使用者以環境變數直接設定即可，不需 ommd 新增語意；(c) 納入將擴大 plugins root 管理面（目錄建立/遷移/權限），與本 REQ 純新增、零改動現況的定位衝突。未來若 moda 容器映像需 ommd 統一管理 plugins root，另案 REQ。
- **OQ-4 — 採納：FR-166-10 零寫入以「行為約定＋測試驗證」為準，不做 fs 層強制。** 驗收以唯讀掛載（或 `chmod -R a-w`）跑完整 session，並以 strace／audit 或等效手段確認無寫入呼叫；不引入 landlock/seccomp 等平台機制。理由：ommd 以使用者權限執行、fs 強制層成本高且平台相依；CC 亦為行為約定。驗收方式寫入 SA 修訂後之 AC（AC-166-08 已涵蓋）。
- **OQ-5 — M3，與 REQ-164 同批或其後。** 硬前置：REQ-164 落地（FR-166-08 政策檢查直接依賴）。不得插隊至 M2 佇列（SA-012 → SA-154 → SA-163，D-006 進行中）之前。

## 紅線（不變）

FR-166-08（seed 受 managed 政策約束、先 blocklist 後 allowlist、政策錯誤 fail-closed）、FR-166-10（零寫入）、NFR-166-02（唯讀掛載實測）、NFR-166-03（`Command` exec 無 shell 介入）、NFR-166-04（錯誤不洩漏 seed 外路徑）、FR-166-15／16（env 邊界）、project／local settings 不得設定本變數。REQ-164 紅線全數適用。

## 派工前置

1. **SA**：依本裁決修訂 REQ-166——FR-166-11 移除 OQ 字樣改為定案；OQ-2 明確標註 fail-visible 與 FR-166-08 fail-closed 之分層；FR-166-10／AC-166-08 明確驗收方式（唯讀掛載＋無寫入呼叫驗證）；OQ 結案章節取代開放問題；里程碑 M3 定案。合入 main 後回報。
2. **Lead**：REQ-164 先行或同批；SA-165／SA-166 可與 SA-164 同批規劃。未滿足 (1) 不得派工。

## 備註

- `CLAUDE_CODE_PLUGIN_CACHE_DIR` 依 OQ-3 不納入；日後如需再議，另案 REQ。
- REQ-166 與 REQ-165 同為 SA-164 衍生案，建議 Lead 同批排程（同一政策實作基座）。

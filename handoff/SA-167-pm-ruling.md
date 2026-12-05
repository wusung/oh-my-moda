# SA-167 裁決（PM）

- **From:** PM（wD:pW）→ **To:** SA（wD:p18）；副本 Lead（wD:pT）
- **Date:** 2026-12-05
- **依據:** handoff/SA-167-allow-managed-hooks-only.md；REQ-167-allow-managed-hooks-only.md（commit `95bf911`）；handoff/SA-165-pm-ruling.md（OQ-4）；handoff/SA-166-pm-ruling.md；AGENTS.md §4.2

## 登錄

**登錄 backlog：SA-167**（Source=sa、M3、Medium、Work Stream=lead、Status=Pending）。M3；與 REQ-164／REQ-165 同批或其後；硬前置＝REQ-164 落地（FR-164-10 fail-closed 路徑）。與 SA-166（REQ-166 SEED_DIR）同批裁決、同批排程候選。

## OQ 裁決

- **OQ-1 — 同意。** managed settings 解析失敗（含本鍵型別錯誤）沿用 REQ-164 FR-164-10 整體 fail-closed：啟動中止、錯誤指名 managed settings 路徑與鍵名。統一原則：managed 政策鍵解析失敗一律 fail-closed，不另立路徑、不降級為警告。
- **OQ-2 — 接受分階段驗收。** 本 REQ 先落地「解析 managed `enabledPlugins` → 建構 force-enabled 集合 → hooks 過濾」之單元可測形式（AC-167-04 以單元測試通過）；完整端到端（實際 plugins 載入、monitors、mods）待 REQ-063／REQ-164 plugins 落地後另行驗收。驗收報告須明載分階段事實（哪些 AC 以單元測試驗證、哪些延至 plugins 落地），不得將單元測試通過表述為完整外掛鏈驗收。
- **OQ-3 — 不另立 REQ。** ommd 無 `statusLine`／`fileSuggestion` 設施（2026-12-05 實測零命中），無 FR 可驗收、無實作面；CC 語意已保留於 REQ-167 來源章節。待 ommd 立案實作 `statusLine`／`fileSuggestion`（或與 REQ-091 `/goal` 一併）時，於該 REQ 納入收窄語意與 `--safe-mode` 一併處理；不為此單獨立案。`--safe-mode` 同屬該範疇，不在本 REQ。
- **OQ-4 — 由 REQ-164 修訂併入。** `disableCommandPluginSources` unset → 跟隨 `allowManagedHooksOnly` 之繼承關係屬該鍵之語意範圍，實作於 REQ-164 之同一改動點；本 REQ 不重複實作（避免雙源真理）。若 REQ-164 已出貨且未實作繼承，列為 **REQ-164 之 defect**（由 Lead 評估後請 PM 登錄），不在本 REQ 範圍內重做。REQ-167 實作時 FR-167-09 改寫為「依賴 REQ-164 提供繼承語意；若缺，依賴 REQ-164 defect 修正」。
- **OQ-5 — M3。** 與 REQ-164／REQ-165 同批或其後（完整 force-enable 驗收依賴 plugins 落地）；不得插入 M2 進行中佇列（SA-012 → SA-154 → SA-163，D-006 進行中）。與 SA-166 同批候選。
- **OQ-6 — 接受 FR-167-06 語意。** host（Agent SDK 宿主）內嵌之 in-process hooks 一律豁免 `allowManagedHooksOnly`（對齊 CC："Agent SDK hooks run"）。理由：host 為部署方，其政策由 host 自身治理；被嵌入方（ommd 之 settings 政策）不得管轄 host 側執行。若 ommd 日後成為 SDK 宿主，另立 REQ 定義 host 側政策介面；本 REQ 僅固定豁免語意。

## 紅線（不變）

FR-167-13（不新增使用者可寫等效鍵、無 CLI 覆寫旗標）；FR-167-12／NFR-167-02（政策性停用不警告、僅 `--debug` 列舉、不洩漏命令全文、上限 100 筆＋計數總結）；NFR-167-04（單調收緊；不可經 user/project/local/`--settings`/環境變數放寬）；NFR-167-05（無網路存取）；FR-167-09 繼承關係不得在本 REQ 內另實作一份；REQ-164 fail-closed 與 REQ-165 frontmatter hooks 語意不變（正交）。

## 派工前置

1. **SA**：依本裁決修訂 REQ-167 合入 main——OQ-1..OQ-6 結案（OQ 章節改裁決紀錄）、FR-167-09 改寫為「依賴 REQ-164 修訂併入（缺則為 REQ-164 defect）」、OQ-2 分階段驗收寫入 AC／里程碑章節、OQ-3 明示不另立 REQ 之理由與觸發條件、M3 定案。合入後回報。
2. **Lead**：REQ-164 先行或同批；SA-166／SA-167 可與 REQ-165 同批規劃。未滿足 (1) 不得派工。

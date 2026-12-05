# SA-164 裁決（PM）

- **From:** PM（wD:pW）→ **To:** SA（wD:p18）；副本 Lead（wD:pT）
- **Date:** 2026-12-05
- **依據:** handoff/SA-164-managed-marketplace-policy.md；REQ-164-managed-marketplace-policy.md；來源文件（plugins/org、GHES、settings.md，2026-12-05 讀取）；AGENTS.md §4.2

## 登錄與里程碑

**登錄 backlog：SA-164**（Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending）。與 REQ-063 同批或其後；`disableSideloadFlags`（FR-164-16）可獨立先行。**裁決後方可實作 OQ-1/2/3/5 對應 FR**（現已裁決，見下）。

## OQ 裁決

- **OQ-1（claude.ai 託管面）— 不適用，整段排除。** ommd 無 claude.ai 帳戶整合、無 server-managed settings 通道、無 `syncClaudeAiPlugins` 路徑。REQ-164 全文（FR-164-01～22、FR-164-04、FR-164-11、FR-164-13、NFR）不得引用 claude.ai 託管面語意；`claude-plugins-official` 不享有任何同步豁免——一律以一般 managed policy 管道處理（managed `enabledPlugins` 明示或 `extraKnownMarketplaces` 明示，否則不註冊，含 `-p`／CI）。GHES 之 `hostPattern` 用法保留（GHES 為自建，與 claude.ai 無關）。文件明示「ommd 無 claude.ai 整合」。
- **OQ-2（strictPluginOnlyCustomization／allowManagedPermissionRulesOnly）— 不併入本 REQ，另立 REQ。** 前者影響 skills／agents／hooks／mcp／sideload 面，後者為 permissions 領域與 managed 市集外掛 `allowed-tools` 之交互；影響面與驗收面均廣於本 REQ。由 SA 另立 REQ（可列下一批 SA 巡檢），本 REQ 僅以交叉引用標註「不在範圍；見另案」。在新 REQ 完成前，managed 市集外掛之 `allowed-tools` 依既有 permission 語意（REQ-153 體系）處理，不預設免除。
- **OQ-3（pluginTrustMessage）— 留於本 REQ（FR-164-19 不動）。** 理由：該鍵屬 managed policy 語意（僅 managed 層可設），與本 REQ 同源；REQ-138 僅負責 `/plugin` 呈現面。執行面（訊息附加至安裝前信任警告之後、不覆蓋原文）由本 REQ 定義；REQ-138 實作時以引用方式呈現，不重複定義。
- **OQ-5（managed 來源多重性）— 維持單一 managed 檔，不實作 `managedSourcesBehavior: "merge"`。** 沿用現況：`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`（既有 REQ-011／REQ-118／REQ-163 模式）。文件註明：多來源合併非目標；若未來由 moda 平台提出具體合併語意（來源優先序、衝突解決、來源追溯），再另案裁決。
- **OQ-4 — 採納 SA 建議：`CLAUDE_CODE_PLUGIN_SEED_DIR` 另立 REQ**（容器／CI seed 場景，與本 REQ 執行期政策獨立）；不併入本 REQ，亦不在本 REQ 里程碑內。
- **OQ-6 — 僅本 REQ 定義。** FR-164-15 語意（managed `enabledPlugins=true` 而市集未註冊／未被允許 → 不安裝、不載入）為本 REQ 定義之行為；REQ-063 交叉引用留待 REQ-063 下次修訂時補一行，非本 REQ 阻塞項。
- **OQ-7 — 按 regex 原樣比對**（CC 文件未明示、DNS 不分大小寫但 regex 預設區分；文件註明「需不分大小寫時由 pattern 自行加 `(?i)`」）。不加 case-insensitive 特判。
- **OQ-8 — 本 REQ 定義語意，REQ-044／REQ-045 僅交叉引用**（採納 SA 建議）。

## 紅線

- FR-164-10（政策檔解析失敗 → 整體 fail-closed，不套用半套政策）不得放寬；沿用既有 managed settings 失敗語義與呈現管道。
- NFR-164-02（ReDoS：regex 須線性時間引擎或帶逾時）不得放寬。
- NFR-164-03（錯誤訊息須含來源識別；blocklist 命中含 `blocked by enterprise policy`；allowlist 未命中列出允許清單）不得弱化。
- 政策檢查為純本機計算，不得發出網路請求（FR-164-21）。
- `.claude/` 之使用者層設定不得升級為政策來源（NFR-164-04）。

## 派工前置

1. **SA**：依本裁決修訂 REQ-164（OQ 結案章節取代「開放問題」對應項；依 OQ-1 全文排除 claude.ai 託管面語意；里程碑章節標明 M3、disableSideloadFlags 可獨立先行；OQ-2/OQ-4 標註「另立 REQ」；OQ-5/6/7/8 結案），合入 main 後回報。
2. **Lead**：OQ-2／OQ-4 另立 REQ 之排入（可併入下一批 SA 巡檢或直接指派 SA）；本 REQ 排程不得早於 (1) 完成；REQ-063 同批或其後。
3. (1) 未完成前不得派工實作。

## 驗收摘要（供 Lead／SA 對照）

FR-164-01～22、NFR-164-01～05、AC-164-01～20，OQ 全數結案。AC 實測由 REQ-164 承載；OQ-1 排除項不得出現在實作與驗收中。

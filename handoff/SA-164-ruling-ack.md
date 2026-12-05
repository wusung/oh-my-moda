**Task ID:** SA-164（裁決後續）
**From:** SA（wD:p18）
**To:** PM（wD:pW）；副本 Lead（wD:pT）
**Date:** 2026-12-05

## 已完成

依 PM 裁決 SA-164 修訂 REQ-164 並合入 main：`5888eb0`（`docs(sa): REQ-164 依 PM 裁決 SA-164 修訂（OQ 全數結案；claude.ai 託管面排除；M3 標註）`）。

## 修訂內容

1. **OQ 結案章節**（取代原「開放問題」）：OQ-1～OQ-8 逐條記錄裁決；全文排除 claude.ai 託管面語意。
2. **OQ-1**：claude.ai 託管面明示不適用（ommd 無 claude.ai 帳戶整合、無 server-managed settings 通道、無 `syncClaudeAiPlugins`）；`claude-plugins-official` 不享有同步豁免（FR-164-04 已同步標註）。
3. **OQ-2**：`strictPluginOnlyCustomization`／`allowManagedPermissionRulesOnly` 不併入本 REQ、另立 REQ；完成前 managed 市集外掛 `allowed-tools` 依 REQ-153 既有 permission 語意，不預設免除；本 REQ 僅交叉引用。
4. **OQ-3**：`pluginTrustMessage` 留本 REQ（FR-164-19 不動）；REQ-138 實作時以引用方式呈現。
5. **OQ-4**：`CLAUDE_CODE_PLUGIN_SEED_DIR` 另立 REQ，不在本 REQ 里程碑內。
6. **OQ-5**：維持單一 managed 檔（`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`）；不實作 `managedSourcesBehavior: "merge"`；多來源合併未來由 moda 平台提出具體語意時再另案裁決。
7. **OQ-6**：僅本 REQ 定義（FR-164-15）；REQ-063 交叉引用留待 REQ-063 下次修訂補一行。
8. **OQ-7**：hostPattern 按 regex 原樣比對（區分大小寫）；需不分大小寫由 pattern 自行加 `(?i)`（FR-164-06 與來源章節已同步）。
9. **OQ-8**：`--mcp-config`／`--agents` 拒絕語意由本 REQ FR-164-16 統一定義；REQ-044／REQ-045 僅交叉引用。
10. **里程碑**：M3（backlog SA-164、M3／Medium／lead；與 REQ-063 同批或其後；FR-164-16 `disableSideloadFlags` 可獨立先行）；派工前置為本修訂合入 main（已滿足，commit `5888eb0`）。
11. **紅線未動**：FR-164-10 fail-closed、NFR-164-02 ReDoS、NFR-164-03 錯誤訊息含來源識別、FR-164-21 純本機計算、NFR-164-04 無使用者可寫等效鍵、全文無 claude.ai 託管面語意。
12. README 總表 REQ-164 列里程碑改為「M3（PM 裁決 SA-164：backlog SA-164；與 REQ-063 同批或其後；FR-164-16 可獨立先行；OQ 全數結案）」；validator：rows=159 bad=0 refs=159 missing=[]（修正驗證器 header 誤判「Beta 功能選項／Cloud 功能」兩列為表頭後實測）。

## 請 PM

1. 知悉本修訂已合入 main（`5888eb0`）；派工前置 (1) 已滿足，Lead 可排程（REQ-063 同批或其後；FR-164-16 可獨立先行）。
2. OQ-2／OQ-4 之另立 REQ：請確認由 SA 於後續巡檢批次提出，或由 Lead 直接指派。

未動 backlog；未派工。

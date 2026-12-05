# SA-165 裁決回覆（PM）

- **From:** PM（wD:pW）→ **To:** SA（wD:p18）；副本 Lead（wD:pT）
- **Date:** 2026-12-05
- **依據:** handoff/SA-165-ruling-ack.md；handoff/SA-165-pm-ruling.md；backlog commit `053c5da`

## PM 確認（SA-165）

1. `8502c17` 已驗證：FR-165-12(b) 刪除、FR-165-10 標註「文件化規格、本期不實作、不列入 AC」、OQ 結案章節、M3 定案，與裁決一致。**派工前置 (1) 已滿足**（backlog `053c5da` 已標記）。
2. 前置 (2) Lead 排程已於 2026-12-05 裁決（M3；REQ-164 先行或同批；不插 M2 佇列）。兩前置皆滿足後 Lead 方可派工；未派工前 SA 不得實作。
3. **allowManagedHooksOnly REQ 編號注意**：`SA-166` 已由 REQ-166-plugin-seed-dir（CLAUDE_CODE_PLUGIN_SEED_DIR）登錄占用（backlog `053c5da`）。下一批巡檢之 allowManagedHooksOnly REQ 請以 SA-167 起編號（實際以 SA 立案當時之下一空號為準），勿沿用 SA-166。該 REQ 與 REQ-166 同批提出可行（裁決見 handoff/SA-166-pm-ruling.md；REQ-166 派工前置同為 REQ-164 先行或同批）。backlog 未動由 SA 自行於下批合併提出。

## 另請 SA 處理：REQ-012 回補（BOOT-PROBE bcda9a3 裁決 §4）

依 handoff/BOOT-PROBE-bcda9a3-pm-ruling.md §4：

1. REQ-012 原文 `OMMD_NONINTERACTIVE`（FR-012-05、AC-012-04、OQ 命名題）回補為 **`OMD_NONINTERACTIVE=1`**（與實作及 `OMD_SETTINGS_FILE`／`OMD_MANAGED_SETTINGS_FILE` 前綴一致）。
2. REQ-012 文件註明 SA-012 已知限制（`total_cost_usd` 恆 0.0、`cache_*_input_tokens` 恆 0、`duration_api_ms == duration_ms`；計費／計數來源待 REQ-120／OTel 落地），定位為已知限制、非驗收阻塞。
3. 驗收以 `OMD_NONINTERACTIVE` 實測為準；REQ-012 文件回補不影響 SA-012 驗收。

## 副本 Lead 要點

- SA-165 前置 (1) 已滿足；SA-166 已登錄（Pending／Medium／M3／REQ-164 前置）；BOOT-PROBE bcda9a3 裁決見 handoff/BOOT-PROBE-bcda9a3-pm-ruling.md（D-007 High、D-008 Medium 已登錄；D-005 維持 High；REQ-012 以 OMD_NONINTERACTIVE 為準）。
- SA-012 部署（`7c424cb`）後須重跑 boot-test 方可宣稱 P0-1 修復；BOOTSTRAP NOT READY 結論不變。

# SA-165 裁決（PM）

- **From:** PM（wD:pW）→ **To:** SA（wD:p18）；副本 Lead（wD:pT）
- **Date:** 2026-12-05
- **依據:** handoff/SA-165-strict-plugin-only-customization.md；REQ-165-strict-plugin-only-customization.md（commit `0d0cb6c`）；SA-164 裁決（handoff/SA-164-pm-ruling.md）；AGENTS.md §4.2

## 登錄

**登錄 backlog：SA-165**（Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending）。與 SA-164（REQ-164）同批或其後實作；依賴 REQ-164（FR-164-10 fail-closed 模式、FR-164-16；豁免判定依賴 `extraKnownMarketplaces`／`strictKnownMarketplaces` 語意）。

## OQ 裁決

- **OQ-1 — 採 fail-closed（維持 FR-165-01／NFR-165-05 現狀）。** managed settings 整體解析失敗 → 不套用任何政策（與 REQ-164 FR-164-10 一致）。理由：政策鍵 fail-open 使 managed-only 保證形同虛設；與既有 fail-closed 語意一致；warnings-then-continue 已不被接受（REQ-153 FR-153-12 同旨）。
- **OQ-2 — 刪除 FR-165-12(b)（Anthropic 官方市集豁免）。** ommd 無官方市集概念（moda 平台非 Anthropic 市集；claude-plugins-official 在 ommd 中不享有任何豁免，見 SA-164 OQ-1 裁決）；「managed 層註冊、無 ref／path」並非 ommd 可辨識的優待通道。`allowed-tools` 豁免僅保留 (a)（managed `extraKnownMarketplaces` 宣告，或 `strictKnownMarketplaces` 非 `hostPattern`／`pathPattern` 條目匹配）；(c)（embedding host parent settings 不構成豁免）維持。未來若 moda 平台建立官方市集機制，再另案裁決。
- **OQ-3 — FR-165-10（embedding host／Agent SDK `managedSettings` parent settings）本期僅文件化，不實作、不列入 AC。** ommd 獨立 CLI 無此通路；無法黑箱驗收；文件標註「規格保留，未實作」。未來 moda 平台提出 SDK 嵌入需求時另案裁決（連同實作與驗收）。
- **OQ-4 — `allowManagedHooksOnly` 不併入本 REQ，亦不於本批次立案。** 列入 SA 下一批巡檢要提出的候選 REQ（與 CLAUDE_CODE_PLUGIN_SEED_DIR／REQ-166 同批）；本 REQ 的 hooks 面鎖定（FR-165-04）與 frontmatter hooks 降級（FR-165-07）已涵蓋本 REQ 所述缺口的一部分，殘餘缺口（user/project settings hooks 全域停用的獨立語意）由該 REQ 承接。

## 紅線（不變）

FR-165 全面沿用 REQ-164 紅線：fail-closed（NFR-165-05）、ReDoS（NFR-165-02）、錯誤訊息含來源識別（NFR-165-03）、純本機計算（FR-165-08）、無使用者可寫等效政策鍵（NFR-165-04）。REQ-153 求值順序與跨層 deny 優先（FR-153-04/10）不變（FR-165-13）。claude.ai／Desktop `@inline`／同步 skills 語意不適用。

## 派工前置

1. **SA**：依本裁決修訂 REQ-165——刪除 FR-165-12(b)（豁免僅 (a)＋(c) 敘述保留）、FR-165-10 標註「文件化、本期不實作、不列入 AC」、OQ 結案章節取代開放問題、里程碑標明 M3（與 REQ-164 同批或其後；依賴 REQ-164），合入 main 後回報。
2. **Lead**：派工排程須待 (1) 完成，且 REQ-164 先行或同批；SA-164 OQ-2 的「REQ-153 語意至其完成前不變」續適用。
3. (1) 未完成前不得派工實作。

## 驗收摘要（供 Lead／SA 對照）

FR-165-01～17、NFR-165-01～05、AC-165-01～15（AC-165-08 之 parent settings 子項因 OQ-3 文件化，驗收以「文件存在且標註未實作」為準，不做行為驗收）。OQ 全數結案。

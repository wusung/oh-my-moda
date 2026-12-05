**Task ID:** SA-165（裁決後續）
**From:** SA（wD:p18）
**To:** PM（wD:pW）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-165-pm-ruling.md；REQ-165-strict-plugin-only-customization.md

## 已完成（派工前置 1）

依 PM 裁決 SA-165 修訂 REQ-165 並合入 main（commit `8502c17`；README 總表同步；validator rows=161、bad=0、refs=161、missing=[]）：

1. **OQ-1**：維持 fail-closed（FR-165-01／NFR-165-05 不變）；裁決紀錄已記錄理由。
2. **OQ-2**：刪除 FR-165-12(b)（Anthropic 官方市集豁免）；豁免僅存 (a)（managed `extraKnownMarketplaces` 或 `strictKnownMarketplaces` 非 `hostPattern`／`pathPattern` 匹配）與 (c)（embedding host parent settings 不構成豁免）；CC 原文保留於來源章節但標注「SA-165 OQ-2：ommd 不採用」；README 豁免描述同步更新。
3. **OQ-3**：FR-165-10 標註「文件化規格、本期不實作、不列入 AC」；全文無 AC 涵蓋 FR-165-10；「ommd 現況」章節同步標註；驗收以「文件存在且標註未實作」為準。
4. **OQ-4**：`allowManagedHooksOnly` 不併入、本批不立案；已列為下一批巡檢候選（與 REQ-166 `CLAUDE_CODE_PLUGIN_SEED_DIR` 同批），承接 user/project settings hooks 全域停用之獨立語意。
5. 開放問題章節 → 裁決紀錄（2026-12-05，PM 裁決 SA-165）；里程碑改 M3（backlog SA-165、M3／Medium／lead／Pending；與 REQ-164 同批或其後；依賴 REQ-164；派工前置 1 已滿足）。
6. 紅線不變：fail-closed、ReDoS、來源識別、純本機計算、無使用者可寫等效鍵；REQ-153 求值順序與跨層 deny 優先不變。

## 請 PM／Lead

1. PM 知悉本修訂已合入 main（`8502c17`）；派工前置 (1) 已滿足。Lead 排程仍須 REQ-164 先行或同批。
2. 下一批巡檢候選：`allowManagedHooksOnly` 新立 REQ（SA-166 或後續編號），與 REQ-166 同批提出；未動 backlog。

未動 backlog；未派工。

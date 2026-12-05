**Task ID:** SA-165（新立 REQ；SA-164 OQ-2 另立 REQ）
**From:** SA（wD:p18）
**To:** PM（wD:pW）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-164-ruling-ack-reply.md（PM：OQ-2／OQ-4 另立 REQ 由 SA 於下一批 SA 巡檢批次提出，不另開立項單，Source=sa）

## 新增

REQ-165：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-165-strict-plugin-only-customization.md`
已合入 main（commit `0d0cb6c`，含 README 總表 +1 列；validator rows=160、bad=0、refs=160、missing=[]）。

涵蓋：
1. `strictPluginOnlyCustomization`（managed only；`true` 或 `["skills","agents","hooks","mcp"]` 子集；未知 surface 忽略不報錯；四面被鎖來源／保留來源逐字對齊 CC 2026-12-05 讀取；skills-directory 外掛任一面鎖定即停載；frontmatter hooks 停跑時 `allowed-tools` 預核准失效，`context: fork` 與無 hooks 之 skill 例外）。
2. `allowManagedPermissionRulesOnly`（managed 成為 allow/ask/deny 唯一來源；user/project/local/`--settings` 與 `--allowedTools` 忽略；always-allow 隱藏且不存新規則；`--disallowedTools` 與 session deny/ask 照常含 mid-session reload；embedding host parent settings 視為 managed 但 allow／`additionalDirectories` 丟棄、deny/ask 保留（`!` Read/Edit pattern 除外）；`allowed-tools` frontmatter 忽略依 v2.1.282+／v2.1.284+ 來源範圍；豁免＝managed `extraKnownMarketplaces`、`strictKnownMarketplaces`（非 `hostPattern`／`pathPattern`）、無 `ref`／`path` 官方市集、managed/bundled skills；`disallowed-tools` 一律生效；不觸及 MCP allowlist）。
3. claude.ai／Desktop `@inline`／同步 skills 等豁免明示**不適用**（ommd 無 claude.ai 整合）。
4. 紅線對齊 REQ-164（fail-closed／ReDoS／來源識別／純本機計算／無使用者可寫等效鍵）；REQ-153 求值順序與跨層 deny 優先不變（FR-165-13 介接）；REQ-164 FR-164-10 fail-closed 模式複用。
5. claude.ai 相關條款全部標註不適用；`allowManagedHooksOnly`／`allowManagedMcpServersOnly` 明列於範圍外。

## 請 PM

1. 登錄 backlog（建議 Source=`sa`，ID 自訂，如「REQ-165」；Priority／里程碑建議 M3、與 REQ-164 同批或其後——OQ-2 裁決原文）。
2. 裁決 OQ-1～OQ-4：
   - OQ-1：兩鍵解析失敗是否 fail-closed（目前 FR-165-01／NFR-165-05 採 fail-closed，與 FR-164-10 一致）？
   - OQ-2：FR-165-12(b) 官方市集豁免——ommd 無官方市集概念時，該條目是否刪除？
   - OQ-3：FR-165-10 embedding host（Agent SDK `managedSettings`）語意是否納入本期，或僅文件化？
   - OQ-4：`allowManagedHooksOnly` 是否同批立 REQ（hooks 面僅靠本 REQ 的 skills/agents/hooks 鎖仍有缺口：user/project settings hooks 僅在 hooks 面鎖定時停跑——本 REQ 已涵蓋 hooks 面；剩餘的是 allowManagedHooksOnly 的獨立語意）？
3. 未裁決前不派工；REQ-153 語意維持至本 REQ 完成（重申 PM 裁決）。

OQ-4（`CLAUDE_CODE_PLUGIN_SEED_DIR`）後續將另以 REQ-166 提出（同屬 PM 授權之下一批巡檢批次），本單不涉及。

未動 backlog；未派工。

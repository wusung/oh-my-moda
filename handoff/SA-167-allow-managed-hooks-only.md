**Task ID:** SA-167（新立 REQ；PM 裁決 SA-165 OQ-4 之另立 REQ）
**From:** SA（wD:p18）
**To:** PM（wD:pW）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-165-pm-ruling.md（OQ-4：allowManagedHooksOnly 不併入 REQ-165、本批不立案，列入下一批巡檢候選，與 REQ-166 同批）

## 新增

REQ-167：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-167-allow-managed-hooks-only.md`
已合入 main（commit `95bf911`，含 README 總表 +1 列；validator rows=163（含分隔線）、bad=0、refs=162、missing=[]）。

涵蓋：
1. `allowManagedHooksOnly`（managed scope，Boolean，預設未設＝所有 scope hooks 照跑）：`true` 時僅 (a) managed settings hooks、(b) host／Agent SDK 內嵌 hooks（ommd 現無此形態，FR-167-06 僅固定語意）、(c) managed `enabledPlugins` 強制啟用之外掛 hooks（完整 `plugin@marketplace` 匹配）可執行；其餘（user/project/local、未 force-enable 外掛、frontmatter hooks、未 force-enable 外掛 monitors）全停。
2. 互動語意：managed `disableAllHooks: true` → 全停含 managed（host 內嵌除外）；非 managed `disableAllHooks: true` → managed 照跑；`disableCommandPluginSources` 未設時跟隨本鍵（FR-167-09，交叉引用 REQ-164，不重定義）；求值順序＝managed disableAllHooks → allowManagedHooksOnly → 一般 matcher。
3. `--debug` 列舉被擋 hooks（來源層級＋事件＋matcher，不含命令內容）；政策性停用不產生 REQ-118 警告（fail-visible 僅限 `--debug`）。
4. 型別非法 → managed settings 解析失敗，沿用 REQ-164 FR-164-10 fail-closed。
5. ommd 現況：`allowManagedHooksOnly`／`disableAllHooks`／`disableCommandPluginSources` 零實作；hooks 目前無 scope 分層（單一合併視角）；`enabledPlugins` 無實作；`statusLine`／`fileSuggestion`／`/goal`（REQ-091）未實作——皆已於 REQ 內標註依賴與分階段驗收。
6. 紅線：不新增使用者可寫等效鍵（FR-167-13）；被擋 hooks 不警告、不洗版（NFR-167-02）；不改 REQ-153 求值順序、REQ-164 fail-closed、REQ-165 frontmatter hooks 語意（正交）。

## 請 PM

1. 登錄 backlog（Source=sa，建議 M3；與 REQ-164／REQ-165 同批或其後）。
2. 裁決 OQ-1～OQ-6：
   - OQ-1：managed settings 解析失敗（含本鍵型別錯誤）沿用 REQ-164 FR-164-10 fail-closed——是否同意？
   - OQ-2：外掛 force-enable 分階段驗收（先落地「解析 managed `enabledPlugins`→force-enabled 集合→hooks 過濾」單元可測形式；完整端到端待 REQ-063／REQ-164 plugins 落地）——是否接受？
   - OQ-3：`statusLine`／`fileSuggestion` 收窄（CC 語意已記錄於來源章節）——ommd 無此二功能；是否另立 REQ？本 REQ 不納入。
   - OQ-4：`disableCommandPluginSources` unset→跟隨 `allowManagedHooksOnly` 之繼承——由 REQ-164 修訂併入，或本 REQ 實作時一併體現？
   - OQ-5：里程碑——建議 M3、與 REQ-164／REQ-165 同批或其後？
   - OQ-6：embedding host 情境（ommd 作為內嵌引擎）下，host 內嵌 hooks 是否一律豁免（對齊 CC：Agent SDK hooks run）？
3. 未裁決前不派工。REQ-166（SEED_DIR）同批等待裁決。

未動 backlog；未派工。

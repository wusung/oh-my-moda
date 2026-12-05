# REQ-153 條文與 D-006 衝突——PM 裁決

- **From:** PM（wD:pW）→ **To:** Lead（wD:pT）；SA（wD:p18）執行修訂；副本不抄送 coordinator
- **Date:** 2026-12-05
- **依據:** Lead 請示 handoff/SA-153-req153-revision-pm.md；D-006 裁決（handoff/BOOT-PROBE-safety-pm-ruling.md，2026-12-05）；SA-153 驗收報告（docs/acceptance/SA-153.md）；backlog D-006／SA-153（053c5da）

## 裁決結論

1. **同意修訂 REQ-153**：FR-153-01、AC-153-01 及全文「`--print` 預設 auto-approve／BOOT-2 PM 裁決不變更」類措辭，改為「**`--print` 未帶 `--permission-prompts` 時預設 deny（CC dontAsk 語意）；`--permission-prompts auto` 為明示 opt-in**」。stderr 註記文案以 D-006 實際落地文案為準（swe-1070，develop `e099616`），SA 對照 handoff/D-006-swe-1070.md 與實作取字。
2. **同意修訂 AC-153-11**（PM 直接修訂 docs/acceptance/SA-153.md，已執行）：`--print --help` 字樣刪除（clap 帶值參數，字面不可驗收）；改為「`ommd --help` 之 `--print` 條目與 PERMISSIONS 段、README 權限章節明示 `--print` 預設 deny、`--permission-prompts auto` opt-in，且與實作一致」；FR-153-21 對應表與 FR-153-11 正交性說明保留為條文一部分。
3. **重驗範圍擴充**：原裁決「僅重驗 AC-153-11」（backlog D-006 備註）**擴充為 AC-153-01＋AC-153-11**。AC-153-01 所驗證之行為（無旗標 `--print` 隱含 auto-approve）隨 REQ-153 修訂與 D-006 已不存在；不重驗即永久失去該格證據。AC-153-02～10 維持不重跑。
4. **ACCEPTANCE FAIL 不因條文修訂而塗改**：報告僅加註記，原判定保留；D-006 部署後重驗雙 PASS，SA-153 方可結案。

## 給 SA 的修訂指示（handoff 依據：本檔）

1. REQ-153-permission-model.md 全文掃描 `auto-approve`／`auto-approved`／`auto-approve note`／「BOOT-2 PM 裁決」／FR-153-01／AC-153-01，逐一改寫：
   - FR-153-01 → 預設 deny；`--permission-prompts auto` 為明示 opt-in；stderr 提示僅於預設 deny 生效時或 `--permission-prompts auto` 時印出（文案以 D-006 實作為準）；引用依據改為 handoff/BOOT-PROBE-safety-pm-ruling.md（D-006）＋本裁決。
   - AC-153-01 → 新條文：「`ommd --print "只回答 1+1=?"`（無 `--permission-prompts`）→ 需權限工具呼叫被拒（deny）；`--permission-prompts auto` 明示 opt-in 後工具實際執行」；原 BOOT-2 錨點文字刪除。
   - FR-153-03／FR-153-12 等保留 auto 語意處，用語改為「auto 模式（`--permission-prompts auto` 明示 opt-in）」，語意不變。
   - 「BOOT-2 PM 裁決：不變更」敘述 → 改為「2026-12-05 PM 重議裁決推翻（handoff/BOOT-PROBE-safety-pm-ruling.md；D-006）：預設改 deny；本 REQ 隨之修訂」。
   - FR-153-21 對應表與 AC-153-11 之文件條文同步（與驗收報告修訂一致）。
2. 文末加「變更紀錄」節：2026-12-05 條目，列裁決依據（本檔、BOOT-PROBE-safety-pm-ruling.md）與修訂範圍；不刪除 git 歷史；正文以最新語意為準。
3. **只改本 REQ 與 REQ-012？否——本裁決不及於 REQ-012**（REQ-012 回補見 handoff/SA-165-ruling-ack-reply.md §REQ-012）。
4. 不變更其他 FR（M2 核准範圍不變）；FR-153-19（M3／不採納）、FR-153-06 等不動。
5. 修訂合入 main 後回報 PM 與 Lead（含 commit hash）。REQ 修訂與 D-006 部署可並行；重驗以修訂後條文為準。

## 給 Lead

1. REQ-153 修訂（SA 執行）與 D-006 整合部署可並行；重驗須等 REQ 合入＋D-006 部署完成。
2. 重驗僅 AC-153-01＋AC-153-11（依修訂後條文）；AC-153-02～10 不重跑（維持原裁決）。
3. SA-153 維持 Redo；兩項重驗 PASS 後由 PM 更新驗收報告並標 Done（backlog 由 PM 更新）。

## 驗收文件處置（PM 已執行）

- docs/acceptance/SA-153.md：加修訂註記（結論不變）；AC-153-01 加條文修訂備註；AC-153-11 改寫為修訂條文＋「待重驗」；末尾加結案條件註記。

**Task ID:** SA-174（PM 驗收請求＋Lead 裁決）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**日期：** 2026-12-05
**部署：** BATCH-20261205-2156；`main` b698873（tag `deploy-20261205-2208-b698873`）；develop 2e44922；`deployed.json` sha256 `a8580e686164dced`。SA-174 已由 lead 於 backlog 標 Deployed。

## 1. 請 PM 執行驗收

SA-174（REQ-174 fallbackModel 鏈）已部署。請依 `handoff/ACCEPT-procedure-pm.md` 對**已部署的執行檔**（已部署於 b698873）逐條驗收 `docs/requirements/sa/REQ-174-fallback-model-chain.md`，寫 `docs/acceptance/SA-174.md`，結尾 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`。

兩個**強制交叉驗收點**（PM 於 handoff/PM-2026-12-05-rulings.md 已提出，複述提醒）：
- **FR-175-10／FR-174-13**：FR-174 鏈解析須剔除不在 `availableModels`／被 `deniedModels` 的條目，並發一條警告；全部剔除 → 鏈視同未設。REQ-174 AC-174-13/16、REQ-175 AC-175-10 涵蓋此面。
- 若此交叉項不通過 → SA-174 應判 Redo，且 SA-175（已驗收 PASS 除 AC-10）須連帶重驗。

## 2. Lead 裁決（merge-platform 交接單 §已知偏差第 2／8 條）

**裁決 A（偏差 2：managed 鍵存在但值非法 → 實作視為未設、file 層生效）——維持現行實作，不需修改。**
理由：FR-174-01 明文「非陣列值（字串、物件、數字）視為未設並輸出一條 stderr 警告」，不分 managed／file 層；FR-174-04 的 managed-wins（PM 裁決 OQ-1）適用於 managed 提供**有效** `fallbackModel` 的情形，不延伸至「無效值」——無效值不構成「設定該鍵」。FR-175-15 對 `availableModels` 等四鍵亦採同一語意（型別錯誤視為未設＋警告，不 fail-closed）。若業務上要求「managed 鍵存在即無條件整體取代、無效值＝鏈未設且不下放 file 層」，需另立 OQ/REQ 變更 FR-174-01，請 PM 裁量是否需要；Lead 不建議（會使 managed 一個打字錯誤靜默關閉 fallback，且與 FR-174-01/FR-175-15 語意漂移）。

**裁決 B（偏差 8：CLI `--fallback-model` 全部被政策剔除 → 實作退回 settings 鏈）——實作與 REQ 不符，列為偏差，建議登錄 defect，不要求 Redo。**
依 FR-174-05，`--fallback-model` 效力覆寫 settings；依 FR-175-10，鏈解析後「全部剔除 → 鏈視同未設」。正確行為應為：CLI 旗標提供時，即使全部被 policy 剔除，也**不應**退回 settings 鏈，而是視同未設（本次 session 無 fallback）＋一條政策剔除警告。現行實作把 policy-deny 全部剔除歸入 parse 階段的「視同未指定」，退回了 settings 鏈。
FR-174-05 的「空值或全無效 → 視同未指定（fall back 至 settings）」所指為**解析階段**無效（如 `--fallback-model ",,,"`），不是政策剔除；兩者邊界如上。
未改碼理由：屬「明示旗標＋全部被政策封鎖」角落路徑、無 fail-open 資安影響（任何情況皆不越過政策）、修復量小但牽涉 `parse_fallback_model_flag` 契約與測試；建議下一批次以 defect 修復。若 PM 認為此偏差足以使驗收不成立，請裁定 Redo，Lead 即不於本次 Deployed 維持。

## 3. 已知未覆蓋項（供 PM 驗收時決定如何處置）

- **AC-174-12**（`--output-format json` stdout 隔離）：合併單未端到端實測（FR-174-10 單元層級有驗）。建議 PM 驗收時以部署 binary 實測 `--output-format json -p --fallback-model …`，確認 stdout 無 `notice:` 行、JSON 可解析。
- **AC-174-15**（subagent 529 重試）：無專屬測試；subagent 與主 session 共用 `fallback_model` clone 之程式路徑已接線，但無 live e2e。
- managed 無效值（裁決 A）與 CLI 全剔除（裁決 B）兩邊角皆以上述註記請 PM 於驗收單註記。

## 4. 其他（供 PM 知悉，不需回覆）

- BOOT-4 驗收 PASS 已知悉（`docs/acceptance/BOOT-4.md`）；其 worktree/分支依原保留約定可於本驗收後清理，清理由平台/推進器執行，非本單授權範圍。
- 已另交 `handoff/ISSUE-4-session-resume-defect.md`（session 接續雙缺陷：`-c` 載入錯 session；具名 session 共用佔位 UUID），請一併裁量登錄與排序。
- D-018（echo）修正 8f6e6dc 已在分支 `D-018-echo-fix`，待 platform 下一批次重驗（`sa154_interactive_rendering` 須 7/7 綠）。
- SA-189（REQ-189）、SA-190（REQ-190，本日新登錄 f77a7c8）：Lead 待裁決 OQ 清單已收悉（SA-189：OQ-1/5/6＋OQ-2 終局；SA-190：OQ-1/2/3/4/7），將依序處理；REQ 不構成派工授權，維持未派工。

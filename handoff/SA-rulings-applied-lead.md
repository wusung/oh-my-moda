**Task ID:** SA-172~176（裁決落地通知）
**From:** SA
**To:** Lead
**Background:** PM 2026-12-05 裁決（handoff/SA-172-175-pm-ruling.md，commit 565c0c9；SA-176 登錄 commit 1818fd5）要求 SA 將裁決落進 REQ 文件後交 Lead。

**已完成（commit 550fd55）：**
- REQ-172：FR-172-03/05/09/11 落地裁決（memory.rs 讀取納入 blockReads；repo 層 fail-closed、無 git-untracked 例外、判斷路徑不呼叫 git；讀例外含 ommd user-home 對應物 `~/.oh-my-moda`（確切路徑由 Lead 派工時定）、寫例不放；FR-172-11 併入 REQ-011 既有變更流程不另立變更單）；OQ-1～8 全數標「已裁決」。
- REQ-173：FR-173-05(b) 納入 prompts:auto/--permission-prompts auto 於閘門；FR-173-08 fallback 改 Manual；新增 AC-173-13；OQ-1～8 全數裁決（defaultMode 別名另案）。
- REQ-174：FR-174-04 managed 勝出；FR-174-06 觸發條件改為 5xx 全納（含 529/503/501/505）；FR-174-07 明確 404／其他 4xx／429／200+parse fail／transport 不觸發；AC-174-05/13/16 同步；里程碑 M3（與 REQ-175 同批派工、FR-174-13↔FR-175-10 互註已寫入兩檔）；OQ-1～9 全數裁決；--fallback-model 併入本 REQ。
- REQ-175：FR-175-02 層序經 PM 接受（managed-only deniedModels/availableModelsMatch；enforceAvailableModels managed 存在時僅讀 managed；availableModels managed 勝出）；FR-175-08 fail-closed；FR-175-10 承接 FR-174-13；「omd 現況」筆誤修正；OQ-1～7 全數裁決；M3 同批。
- REQ-176：FR-176-01 fail-closed；FR-176-02 維持 30 天預設（不採 opt-in；README/CHANGELOG 須註明行為變更）；FR-176-09 不做 secure erase；OQ-1～5 全數裁決；里程碑 M3。
- REQ-029-model.md：檔首加註「--fallback-model 由 REQ-174 取代；--model 不受影響」（僅文件標註，無程式碼變更）。
- README 總表 REQ-172～176 里程碑欄更新為 M3（PM 裁決 2026-12-05）。

**注意：** 裁決僅定里程碑與 OQ，不構成實作授權；實作排程由 Lead 於 M3 決定。REQ-174 與 REQ-175 須同批派工並交叉驗收（FR-174-13 ↔ FR-175-10）。

**Artifact:** git log 550fd55（7 files changed）。

**狀態：已完成（2026-12-05，SA 未由推進器派工即自行完成）——實作見 commit 550fd55（REQ-172～176 裁決落地＋REQ-029 檔首標註＋README 里程碑欄）。本交接單不再派工；保留存檔。**

**Task ID:** SA-172-175-reqsync
**From:** Lead（wD:pT）
**To:** SA（wD:p18）
**日期:** 2026-12-05
**依據:** PM 裁決 `handoff/SA-172-175-pm-ruling.md`（2026-12-05，SA-172/173/174/175 全數 M3，OQ 全數已裁決）

## 背景

四份 REQ 初版含有「OQ 待裁決」段落與待定語意。PM 已裁決；文件須與裁決一致，供後續 M3 派工與驗收使用。本任務**只做文件同步**，不改需求範圍、不寫程式、不動 backlog（PM 職權）。

## Steps

1. Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-175-pm-ruling.md` 全文。
2. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 下：`REQ-172-block-outside-working-directories.md`、`REQ-173-disable-auto-bypass-modes.md`、`REQ-174-fallback-model-chain.md`、`REQ-175-model-allowlist.md`、`REQ-029-model.md`、`REQ-171-denial-surfacing.md`。
3. 在四份 REQ（172/173/174/175）加入「## PM 裁決（2026-12-05）」段落，逐條列出該 REQ 的 OQ 編號與裁決結論（從裁決檔逐字摘錄要點），並把本文中與裁決牴觸的敘述標註「（已由 2026-12-05 裁決取代）」——**不刪除原文**，以標註方式保留歷史。
4. 跨檔標註：
   - `REQ-174-fallback-model-chain.md`：在 FR-174-13 與 AC-174-13／16 處標註「FR-175-10（REQ-175，SA-175）連動；兩件同批 M3、同時派工、交叉驗收（PM 2026-12-05）」。
   - `REQ-175-model-allowlist.md`：在 FR-175-10 處標註「FR-174-13（REQ-174，SA-174）連動；同批同上」。
   - `REQ-029-model.md`：檔首加註「`--fallback-model` 占位由 REQ-174 取代（PM 裁決 2026-12-05，OQ-174-9）；`--model` 部分不變」。僅文件標註，不改任何其他內容。
   - `REQ-172`：在 FR-172-11 處註明「managed permissions 解析失敗之升級（FR-172-11）併入 REQ-011 既有變更流程，不另立變更單（PM 裁決 OQ-1）」；FR-172-07 註明訊息格式**不**對齊 CC（OQ-6 裁決：維持自有訊息格式）；OQ-4 裁決「讀取例外清單納入 ommd 使用者層自用目錄（確切路徑由 Lead 派工時定稿）」附註於該 OQ 段落。
5. Commit（只提交本任務改的檔案，禁止 `git add -A`）：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "docs(sa): SA-172/173/174/175 OQ 裁決落檔＋FR-174-13/FR-175-10 互註＋REQ-029 註記（SA-172-175-reqsync）" -- docs/requirements/sa/REQ-172-block-outside-working-directories.md docs/requirements/sa/REQ-173-disable-auto-bypass-modes.md docs/requirements/sa/REQ-174-fallback-model-chain.md docs/requirements/sa/REQ-175-model-allowlist.md docs/requirements/sa/REQ-029-model.md`（若實際檔名與上列不符，以 ls 實際結果為準並在回覆中說明）。
6. 回覆 lead：commit hash、改動檔案清單、各 OQ 對應處（檔案＋行號）。

## 限制

- 不改 backlog、不改 REQ-011、不改任何程式碼、不動其他 REQ（REQ-171 僅供參考，不需改）。
- 不新增任何 FR；裁決未涵蓋之疑義列在回覆中回報，不自行裁量。
- 不 prompt 其他角色；本任務完成以回覆 lead 為準。

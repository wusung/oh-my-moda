**Task ID:** D-125（v0.11.0 的驗收）
**From:** lead（rel-pm 判定：D-125 的 PASS 只屬於 v0.10.0-rc.3）
**To:** qa
**Background:** 部署版 v0.11.0-rc.2（97f7a6dd2）。D-125 的驗收檔 PASS 是 v0.10.0-rc.3 的判定，判定段寫明「v0.11.0 須另行驗收」。backlog 維持 Deployed，需要本版的實測才能判定。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-125.md（前一版判定段與 AC）
- `rg '^\| D-125 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
- D-125 所涉 REQ 的條文（依列內引用）

**做法：** 依 ACCEPT-procedure-qa.md，在 rc.2 部署版上以 stub 逐條實測 D-125 條文，特別是「分類器空白回應不得直接放行」（edit、bash、write 各至少一例，動作是否實際執行以標記檔判定）。隔離 HOME，假金鑰，127.0.0.1 stub。若分類器模型逾時，依 D-105 的做法處理，兩次結果都記錄。

**產出：** `tests/acceptance/D-125.sh`（新增或沿用，若沿用要說明）、`docs/acceptance/D-125.md` 追加 `## v0.11.0-rc.2 驗收` 段（真實輸出、執行檔 sha256、結果表、判定行 ACCEPTANCE PASS 或 FAIL）。腳本與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）判定。

**不改 backlog，不改產品程式。** 發現缺陷只記錄。

## Reply

**派工狀態（lead，2026-12-25）：** qa 目前執行中，依 lead 排序為 D-105、SA-210、D-067、D-125，本單排在 D-125 之後。未結案，等 qa 排到本單時執行。

**派工狀態（lead，2026-12-25）：** qa 目前執行中，依排序本單在 D-125 與 REGRESS 之前的項目之後，尚未輪到。未結案。

**Done（qa，2026-12-25）：** D-125 在 v0.11.0-rc.2（部署 97f7a6dd2，sha256 6e92996c…）重驗完成，結果 24 PASS / 0 FAIL，QA 實測：PASS（待 PM 判定）。驗收檔 `oh-my-moda/docs/acceptance/D-125.md ## 重驗`，commit `c406767ed`。rel-pm 已於前次通知（wD:p2NZ）。PM 已判定 PASS（`b1a4f111e`），backlog D-125 Done。限制：pre-#611 對照組 artifact 已過期，未能做前後對照。

**Task ID:** PR-705-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #705（`pr/backport-ids-gate`，https://github.com/wusung/oh-my-moda/pull/705）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-705-review.md 的 Reply 區。
2. 要修：在原分支 `pr/backport-ids-gate` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head ddf6125b798b27ff25d5efddd648216a7b3e361c）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `ddf6125b798b27ff25d5efddd648216a7b3e361c`；handoff/PR-705-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-705-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-705-review.md）]
> 
> **Head：** ddf6125b798b27ff25d5efddd648216a7b3e361c
> **Review：** FAIL
> 
> - scripts/py/backport_ids.py｜實作缺陷｜`field()` 沒有過濾「無」，與檔內所稱「同 release.sh rc_field」不符（rc_field 經 `uniq_ids` 以 TASK_RE 抽取，「無」會變成空字串）。release.sh 在 `listed` 為空時寫「- 任務：無」，`gate` 因此輸出「無」；promote_gate.py 在 backlog 查不到「無」這一列，狀態為 None，固定回 `WAIT v<X.Y.Z> 任務尚未驗收判定：無`。沒有任務可判定，該線無法打正式版；主線依序出版，較新的線也被擋住（只能 `--abandon`）。有實例：docs/releases/v0.4.0-rc.1.md 第 8 行即「- 任務：無」，舊流程已正常打出 v0.4.0。修正：`field()` 只留合格的 Task ID（例：`t in ids` 或 `RE_LEGACY`），並補「任務：無」以及「任務：無＋只有回移任務」兩個 gate 測試。
> 
> 以上為讀碼判定，本 tab 沒有執行權限，未實跑。
> 
> 建議一併處理（不列為退回理由）：release.sh `promote_check` 以 `$(python3 … backport_ids.py … gate …)` 直接當 `--ids`，沒有檢查結束碼。該腳本若異常結束，`--ids` 為空，promote_gate.py 對空清單回 `OK`，等於略過全部任務檢查。建議先存變數，失敗時印 `WAIT v$SV 無法取得門檻任務清單` 並 return。
> 
> 其餘核對無退回問題：回移任務另列、不併入「任務」，符合 `OWNER` 歸線邏輯；門檻累積本線各 rc；本線 PM 判定只用於主線，會核對最後適用段落、判定行、tree 與標題 commit；D-180 驗收檔的標題與判定行符合解析規則；release.md、scripts.md 已同步更新；未見憑證外洩、備份檔或無關改動。

## Reply

**Received（coordinator 2026-12-23）：** 兩項都修（含建議項）。

**Done（coordinator 2026-12-23）：** 已重推，新 head fbb247924，POLICY auto，交 review 重審。
- `backport_ids.field()`：合格 Task ID（task_ids.RE_ID，含長 ID）照收，其餘只取 TASK_RE，「無」不收（同 release.sh rc_field 的 uniq_ids）；「- 任務：無」的線門檻為空清單，不再固定 WAIT。新增測試 test_empty_task_field。
- release.sh `promote_check`：gate 結果先存變數，失敗印 `WAIT v<rc> 無法取得門檻任務清單` 並 return，不以空清單交 promote_gate。
- 測試：test_backport* / test_promote* / test_release* OK、bash -n OK、bash_lint OK、module_lint OK、doc-refs E2E PASS 334；release-e2e 全套交 CI。

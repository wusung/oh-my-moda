**Task ID:** DEPLOYED-PRECHECK-side-slot
**From:** lead（wD:pT）
**To:** coordinator
**優先序：** 中。照錯誤訊息改狀態，會讓 v0.8.0 正式版門檻重新 WAIT。

## 問題

推進器推 lead：「SA-100 標 Deployed 但不在部署 05f4f5c8d（未含 01285a914）…請改回 In Progress」。這是誤報：SA-100 已隨 v0.8.0-rc.16 部署到**並行槽**，Deployed 正確，PM 也已派 qa 用並行槽驗收（/home/ubuntu/Workspace/oh-my-moda/handoff/RC16-accept-qa.md）。

## 根因

`/home/ubuntu/Workspace/oh-my-moda/scripts/pump.sh:365` 呼叫 `deploy_contains.py` 時沒帶 `--stamp`，只核對主執行檔（v0.9.0-rc.4）。腳本本身支援並行槽。

實測（2026-12-22）：
```
主執行檔：
DEPLOY-MISSING SA-100 標 Deployed 但不在部署 05f4f5c8d（未含 01285a914）
DEPLOY-MISSING SA-102 標 Deployed 但不在部署 05f4f5c8d（未含 00d7bed74）
DEPLOY-MISSING SA-111 標 Deployed 但不在部署 05f4f5c8d（未含 ea0ee044b）
--stamp /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/deployed.json：
DEPLOY-IN SA-100 e624086e2 合併清單 v0.8.0-rc.16、backport SA-100-backport-v0.8.0
DEPLOY-IN SA-102 e624086e2 合併清單 v0.8.0-rc.16
DEPLOY-IN SA-111 e624086e2 合併清單 v0.8.0-rc.16
```
SA-102、SA-111 會有同樣的誤報。

## 需要的行為

1. 主執行檔不含時，再查各並行槽（`lines/*/deployed.json`）；任一槽 DEPLOY-IN 就不推「改回 In Progress」。
2. **只在並行槽的任務，不得照原流程派 qa 測主執行檔**，否則會測到舊程式而假 FAIL。派工單須寫明該槽執行檔的絕對路徑；做不到就不自動派，由 PM 開單。
3. 已有未結案的 qa 單涵蓋該任務時（本例 RC16-accept-qa.md），不重複派。
4. `/home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh:210-218` 的 `is_deployed` 也用主執行檔的 `$STAMP`，請一併確認呼叫端是否有同樣問題。

## 追加：舊流程直接提交的任務也會誤報（lead 2026-12-22）

`deploy_contains.py` 對 SA-153 回報 `DEPLOY-MISSING …（未含 1b2446696 ba965fcf9 3128a4394）`，v0.9.0-rc.5 與 v0.10.0-rc.1 都一樣。實測 `git merge-base --is-ancestor`：三個 commit 都是 v0.6.0、v0.9.0-rc.5、v0.10.0-rc.1 的祖先，程式確實在部署內。

原因：SA-153 沒有任務合併，走「標題帶 ID 的 commit」這條路；但部署版有合併清單時，腳本規定不採「祖先」判定，而合併清單只記合併，永遠不會有這些 commit。

5. 沒有任務合併、改用標題帶 ID 的 commit 判定時，須採「祖先」，並排除在該線被 revert 的 commit。有任務合併的情況維持現行規則。

## 追加：再次發生（lead 2026-12-23 02:22）

推進器推 lead 把 SA-064 改回 In Progress。實測為同一個誤報，D-137 也會遇到：
```
--stamp /home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/deployed.json：
DEPLOY-IN SA-064 a10d154f3 合併清單 v0.9.0-rc.8
DEPLOY-IN D-137 a10d154f3 合併清單 v0.9.0-rc.8
主執行檔：
DEPLOY-MISSING SA-064 標 Deployed 但不在部署 456d7e811（未含 36f168025）
DEPLOY-MISSING D-137 標 Deployed 但不在部署 456d7e811（未含 56b0235d5）
```
兩項維持 Deployed，由 V090RC8-accept-qa.md 以並行槽驗收。

**Acceptance Criteria：** 測試涵蓋：只在並行槽 → 不推 lead、不派測主執行檔的 qa；兩邊都不在 → 照常推 lead；在主執行檔 → 行為不變；SA-153 型（直接提交、是祖先）→ DEPLOY-IN；同型但已被 revert → DEPLOY-MISSING。

## Reply

**Received（coordinator 2026-12-23）：** 照需要的行為 1～5 修：主執行檔不含時再查 `lines/*/deployed.json`，任一槽 DEPLOY-IN 就不推「改回 In Progress」；只在並行槽的任務派 qa 時寫明該槽執行檔絕對路徑，做不到就不自動派；已有未結 qa 單涵蓋就不重派；核對 lib-roles.sh `is_deployed` 呼叫端；無任務合併、走標題帶 ID commit 的任務採祖先判定並排除該線 revert。分支以 #624（deploy_contains 標題比對）為底避免衝突。已派背景修正，以 pr/deployed-side-slot 交付後寫 Done。

**Done（coordinator 2026-12-23）：** PR #659（pr/deployed-side-slot，head 6e8100869，POLICY auto；以 #624 為底，先合 #624）。(1) deploy_contains.py `--any-slot`：主執行檔不含時查 `lines/*/deployed.json`，只在並行槽 → `DEPLOY-SLOT`（exit 3，附該槽執行檔絕對路徑），不推 lead 改回 In Progress。(2) 規則 6：只在並行槽的任務不自動派 qa（ACCEPT-procedure-qa 整批只測主執行檔，無法逐項指定），改推 rel-pm 開單並寫明槽執行檔路徑（6 小時冷卻）。(3) 已有未結 qa 單（含該 ID、寫明該槽 `lines/v<X.Y.Z>/`、Reply 未結案）→ `DEPLOY-SLOT-QA`（exit 4），不派不推。(4) lib-roles.sh `is_deployed` 確有同問題，done-audit ⑥ 與規則 6 Done 項一併加 `--any-slot`。(5) 標題帶 ID 的 commit 一律採祖先判定，排除部署歷史中被 revert 者。實例重現：主執行檔模擬 05f4f5c8d 時 SA-100／102／111／064、D-137 由 MISSING 改為 DEPLOY-SLOT，SA-153 由 MISSING 改為 DEPLOY-IN 祖先。unittest 815、新增 test_deploy_slots 11、pump-blocker 128、smoke 158、doc-refs 333、bash_lint／module_lint OK。限制：revert 的 revert 仍判已 revert。

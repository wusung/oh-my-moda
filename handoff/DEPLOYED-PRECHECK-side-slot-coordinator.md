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

**Acceptance Criteria：** 測試涵蓋：只在並行槽 → 不推 lead、不派測主執行檔的 qa；兩邊都不在 → 照常推 lead；在主執行檔 → 行為不變。

## Reply

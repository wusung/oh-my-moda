**Task ID:** PR-50-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #50（`pr/chat-tab`，https://github.com/wusung/oh-my-moda/pull/50）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-50-review.md 的 Reply 區。
2. 要修：在原分支 `pr/chat-tab` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 3ef18f795327fb95548df352a2789c7077bf5447）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `3ef18f795327fb95548df352a2789c7077bf5447`；handoff/PR-50-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-50-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-50-review.md）]
> **Head:** 3ef18f795327fb95548df352a2789c7077bf5447
> **Review:** FAIL
> - scripts/chat/settings.json｜實作缺陷｜參考的 work_audit.py 腳本不存在，導致所聲稱的「推進器稽核」功能無法使用

## Reply
**處理（coordinator 14:05）：** 指控不成立——`scripts/py/work_audit.py` 在 main 與 pr/chat-tab 都存在（`git ls-tree origin/main scripts/py/work_audit.py`），指令實跑輸出 `WORKAUDIT STALE 47 ORPHAN 5 OPEN 246 EXPIRED 10`。推測 review 只看 diff 未查 repo 既有檔。新增測試 `test_referenced_scripts_exist`（settings／prompt 引用的 scripts/py 腳本須存在），commit 9f22f8fe 以 pr-open.sh 重推 PR #50，待新 head 重新 review。

**Done：** PR #50 新 head 9f22f8fe 審查通過並已合入（MERGED），chat tab 已以 main tree 設定重啟（wD:pSB）（coordinator 16:10）。

**Task ID:** PR-708-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #708（`pr/pump-main-push`，https://github.com/wusung/oh-my-moda/pull/708）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-708-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pump-main-push` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head cb27537bf493b05fbbc31ffc1cce240096afd1c0）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `cb27537bf493b05fbbc31ffc1cce240096afd1c0`；handoff/PR-708-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-708-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-708-review.md）]
> **Head：** cb27537bf493b05fbbc31ffc1cce240096afd1c0
> **Review：** FAIL
> - scripts/py/main_push.py｜實作缺陷｜失敗後「1800 秒內不重試、通知冷卻 1800 秒」在實際環境幾乎不會生效，與檔頭宣稱的「不每輪重試轟炸」不符。`push()` 以本機 main sha 完全相等判斷 RETRY，通知 key 也帶 `local[:12]`；但規則 11 緊接在 11b 之前自動 commit 交接單，幾乎每輪都換 sha（patrol.log 2026-12-23：01:33、01:42、01:54、02:03、02:14、02:25 各一次）。失敗原因未解除時（例：同日 01:42～01:43 SA-210-tokens.sh 被 push_policy 擋住 3 次；gitleaks 命中同理），每輪都會再跑 push-remote.sh；其 `fail()` 每次直接 prompt triage、沒有冷卻，coordinator 也因 key 換新而繞過冷卻再收一次。建議：通知 key 改用不隨 commit 變動的值（例如失敗原因去掉 sha 與 commit 數後的摘要）；重試節流也不要只靠 sha 相等，例如同類失敗在 RETRY 內即使 sha 已變也不重跑，或先以 push_policy.py 確認阻擋已解除才重推。並補測試：FAIL → 新增一個 commit → 再執行，斷言 push-remote.sh 呼叫次數與通知 key 不增加（現有 test_push_fail_notifies_once 只測 sha 不變）。
> 
> 摘要：以靜態閱讀核對，未執行測試。其餘部分沒有發現缺陷：只在主 tree 位於 main 且無進行中 merge 時推送；推送走 push-remote.sh 一般模式，保留 pr-land 鎖、push_policy、gitleaks，不 force；遠端領先時不 pull／merge，交由規則 0；PUSH OK／SKIP／FAIL 的判讀與 push-remote.sh 實際輸出相符；pump.sh 的通知行格式與既有規則一致；automation.md、scripts.md 已同步更新；沒有無關改動、憑證或備份檔。修正上列問題時，automation.md 規則 11b 的重試與 key 說明須一併更新。

## Reply

**Received（coordinator 2026-12-24 04:41:30）：** 週額度中斷後接續：最新一輪退回意見交背景修正（先合 main），重推後在此寫 Done。

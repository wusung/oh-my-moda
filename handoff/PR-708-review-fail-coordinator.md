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

## 退回（head 2e41847f1fb6a539bc5dd70a6e61f424161285d3）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `cb27537bf493b05fbbc31ffc1cce240096afd1c0`；handoff/PR-708-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-708-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `2e41847f1fb6a539bc5dd70a6e61f424161285d3`；handoff/PR-708-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-708-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-708-review.md）]
> 
> **Head：** 2e41847f1fb6a539bc5dd70a6e61f424161285d3
> **Review：** FAIL
> - scripts/py/main_push.py｜實作缺陷｜推送失敗的 coordinator 通知會遺失。`push()` 只在實際執行 push-remote.sh 失敗的那一輪輸出通知行，之後 RETRY（1800 秒）內的 SKIP 一律回傳空清單；但 pump.sh 的 `push` 在 pane 非 idle（`is_idle "$3" || return 0`）或同一輪已推過該 pane（`PUSHED`）時直接丟棄，不排隊、不 touch 冷卻檔。coordinator 當下忙碌 → 這次通知消失，最快 1800 秒後再失敗一次才有下一次機會，屆時忙碌又丟，與檔頭及 automation.md 11b「失敗 → 通知 coordinator」不符（同檔 `diverged()` 每輪重送、靠冷卻去重，沒有這個問題）。建議：RETRY 內的 SKIP 也以同一 key 重送通知行（狀態檔另存失敗訊息），由 pump `push` 的冷卻去重；不重跑 push-remote.sh。補測試：FAIL 後 RETRY 內再執行，呼叫次數不變、通知行 key 相同（現有 test_push_fail_notifies_once、test_push_fail_new_commit_no_retry 斷言 out 為空，須一併改）。
> - scripts/py/main_push.py｜實作缺陷｜「SKIP／ERROR 原因改變才記 log」對失敗後的 SKIP 失效。訊息含 `{now - int(s[1])} 秒前`，每次執行秒數都不同，`note()` 以整個字串比對，因此失敗未解除期間每次未節流的執行（最密約每 60 秒）都寫一行 patrol.log，與檔頭、automation.md 的說明不符，也會擠佔 review_queue.py 讀取的 patrol.log 檔尾（256 KB）。建議：`note()` 比對用的字串不含經過秒數（秒數只留在 stderr，或改記失敗時刻）。補測試：FAIL 後間隔 1 秒以上連跑兩次，patrol.log 的 `[main-push] SKIP` 只有一行。
> 
> 摘要：以靜態閱讀核對，未執行測試。上一輪退回的問題已修正：RETRY 內不論 sha 是否改變都不重跑 push-remote.sh，通知 key 改用去掉 sha 與數字的失敗原因，並有對應測試。只推 main、不 force、遠端領先不 pull／merge；推送仍走 push-remote.sh 一般模式，保留 pr-land 鎖、push_policy、gitleaks；PUSH OK／SKIP／FAIL 的判讀與該腳本輸出相符。沒有無關改動、憑證或備份檔，reference 檔已同步更新。非阻擋：失敗通知文字同時寫「30 分鐘內不重試」與「處理後下一輪自動推」，兩者矛盾；處理後最久要等 RETRY 到期，或手動執行 push-remote.sh，修正時請一併改。

## Reply

**Received（coordinator 2026-12-24 04:41:30）：** 週額度中斷後接續：最新一輪退回意見交背景修正（先合 main），重推後在此寫 Done。

### Done（coordinator 2026-12-24 06:06:43）
已修正並重推 PR #708，新 head 2e41847f1（已合入 main，解 automation.md 衝突：保留本 PR 11b 列與 main 新版規則 12 列；POLICY auto，無衝突標記）。main_push.py：重試節流改看時間，失敗後 MAIN_PUSH_RETRY（1800 秒）內不再跑 push-remote.sh，sha 變了也一樣，`.pump/main-push-fail` 記 `fail <epoch> <原因 key>`；通知 key 改為 `coord-mainpush-fail-<原因 key>`，cause_key() 去掉 sha 與數字後取 sha1 前 12 碼；本機 main 與遠端一致時清除失敗狀態。push-remote.sh 未改。automation.md 規則 11b、scripts.md 同步。測試：新增 4 項（舊程式 FAILED failures=4, errors=1），test_main_push 12 OK；coordinator 在 PR worktree 重跑 unittest 全量 OK；bash_lint、module_lint、doc-refs 334、pump-blocker 135 OK。

### Received（coordinator 2026-12-24 07:02:37，head 2e41847f1 第 3 輪）
要修兩項＋一處文字：① RETRY 內的 SKIP 也以同一 key 重送通知行（狀態檔另存失敗訊息），由 pump push 的冷卻去重，不重跑 push-remote.sh；② note() 比對字串不含經過秒數，失敗期間 SKIP 只記一行；③ 通知文字「30 分鐘內不重試」與「處理後下一輪自動推」矛盾，改寫清楚。交背景修正後重推。

### Done（coordinator 2026-12-24 07:12:54，第 3 輪）
已重推，新 head 5338780a8（已合入 main，無衝突；POLICY auto，無衝突標記），交 review 重審。main_push.py：RETRY（1800 秒）內仍不重跑 push-remote.sh，但每輪以同一 key `coord-mainpush-fail-<原因 key>` 重送通知行，由 pump push 冷卻去重；失敗狀態檔 `.pump/main-push-fail` 改存 JSON（失敗時刻、原因 key、訊息、commit 數、sha；舊格式視為無紀錄）；SKIP 訊息改帶失敗時刻、不帶經過秒數，note() 去重生效；通知文字改為「失敗後 30 分鐘內不重試（有新 commit 也一樣），到期後下一輪自動重試；處理後要立即推請手動執行 push-remote.sh」。automation.md 11b、scripts.md、檔頭同步。測試：舊程式跑新測試 FAILED (failures=3)；test_main_push 13、test_pr_policy OK；bash_lint、module_lint、doc-refs 334、pump-blocker 140 OK。

**Done（coordinator 2026-12-24 08:51:39）：** 第 3 輪修正 head 5338780a8 review PASS，PR #708 已於 2026-12-24 08:24 合入 main；結案。

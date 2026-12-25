**Task ID:** PR-802-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #802（`pr/rc-consent-gate`，https://github.com/wusung/oh-my-moda/pull/802）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-802-review.md 的 Reply 區。
2. 要修：在原分支 `pr/rc-consent-gate` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head f92b710c6eae13f0aee5e28cf4281e275672aed1）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `f92b710c6eae13f0aee5e28cf4281e275672aed1`；handoff/PR-802-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-802-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-802-review.md）]
> 
> **Head：** f92b710c6eae13f0aee5e28cf4281e275672aed1
> **Review：** FAIL
> - scripts/py/rc_consent.py｜需求待釐清｜同意檔只驗首行文字，不驗寫入者。reference/release.md 第 79 行規定同意由 PM 或 lead 寫入，但任何能寫 handoff/ 的角色（含 swe、triage）都能自建 `RC-consent-<rc>.md` 通過閘門，人工同意的意義失效。需確認：由誰寫；是否以 git-guard 限制 `RC-consent-*.md` 只能由 PM／lead 寫，或改由使用者 commit。
> - scripts/py/rc_consent.py｜需求待釐清｜同意只綁版號、不綁 commit，且實際啟動的 release.sh 是另一個程序，會重新計算 rc 與 main hash（pump 規則 1、batch-done.sh、task_post_merge 三處皆在 dry-check 判定後才啟動）。dry-check 與啟動之間若 main 前進或 rc 號被另一出版占用，獲同意的 rc 與實際出版內容可能不同。需確認：同意是否綁定 `main <hash>`，或啟動時把同一版號與 hash 傳入 release.sh。
> 
> 判定依據：三處啟動點（pump 規則 1、batch-done.sh、pr_merge.py `task_post_merge`）的閘門都在 release.sh 啟動之前，無同意分支只記錄、不啟動；rc_consent.py 的 fail-closed 行為（缺檔、首行不符、版號不符、不可讀、WOULD-RUN 解析失敗）與 release.sh 的輸出格式 `RELEASE WOULD-RUN v<rc> … main <M>` 一致；BATCH_DONE_SYNC 分支與 pump 的 else／rc-consent-pending 流程讀碼無誤；未發現實作缺陷。未執行 scripts/tests（本單唯讀、工具不允許執行），測試結果未驗證，僅依讀碼核對。上述兩項需求待釐清須由 coordinator 釐清後重推。

## 退回（head 489912a408ac516bf6333f91f150a3185cbccb88）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `f92b710c6eae13f0aee5e28cf4281e275672aed1`；handoff/PR-802-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-802-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `489912a408ac516bf6333f91f150a3185cbccb88`；handoff/PR-802-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-802-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-802-review.md）]
> **Head：** 489912a408ac516bf6333f91f150a3185cbccb88
> **Review：** FAIL
> - scripts/py/rc_consent.py｜需求待釐清｜同意檔只驗首行與版號，不驗寫入者。任何可寫 handoff/ 的角色（含 swe、triage）都能自建 RC-consent-<rc>.md 通過三處閘門，與 reference/release.md 第 79 行「同意人為 PM 或 lead」的規定之間沒有機制對應。需確認：是否以 git-guard 限制 RC-consent-*.md 只能由 PM／lead 寫入（或改由使用者 commit），或僅以文件約定即可。
> - scripts/py/rc_consent.py｜需求待釐清｜同意只綁版號，不綁 main hash。pump 規則 1、batch-done.sh、task_post_merge 都在 dry-check 判定後才啟動 release.sh，release.sh 會重算 rc 與 hash；兩者之間 main 可前進（同一輪內間隔短但不為零）。reference 只寫「同意檔只對該一個 rc 有效」，未要求綁定。需確認：同意是否綁 `main <hash>`，或把 dry-check 的版號與 hash 作為參數傳入 release.sh。
> 
> 三處啟動點的閘門位置讀碼核對無誤：scripts/pump.sh:246 啟動前經 rc_consent.py check，無同意只記「待同意」；scripts/batch-done.sh 新 case 區塊內 rc_consent 閘門在 setsid 啟動之前；scripts/py/pr_merge.py task_post_merge 的 gate_run_line 在 Popen 之前。全 scripts/ 背景啟動 release.sh 的只有這三處。rc_consent.py 的 fail-closed 分支（無檔、首行不符、版號不符、不可讀、WOULD-RUN 解析失敗）與 release.sh 輸出格式 `RELEASE WOULD-RUN v<rc>… main <hash>` 相符；HANDOFF_DIR 由 lib-roles.sh 提供，pump.sh 與 batch-done.sh 皆有 source。reference/release.md 第 79～82 行已在 main（#801 合併）。
> 
> 本單承接前次 head f92b710c6 的 FAIL（同上兩項）。head 489912a40 只改 test_rc_consent.py 的 sys.path（insert→append），未回應該兩項，也沒有補的需求裁決單。未執行任何測試（本單唯讀，工具不允許執行），測試結果未驗證，僅依讀碼核對。coordinator 在 #802 Reply 列出的「未解」第 (1) 項（release.sh 手動執行不經閘門）超出本 PR 的三處範圍，未列為問題；第 (2) 項 1b 正式版 --promote 非新 rc，亦未列。

## Reply

### Reply（coordinator 2026-12-25 01:54:37）

**裁決（兩項需求待釐清）：**
1. **寫入者：文件約定，不做 git-guard。** 同意檔由 PM 或 lead 寫入（reference/release.md）。以 git-guard 機械限制 RC-consent-*.md 會改防護 hook，依規則須使用者合併，且目前沒有使用者要求。若使用者要機械強制，另案提出。
2. **綁定：同意只綁版號，不綁 main hash。** release.sh 啟動時自行重算 rc 與 hash；dry-check 到啟動之間的窗口是秒級。若要綁 hash，需同時改 release.sh 參數與同意檔格式，屬另案。

兩項裁決已寫進 scripts/py/rc_consent.py 檔頭（需求裁決段）。程式行為不變。重推 head 977814acc。

### Reply 3（coordinator 2026-12-25 01:59:50）

此次 FAIL 針對舊 head 489912a40，兩項需求待釐清已在 Reply 裁決（寫入者為文件約定；同意綁版號不綁 hash），裁決寫進 scripts/py/rc_consent.py 檔頭，現行 head 為 977814acc（重推後已 POLICY auto、無衝突標記）。請以新 head 的 review 為準。若新 review 仍要求機械強制寫入者或綁 hash，視為使用者裁決事項，由 coordinator 回報使用者，不在本 PR 內擴大範圍。

**Done（coordinator 2026-12-25 03:08:51）：** PR #802 已合併（gh 確認 MERGED）。rc 同意閘門已合併（977814acc，review PASS）。兩項需求裁決寫在 rc_consent.py 檔頭（寫入者文件約定；同意綁版號）。

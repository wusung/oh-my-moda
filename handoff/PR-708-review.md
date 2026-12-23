**Task ID:** PR-708-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #708（分支 `pr/pump-main-push`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 2e41847f1fb6a539bc5dd70a6e61f424161285d3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/PR.diff | 398／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-708/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2e41847f1fb6a539bc5dd70a6e61f424161285d3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-708-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2e41847f1fb6a539bc5dd70a6e61f424161285d3
**Review：** FAIL
- scripts/py/main_push.py｜實作缺陷｜推送失敗的 coordinator 通知會遺失。`push()` 只在實際執行 push-remote.sh 失敗的那一輪輸出通知行，之後 RETRY（1800 秒）內的 SKIP 一律回傳空清單；但 pump.sh 的 `push` 在 pane 非 idle（`is_idle "$3" || return 0`）或同一輪已推過該 pane（`PUSHED`）時直接丟棄，不排隊、不 touch 冷卻檔。coordinator 當下忙碌 → 這次通知消失，最快 1800 秒後再失敗一次才有下一次機會，屆時忙碌又丟，與檔頭及 automation.md 11b「失敗 → 通知 coordinator」不符（同檔 `diverged()` 每輪重送、靠冷卻去重，沒有這個問題）。建議：RETRY 內的 SKIP 也以同一 key 重送通知行（狀態檔另存失敗訊息），由 pump `push` 的冷卻去重；不重跑 push-remote.sh。補測試：FAIL 後 RETRY 內再執行，呼叫次數不變、通知行 key 相同（現有 test_push_fail_notifies_once、test_push_fail_new_commit_no_retry 斷言 out 為空，須一併改）。
- scripts/py/main_push.py｜實作缺陷｜「SKIP／ERROR 原因改變才記 log」對失敗後的 SKIP 失效。訊息含 `{now - int(s[1])} 秒前`，每次執行秒數都不同，`note()` 以整個字串比對，因此失敗未解除期間每次未節流的執行（最密約每 60 秒）都寫一行 patrol.log，與檔頭、automation.md 的說明不符，也會擠佔 review_queue.py 讀取的 patrol.log 檔尾（256 KB）。建議：`note()` 比對用的字串不含經過秒數（秒數只留在 stderr，或改記失敗時刻）。補測試：FAIL 後間隔 1 秒以上連跑兩次，patrol.log 的 `[main-push] SKIP` 只有一行。

摘要：以靜態閱讀核對，未執行測試。上一輪退回的問題已修正：RETRY 內不論 sha 是否改變都不重跑 push-remote.sh，通知 key 改用去掉 sha 與數字的失敗原因，並有對應測試。只推 main、不 force、遠端領先不 pull／merge；推送仍走 push-remote.sh 一般模式，保留 pr-land 鎖、push_policy、gitleaks；PUSH OK／SKIP／FAIL 的判讀與該腳本輸出相符。沒有無關改動、憑證或備份檔，reference 檔已同步更新。非阻擋：失敗通知文字同時寫「30 分鐘內不重試」與「處理後下一輪自動推」，兩者矛盾；處理後最久要等 RETRY 到期，或手動執行 push-remote.sh，修正時請一併改。

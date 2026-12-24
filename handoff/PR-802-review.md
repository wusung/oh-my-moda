**Task ID:** PR-802-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #802（分支 `pr/rc-consent-gate`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f92b710c6eae13f0aee5e28cf4281e275672aed1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/PR.diff | 284／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-802/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f92b710c6eae13f0aee5e28cf4281e275672aed1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-802-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f92b710c6eae13f0aee5e28cf4281e275672aed1
**Review：** FAIL
- scripts/py/rc_consent.py｜需求待釐清｜同意檔只驗首行文字，不驗寫入者。reference/release.md 第 79 行規定同意由 PM 或 lead 寫入，但任何能寫 handoff/ 的角色（含 swe、triage）都能自建 `RC-consent-<rc>.md` 通過閘門，人工同意的意義失效。需確認：由誰寫；是否以 git-guard 限制 `RC-consent-*.md` 只能由 PM／lead 寫，或改由使用者 commit。
- scripts/py/rc_consent.py｜需求待釐清｜同意只綁版號、不綁 commit，且實際啟動的 release.sh 是另一個程序，會重新計算 rc 與 main hash（pump 規則 1、batch-done.sh、task_post_merge 三處皆在 dry-check 判定後才啟動）。dry-check 與啟動之間若 main 前進或 rc 號被另一出版占用，獲同意的 rc 與實際出版內容可能不同。需確認：同意是否綁定 `main <hash>`，或啟動時把同一版號與 hash 傳入 release.sh。

判定依據：三處啟動點（pump 規則 1、batch-done.sh、pr_merge.py `task_post_merge`）的閘門都在 release.sh 啟動之前，無同意分支只記錄、不啟動；rc_consent.py 的 fail-closed 行為（缺檔、首行不符、版號不符、不可讀、WOULD-RUN 解析失敗）與 release.sh 的輸出格式 `RELEASE WOULD-RUN v<rc> … main <M>` 一致；BATCH_DONE_SYNC 分支與 pump 的 else／rc-consent-pending 流程讀碼無誤；未發現實作缺陷。未執行 scripts/tests（本單唯讀、工具不允許執行），測試結果未驗證，僅依讀碼核對。上述兩項需求待釐清須由 coordinator 釐清後重推。

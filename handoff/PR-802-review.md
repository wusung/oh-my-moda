**Task ID:** PR-802-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #802（分支 `pr/rc-consent-gate`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 489912a408ac516bf6333f91f150a3185cbccb88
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `489912a408ac516bf6333f91f150a3185cbccb88`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-802-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 489912a408ac516bf6333f91f150a3185cbccb88
**Review：** FAIL
- scripts/py/rc_consent.py｜需求待釐清｜同意檔只驗首行與版號，不驗寫入者。任何可寫 handoff/ 的角色（含 swe、triage）都能自建 RC-consent-<rc>.md 通過三處閘門，與 reference/release.md 第 79 行「同意人為 PM 或 lead」的規定之間沒有機制對應。需確認：是否以 git-guard 限制 RC-consent-*.md 只能由 PM／lead 寫入（或改由使用者 commit），或僅以文件約定即可。
- scripts/py/rc_consent.py｜需求待釐清｜同意只綁版號，不綁 main hash。pump 規則 1、batch-done.sh、task_post_merge 都在 dry-check 判定後才啟動 release.sh，release.sh 會重算 rc 與 hash；兩者之間 main 可前進（同一輪內間隔短但不為零）。reference 只寫「同意檔只對該一個 rc 有效」，未要求綁定。需確認：同意是否綁 `main <hash>`，或把 dry-check 的版號與 hash 作為參數傳入 release.sh。

三處啟動點的閘門位置讀碼核對無誤：scripts/pump.sh:246 啟動前經 rc_consent.py check，無同意只記「待同意」；scripts/batch-done.sh 新 case 區塊內 rc_consent 閘門在 setsid 啟動之前；scripts/py/pr_merge.py task_post_merge 的 gate_run_line 在 Popen 之前。全 scripts/ 背景啟動 release.sh 的只有這三處。rc_consent.py 的 fail-closed 分支（無檔、首行不符、版號不符、不可讀、WOULD-RUN 解析失敗）與 release.sh 輸出格式 `RELEASE WOULD-RUN v<rc>… main <hash>` 相符；HANDOFF_DIR 由 lib-roles.sh 提供，pump.sh 與 batch-done.sh 皆有 source。reference/release.md 第 79～82 行已在 main（#801 合併）。

本單承接前次 head f92b710c6 的 FAIL（同上兩項）。head 489912a40 只改 test_rc_consent.py 的 sys.path（insert→append），未回應該兩項，也沒有補的需求裁決單。未執行任何測試（本單唯讀，工具不允許執行），測試結果未驗證，僅依讀碼核對。coordinator 在 #802 Reply 列出的「未解」第 (1) 項（release.sh 手動執行不經閘門）超出本 PR 的三處範圍，未列為問題；第 (2) 項 1b 正式版 --promote 非新 rc，亦未列。

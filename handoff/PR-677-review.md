**Task ID:** PR-677-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #677（分支 `pr/home-guard-keep-copy`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** af96628e79e89c1a32d9d53296434241855024d3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-677/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-677/PR.diff | 224／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-677/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-677/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-677/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `af96628e79e89c1a32d9d53296434241855024d3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-677-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** af96628e79e89c1a32d9d53296434241855024d3
**Review：** PASS

摘要：讀完整份 PR.diff，並對照 main 上的 regress_home_guard.py、regress-acceptance.sh、moda_env.py 與既有測試。本審查為靜態閱讀，未執行任何測試。改動與 commit 宣稱相符：假 HOME 執行時，真 HOME 設定改動只記 NOTE，不改 exit code、不中止；`~/.ommd/settings.json` 保留現值並另存執行前內容。`.regress-realhome` 腳本維持 FAIL／exit 86，還原前先另存改動後內容，另存失敗就不還原。副本目錄 0700、檔案 0600，以 O_EXCL 建立，輸出與 log 只寫路徑。`~/.claude*` 仍只偵測不寫。自動檢查的 3 處疑似憑證只是路徑字串，不含憑證值。guards.md、scripts.md 已同步更新，scripts.md 本次 diff 只改 regress-acceptance.sh 一列。

防護放寬的範圍：假 HOME 腳本若以絕對路徑改真 HOME 設定，不再中止回歸，只留 NOTE；這是 commit 與文件明載的取捨。以 `/home/ubuntu/.claude`、`/home/ubuntu/.ommd`、getent／pwd 搜尋現有驗收腳本，沒有發現以這些方式改寫真 HOME 設定的腳本（SA-078 只 stat；SA-089、D-165 用於防呆比對；D-123 用於取得執行檔路徑）。

次要觀察（不擋合併）：（1）scripts.md 與程式檔頭寫「命中即中止／exit 86 只適用真 HOME 執行」，但可歸因的「新增路徑」在假 HOME 下仍會 FAIL 並中止，程式行為未變，措辭可再精確。（2）基準執行檔重跑（base_fails）產生的 NOTE 只進 patrol.log，不會列入報告「## HOME 改動（未歸因）」。（3）腳本輸出結尾沒有換行時，NOTE 會接在同一行而不被報告收錄，patrol.log 仍有紀錄。

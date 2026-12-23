**Task ID:** PR-688-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #688（分支 `pr/release-notes-after-create`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b5b12d0c67f70194a460dda2735492c6597cbf7f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-688/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-688/PR.diff | 34／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-688/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-688/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-688/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b5b12d0c67f70194a460dda2735492c6597cbf7f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-688-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b5b12d0c67f70194a460dda2735492c6597cbf7f
**Review：** PASS

摘要：改動達成 commit 目的。`notes` job 以 `needs: release` 在頁面建立後執行，重新 checkout main 取當下最新 changelog，內文不同才 `gh release edit --notes-file`；不動附件、標題、latest。changelog 在 tag 之後、頁面建立之前合入的缺口（v0.8.0 事件）因此補上。

核對：tag 由前一個 job 以 `release_notes.py check` 驗過格式，且經 env 傳入並加引號，無注入；任一指令失敗時 step 失敗，錯誤不會被吞掉；權限只有 `contents: write`，`persist-credentials: false`，checkout 用與既有相同的固定 commit；無刪除既有行為、無無關改動；reference/release.md 已同步更新。

殘餘風險（不擋合併）：GitHub 的 concurrency group 預設只保留一個等待中的 job，`cancel-in-progress: false` 只保護執行中的那個。group 內已有一個執行中、一個等待中時，再進來的會取消等待中的那個。若被取消的是 release-notes-sync 而後到的是 `notes` job，其他版本的 changelog 修改要等下一次 changelog 推送或手動觸發同步才會更新；若是兩個 `notes` job 相撞，被取消的那版同理。需三個工作在短時間內重疊才會發生，補救為手動觸發 release-notes-sync。release.yml 註解「兩邊依序執行」未涵蓋此情形；另 release-notes-sync 由 push 觸發時 checkout 的是該次推送的 commit，不是執行當下的 main 最新內容，註解「各自在執行當下取 main 最新內容」對它不精確，後續改動時可一併修正。

審查方式：只讀靜態核對，未執行 workflow。

**Task ID:** PR-637-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #637（分支 `pr/gc-orphan-ommd`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 58a22cef6c3b9d6a1d0073921aa9bfc8536b85f1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-637/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-637/PR.diff | 148／26 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-637/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-637/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-637/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `58a22cef6c3b9d6a1d0073921aa9bfc8536b85f1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-637-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 58a22cef6c3b9d6a1d0073921aa9bfc8536b85f1
**Review：** PASS

摘要：靜態審查，未執行測試（本 tab 只有唯讀權限）。改動符合 commit 宣稱的兩項目的。孤兒 ommd 須同時符合 ppid＝1、exe 為該 worktree 自己的 `oh-my-moda/target/<一層>/ommd`、無 herdr pane cwd 在其中，才不算使用中；exe 或 stat 讀不到時仍算使用中（偏向 KEEP），不殺行程。閒置門檻在磁碟 ≥ DISK_ALERT_PCT 時改 0.75 小時，磁碟用量查不到時維持 2 小時。行程掃描失敗拒絕 `--apply`、每刪前重查、受保護名稱與符號連結檢查均保留。新測試涵蓋 ppid≠1、別的 worktree 的 exe、有 pane、門檻切換與實際刪除。未見繞過防護、憑證或無關改動。

非阻擋備註：automation.md 規則 16 與 scripts.md 已同步；lifecycle.md 第 303 行的摘要仍寫「沒有 pane／行程 cwd、閒置 ≥ TARGET_IDLE_H（預設 2）小時」，未提孤兒 ommd 例外與 0.75 小時門檻。該行已註明細節見 automation.md 規則 16，故不列為缺陷，建議後續順手補上。

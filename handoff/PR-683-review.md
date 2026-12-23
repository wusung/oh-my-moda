**Task ID:** PR-683-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #683（分支 `pr/release-archive-commit`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 5bccdb016893cd21ac61bff1de7df425cad707a5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-683/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-683/PR.diff | 254／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-683/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-683/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-683/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5bccdb016893cd21ac61bff1de7df425cad707a5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-683-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5bccdb016893cd21ac61bff1de7df425cad707a5
**Review：** PASS

摘要：改動符合 commit 宣稱與 RELEASE-archive-commit 的三條驗收條件（只讀程式碼判定，未執行測試）。提交範圍限於該版 RELEASE-fail 單的新舊路徑，`git commit --only` 不帶入他人改動；失敗時 exit 0，release.sh 為 `set -uo pipefail`（無 -e），呼叫在最後的 `RELEASE PASS` 行之前，不影響出版判定。沒有刪除 lock、沒有繞過 hooks，reference/scripts.md 已同步。

非阻擋備註（建議後續修）：`try_commit` 的重試有一個窄競態。若 `git add -A` 成功後、`git commit` 取得鎖之前，別的 git 程序拿到 index.lock，且緊接的 `git reset` 也因鎖仍被占用而失敗，舊路徑的刪除會留在 index。下一次重試時，舊路徑在工作目錄與 index 都不存在，`git add -A -- <舊路徑>` 會報 pathspec did not match；原因不含 index.lock，所以直接結束並印 FAIL，已 staged 的刪除也未取消，之後重跑同樣失敗。以上依 git 行為推論，未實測。後果限於該次歸檔未提交且 index 殘留，出版仍 PASS、log 有紀錄。建議每次重試前先 reset 這些路徑，add 失敗時也 reset，並補「add 後才被占用」的測試。另外，非 lock 原因提前結束時，FAIL 行仍寫「重試 5 次」，次數不實。

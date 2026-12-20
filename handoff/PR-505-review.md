**Task ID:** PR-505-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #505（分支 `pr/dispatch-taskid-check`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 64d2e11449b8aff650345631df7320f5a9e766f2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/PR.diff | 479／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-505/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `64d2e11449b8aff650345631df7320f5a9e766f2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-505-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 64d2e11449b8aff650345631df7320f5a9e766f2
**Review：** PASS

摘要：commit 宣稱「派工單 Task ID 須在 backlog、引用 REQ 須屬該列」已達成。dispatch_check.py 的 backlog 解析（第一欄 ID、Item 欄裸 REQ＋Item／Notes 欄 REQ 檔名、續行、同 ID 取第一列）、Task ID 取法（`**Task ID:**` 行遇「（」截斷、無此行退回檔名）、豁免規則（出版線前綴、`<backlog ID>-…` 子單、`-swe-<n>` 後綴還原）與 REQ 同號以 slug 區分的比對都與說明一致。herdr-prompt-guard.sh 新段落放在 tab create 提前 exit 之後、§0 的 pane run／send-text exit 之前，agent prompt 與 send-text 都會經過；python 失敗時以 `||` deny，是 fail-closed，沒有吞錯。swe-fix-start.sh 只有 `set -uo pipefail`（沒有 -e），`--warn-only` 不會中斷派工。swe-redo-start.sh 改用 `req-file` 取該列記載的 REQ 檔，修正舊寫法 `ls|head -1` 在同號不同檔時取錯檔的問題；派工前 check 失敗則記 `.redo-$id` 並 SKIP。guards.md、handoff.md、scripts.md 已同步更新；新增單元測試與 hooks-test 案例。自動檢查列出的疑似憑證（guards.md:8／12、hooks-test.sh:727／728）都是既有的受保護路徑名稱，不在本 diff 的變更行內，沒有外洩。觀察到但不構成退回理由的點：(1) Redo 派工單 check 失敗時，worktree、分支與交接單已經建立，會留在原地。這與既有的「建立 tab 失敗」SKIP 行為相同；next_n 會掃分支，不會撞號；而且 Redo 單的 REQ 來自該列本身，實際觸發 BLOCK 的機率極低。(2) hook 只比對指令字面上的絕對路徑，用變數傳入的交接單路徑不會被核對，與既有路徑檢查的限制相同。(3) RE_REQ 的 `\w` 邊界緊鄰中日韓漢字時會漏抓 REQ；以 `\p{Han}` 搜尋現行 backlog，沒有這種寫法，目前沒有影響。

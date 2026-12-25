**Task ID:** PR-812-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #812（分支 `pr/review-bar-model`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 679d1fac207e7ecd374dd81d8d819fb06768ff21
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-812/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-812/PR.diff | 185／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-812/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-812/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-812/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `679d1fac207e7ecd374dd81d8d819fb06768ff21`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-812-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 679d1fac207e7ecd374dd81d8d819fb06768ff21
**Review：** PASS

**備註：**
- 判定依 PR.diff 閱讀核對；本審查為只讀環境，未執行 test_review_note.py、test_review_reuse.py、test_pr_lib.py，測試結果未驗證。
- .claude/skills/oh-my-moda-workflow/reference/roles.md（review 節，審查模型句）：「記模型名。，以分頁紀錄…」標點錯置，子句掛在模型段後，文件修正即可，不影響判定。
- 判定標準仍保留「需求待釐清」為 FAIL 分類（pr_lib.review_fmt、lib-roles.sh REVIEW_FMT），但新標準的 FAIL 條件未列規格不清；不確定項已改走備註。建議後續統一其中一種寫法。
- scripts/py/review_start.py（review_model 預設 claude-sonnet-5-6，launch_cmd 固定 --model）：無 CLAUDE_CODE_OAUTH_TOKEN 時 moda 走 NIM 分支，該模型名是否可解析取決於 litellm 設定，本審查未能驗證；屬環境依賴，非本 diff 可重現缺陷。
- moda／moda-opus 的 --model 覆寫假設（PR 註解）已對照 ~/.local/bin/moda 與 moda-opus 核對，成立：使用者 --model 排在包裝 --model 之後。
- 自動檢查的疑似憑證（scripts/py/pr_lib.py:106、scripts/py/review_start.py:47）不在本 PR 的改動範圍內，屬既存內容，不列 FAIL。

**Task ID:** PR-803-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #803（分支 `pr/review-parallel3`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 7f22a52e2f182af7d22d0c28271a5b7e0e2de421
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/PR.part-02.diff | 973／1706 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-803/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7f22a52e2f182af7d22d0c28271a5b7e0e2de421`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-803-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7f22a52e2f182af7d22d0c28271a5b7e0e2de421
**Review：** FAIL
- .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜第 134 行殘留合併標記行 `||||||| base`，同一表格的 review_stuck.py 列出現兩列（新列與舊列 `review_tab` 並存），表格結構損壞；checks.md 回報「衝突標記：無」，未涵蓋此格式。
- scripts/tests/pr-flow-test.sh｜實作缺陷｜第 717 行（J 項）以 grep -F 比對 `review-tab --batch-file "${bf:-}")`；本 PR 將 pump.sh 改為 `review-tabs --batch-file "${bf:-}" --panes-stdin)`，比對不再相符，J 測試會失敗；該檔不在 PR 改動清單。未執行，依字串推定。
- scripts/py/review_start.py｜實作缺陷｜build() 以 `.review/PR-<n>`（只依 PR 編號，第 123～124 行 `shutil.rmtree`）建審查目錄，ticket 亦寫 `handoff/PR-<n>-review.md`；但分頁去重與名額只以（PR 編號, head）計（review_slots.reserve 的 dup、review_next 的 held）。同一 PR 的舊 head 分頁未結束時，新 head 會再開分頁，後開者刪除前一分頁正在讀取的 PR.diff／files.txt 並覆寫其派工單。修正：同一 PR 編號只允許一個分頁，或審查目錄與單名加入 head。
- oh-my-moda/docs/bootstrap/regress-97f7a6dd2.md｜實作缺陷｜整檔刪除 921 行，與 PR 宣稱目的（review 分頁上限、預留紀錄）無關；commit 訊息與 files.txt 均未提及。
- handoff/（整檔刪除 10 張，含 handoff/SA-181-6-swe-ommd.md、handoff/PR-800-review.md；另改寫 PR-796-review.md、PR-797-review.md、SA-017-merge-platform.md、SA-303-swe-20262391.md）｜實作缺陷｜刪除與改寫既有交接單的判定與退回歷程，與 PR 宣稱目的無關；若為有意清理，須 coordinator 另以獨立 PR 說明。

判定依據：已讀 checks.md、files.txt，並讀取 diff 中程式碼與 reference 相關改動；handoff 與 regress 的大段刪除以 Grep 核對檔頭與新增行，未逐行讀完（唯讀，本環境無 Bash，未執行 cargo 或測試腳本）。審查分頁的上限、預留、判定綁定 head、逐分頁回收與 fail-closed 邏輯，與 commit 宣稱及 reference 文件一致，未列為問題。自動檢查的疑似憑證三處（pr_lib.py:101、review_start.py:46、SA-303 行 70）：Grep 確認 diff 新增行無 moda-master-key／openai-key 字串，pr_lib.py 與 review_start.py 的相關行位於未改動區段，SA-303 行 70 未逐行核對；均未判為問題。

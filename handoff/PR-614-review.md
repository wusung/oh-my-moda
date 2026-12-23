**Task ID:** PR-614-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #614（分支 `pr/backport-silent-skip`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 1832b0be8b0be44c108a8802f97eaaa32e194365
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-614/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-614/PR.diff | 34／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-614/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-614/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-614/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1832b0be8b0be44c108a8802f97eaaa32e194365`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-614-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1832b0be8b0be44c108a8802f97eaaa32e194365
**Review：** PASS

摘要（靜態閱讀，未執行 e2e）：改動達成 commit 宣稱的目的。TaskID 鍵與 sha 鍵兩條原本靜默不採用的路徑都改記 BPSKIPS，採用與否的判斷和 BACKPORT-REJECT 條件不變；已合入本線的 backport 在更前面就略過，不會誤報。BPSKIPS 不進指紋、不擋出版；出版時印在該線輸出最前面，後面必有 RELEASE 行，`run()` 取最後一行的判定不受影響。`release_include.py` 解析 `--plan-picks` 時會忽略 BPSKIP 行。`--seal` 的預警在登記寫入之後以唯讀模式執行，失敗不影響封存，最後一行仍是 BACKPORT OK。release.md、scripts.md 已同步，F4b 涵蓋 TaskID 鍵的封存預警、預覽與出版 log。

不影響判定的觀察：sha 鍵的 BPSKIP 分支沒有 e2e 案例；同一任務有多個合併時，訊息只列第一個登記時已在 main 的合併。

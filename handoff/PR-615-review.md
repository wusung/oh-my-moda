**Task ID:** PR-615-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #615（分支 `pr/backport-unseal`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 04fe94de9bfc484238341575211deef028ac589d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-615/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-615/PR.diff | 34／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-615/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-615/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-615/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `04fe94de9bfc484238341575211deef028ac589d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-615-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 04fe94de9bfc484238341575211deef028ac589d
**Review：** PASS

摘要（靜態審查，未執行測試）：`--unseal` 取該分支最後一筆登記，沿用鍵／版號／登記時 main，追加 head「-」的 6 欄紀錄；release.sh line_state 只取每個分支最後一筆且 head「-」即略過，因此不採用也不再 BACKPORT-REJECT，達成 commit 宣稱的目的。沒有登記、已未封存都會 FAIL；之後重新 `--seal` 仍取得到登記時 main。既有 `--seal`／建立流程不變，release.sh 只改訊息文字，未繞過防護；reference 的 release.md、scripts.md 已同步，release-e2e.sh F3b 涵蓋成功、不再 REJECT、分支與 worktree 保留、重複撤銷、無登記。依 bash_lint.py 規則人工核對：backport-register.sh 淨增 3 行（上限 5），無新函式或 sed／awk／jq。

非阻斷備註：`--unseal` 不檢查該分支是否已合入本線；對已合入的 backport 誤用時，deploy_picks.py 依最後一筆判斷封存，會失去該筆部署證據。文件已限定用於「本線不再需要」的封存，且已合入的分支不會被 REJECT 提示執行此指令，故不列缺陷。backport-register.sh 檔頭「最後一行」的格式說明未列 `unsealed`，可於下次修改時補上。

**Task ID:** PR-610-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #610（分支 `pr/git-guard-backport-scope`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b4eccb19397712a9e0f6c0250a367a91a56002e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/PR.diff | 384／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b4eccb19397712a9e0f6c0250a367a91a56002e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-610-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b4eccb19397712a9e0f6c0250a367a91a56002e6
**Review：** PASS

摘要：第 3 輪兩項退回已修正。assign() 會略過 shell 保留字、支援 `+=`，for／read／printf -v／eval 等改寫記為無法展開；經 xargs／parallel／find -exec 執行或名稱為空／`{}` 時，整段含 `-backport-v` 即擋。上一輪列出的 5 個例子逐一追蹤都會擋，也都有對應測試。原誤擋情境（`--detach` worktree 加 merge backport 分支，含分支名經變數）追蹤結果為放行。

git-guard.sh 傳入的 HCL 範圍與 lib-hook.sh 輸出欄位相符；腳本缺少、格式錯誤或例外時結束碼非 0，會擋下（fail-closed）。guards.md、scripts.md 已同步；未見無關改動或憑證值，自動檢查列出的 master_key 都是路徑規則或既有測試文字。

殘餘風險（不阻擋合入）：`bash -c '…'` 引號字串內的 git 不在本規則檢查範圍，舊規則也會把這種字換成空字串，不是本 PR 造成的回歸。另有刻意構造才會出現的漏擋，例：`git -C "" checkout -b <backport 名稱>`（空字串參數被濾掉，`-C` 誤吃子指令）；一般操作不會這樣寫。變數多次設定且組合超過 64 種時，非 git 指令也會被擋，屬寧多擋的取捨。

驗證方式：靜態追蹤程式碼，本 tab 沒有 Bash，未實際執行測試。coordinator 自報 hooks-test 有 1／702 失敗，為 unexecuted-cmd-guard 效能測試（4.38 秒，上限 3 秒）；本 PR 的 diff 未改該 hook，合併前以 CI 結果為準。

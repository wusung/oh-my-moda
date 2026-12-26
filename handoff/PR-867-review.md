**Task ID:** PR-867-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #867（分支 `pr/park-busy-d187`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 0a595b4ee74b2d0a5ac9cb536ca8a9bc02dee013
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-867/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-867/PR.diff | 7／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-867/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-867/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-867/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0a595b4ee74b2d0a5ac9cb536ca8a9bc02dee013`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-867-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0a595b4ee74b2d0a5ac9cb536ca8a9bc02dee013
**Review：** PASS

busy_procs（scripts/py/park_wait.py）原為讀不到 cwd／exe 的同使用者行程（D-187 Unknown）一經 PG.covering 涵蓋 worktree 即算忙佔、HOLD tab；proc_guard.py Unknown.covers 在「證據為空且為 ommd」時會涵蓋所有路徑（fail-closed，wt-cleanup 的「不確定就不刪」），致證據為空的 ommd 永遠佔用 swe 名額、tab 無法停放。本改為僅在 `PG.covering([u], wt) 且 u.evidence` 時才算忙佔；證據為空者落到後續 cwd／exe 讀取（均失敗，_under 回 False），不再計入，符合 commit 訊息「D-187 證據為空的 ommd 不再導致停放 tab HOLD」。

核對：僅 scripts/py/park_wait.py 一檔（7+/4-），無備份／暫存檔、無衝突標記、無憑證外洩，checks.md 未自動旗標任何問題；u.evidence 永為 tuple（不為 None），短路運算不會拋例外，_link 失敗回 ""、_under("", roots) 回 False，無崩潰風險；行為僅在「ommd 且證據為空且覆蓋該 worktree」從 HOLD 改為不計入，有證據的 ommd 與非 ommd 行程行為不變，與 proc_guard.py PR-796 裁決（證據未排除不得涵蓋全部，否則 swe-ommd 常駐會讓所有 worktree 永久 KEEP）語義一致。未發現可重現缺陷、未達成驗收條件、安全或資料遺失問題，亦無流程腳本讀錯的文件內容。

備註：無。

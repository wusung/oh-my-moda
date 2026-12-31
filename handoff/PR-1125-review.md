**Task ID:** PR-1125-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1125（分支 `pr/backlog-check-merge-fix`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d35cca33eb9335155050116c5a7c07082b6f718f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1125/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1125/PR.diff | 96／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1125/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1125/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1125/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d35cca33eb9335155050116c5a7c07082b6f718f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1125-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d35cca33eb9335155050116c5a7c07082b6f718f
**Review：** PASS

**備註：**
- scripts/backlog-check.sh:22-23 依賴 `git rev-parse --verify ":$P"` 讀取 index 階段 0 的 blob 雜湊；若本機 Git 不受理 bare `:<path>`，則無 MERGE_HEAD 的一般 `--staged` 執行會以 `theirs=""` 與 `$(git -C $R rev-parse -q --verify ":$P" 2>/dev/null)=""` 相等，把 `base` 歸零，line 16「列數比 HEAD 少超過 3 列」的保護失效（輸入：無 MERGE_HEAD、staged backlog 刪 ≥4 列；預期 BACKLOG FAIL，實際可能 BACKLOG OK $rows）。建議合併前於本機 repo 對比 `git rev-parse --verify :<path>` 與 `:0:<path>`；若前者不受理，改用 `:0:$P`。
- 自動檢查列出的 4 處「moda-master-key」（guards.md:10/14、hooks-test.sh:837/838）：`rg` 全庫未在這兩個檔案命中該字串，命中僅在 handoff/* 與 scripts/py/review_start.py 等非本 PR 改動檔，列表似為舊快照，非本 PR 新增憑證外洩。
- 其餘：3 筆 commit 目的與 diff 一致（39a6324db 修法；737aac6ee/d35cca33e 補情境 3、4 與對照組 2b、4c）；guards.md 已同步更新預合項①；checks.md 確認無備份／暫存檔、無衝突標記、無資源／策略路徑改動；未刪除既有行為。

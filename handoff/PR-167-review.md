**Task ID:** PR-167-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #167（分支 `pr/doc-only-marker`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** bef218718664dc9c769b7eb17392fe197c8e89cd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-167/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-167/PR.diff | 25／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-167/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-167/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-167/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bef218718664dc9c769b7eb17392fe197c8e89cd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-167-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** bef218718664dc9c769b7eb17392fe197c8e89cd
**Review：** PASS

三個 commit 與 diff 一一對應（3bebaecc 寬鬆 RE_DOCONLY 並加測試；16dd2868 新增 handoff/ 守衛並加測試；bef21871 補兩分支註解）。RE_DOCONLY 新式 `^\s*\*\*純文件[：:]\s*(?:\*\*\s*是|是\s*\*\*)` 是舊式的嚴格超集：`**純文件：** 是`、`**純文件:** 是（只改文件）` 皆命中第一分支（`:` 後緊接 `**`），`**純文件： 是**` 命中第二分支；既有 scripts/tests/test_pr_per_task.py：196 不會回歸（先前 PR-167 失敗交接單的此項異議，其 Reply 已結案為不成立，並已在本 head 補註兩分支說明）。handoff/ 守衛以 `rev-parse --verify` 比較 head 與本機 main 的 blob，內容相同（swe 併入本機 main）不攔，內容不同或新增則 FAIL，符合「交接單只在主 tree 維護」（#160 事故）。新增的 unit test 兩筆分別覆蓋攔與不攔。未觸及 pr_policy.py 定義的資源類／策略面路徑，PASS 後由 platform 以腳本自動合併，無需使用者 GitHub 合併。checks.md 列出的 scripts/tests/test_pr_per_task.py:116「openai-key」為誤植，該行為 task_id 斷言，diff 內無憑證或憑證路徑。流程層小觀察：reference 檔（scripts.md／lifecycle.md）對 merge-guard 僅列綱要，新增的 handoff 守衛未同步寫入，建議併入文件維護 PR 補齊，不阻擋本審查。

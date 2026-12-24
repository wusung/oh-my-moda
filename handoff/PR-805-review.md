**Task ID:** PR-805-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #805（分支 `pr/d125-verdict`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 398aba4230752d47ea93fb26108bae2bbc05b797
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/PR.diff | 313／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `398aba4230752d47ea93fb26108bae2bbc05b797`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-805-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 398aba4230752d47ea93fb26108bae2bbc05b797
**Review：** FAIL
- scripts/py/acc_stale.py｜實作缺陷｜`slot_deps` 只捕捉 OSError，`deploy_slots.slots`（deploy_slots.py:40-42）只捕捉 OSError／ValueError；並行槽 deployed.json 內容為非物件 JSON（如 `[]`、`null`）時 `d.get(...)` 拋出 AttributeError。主執行檔走 `read_stamp` → deploy_contains.py:78-80 同樣未捕捉。`acc_stale.py verdict` 因而無輸出、非零結束，pump.sh:386 的 `acc_verdict` 回空，落入 `*)` 分支推 `pm-judge`，所有 PASS 的 ID 同時被誤推為待 PM 判定。此行為違反判定段「讀不到的槽不算」的契約；test_acc_verdict_version.py 的 test_c 只涵蓋 `{not json` 與空字串，未涵蓋非物件 JSON。
- scripts/py/acc_stale.py｜需求待釐清｜版本線形式 `判定版本：vX.Y.Z` 對 X.Y.Z 下任一 rc 皆採用（verdict_applies 的 `sem.split("-")[0] == base`）。若 rc.1 測得 PASS、目前部署為 rc.2，PM 寫 `v0.11.0` 即被採用，未對 rc.2 重驗，與本 PR 要防止的「判定對象與部署不符」同型。請裁決：保留版本線形式，或限定須指明具體 rc。
- .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜verdict 列（本 PR 改動的行）把 done-audit.sh 列為 acc_verdict 呼叫端；grep 全 scripts/ 確認 acc_verdict 只被 pump.sh:386 呼叫，done-audit 走 done_verdict.py。文件與實作不符。

已讀 checks.md、files.txt、PR.diff 全文。已確認：STAMP 於 lib-roles.sh:212 定義；acc_stale／deploy_slots／deploy_contains 無循環匯入；ACCEPT-procedure-pm.md 步驟 4 的錨點（第 21、28 行）存在；rc 形式的 regex 與其餘 test_* 預期以讀碼推演一致。未執行測試（review 權限僅 Read／Grep／Glob／Edit），以上為讀碼結論。

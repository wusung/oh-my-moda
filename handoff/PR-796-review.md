**Task ID:** PR-796-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #796（分支 `pr/proc-hidden`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b16db714b507608883b455ed71bdf4557b88115f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/PR.diff | 525／46 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b16db714b507608883b455ed71bdf4557b88115f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-796-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b16db714b507608883b455ed71bdf4557b88115f
**Review：** FAIL
- scripts/py/wt_target_gc.py｜需求待釐清｜judge 約第 251 行的 D-187 證據檢查先於 busy_procs 的孤兒 ommd 例外執行：孤兒 ommd（ppid＝1、exe 讀不到）若 PWD／cmdline 證據落在 worktree 內，該 target 恆為 KEEP，等同 2026-12-23 GC-backport-target 修掉的「約 30 個 target/ 永遠 KEEP」情況再現。scripts.md 同時保留「孤兒 ommd 例外」文字，未說明證據涵蓋時孤兒是否仍阻擋。請 coordinator 裁決：孤兒 ommd 證據是否豁免（維持 fail-closed 或恢復 TARGET），並同步更新 scripts.md 該列。

本次審查範圍為 18 個檔、+525／-46，對應 commit 9e930308f（hooks-test fixture）與 53f4844b0（D-187：讀不到 /proc 連結的行程不視為閒置）。D-187 判準、覆蓋規則（證據須等於或在候選之下，家目錄類上層證據不涵蓋子路徑）、無證據 ommd 涵蓋全部、非 ommd 守護程序不涵蓋、wt-cleanup 的 UNKCOV 失敗即 ALL（fail-closed）、tmp_gc／sandbox_gc／wt_sweommd／park_wait 的接線與假 /proc 測試均與 commit 宣稱一致，未見實作錯誤。未改動 scripts/py/pr_policy.py，無資源類／策略面路徑。自動檢查的「疑似憑證」hooks-test.sh:789–790 位於本 PR diff 之外（diff 僅改第 39 行），屬既有內容；本審查工具無法讀取 PR head 上該行，未能逐字驗證，建議 coordinator 確認是否為測試用假值。非阻擋的細節：test_wt_target_gc.py 新增的測試同時設定 WT_TARGET_GC_PROC 與 WT_SWEOMMD_PROC，diff 內未見新增程式讀取前者，實際生效者待 coordinator 確認；test_tmp_gc.py 末行補了換行，屬無關的格式變動。

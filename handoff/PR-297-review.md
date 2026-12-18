**Task ID:** PR-297-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #297（分支 `pr/round-limit-close-tail`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d989513a4722d7b370089efe8c1f0f0214cacef5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-297/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-297/PR.diff | 47／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-297/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-297/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-297/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d989513a4722d7b370089efe8c1f0f0214cacef5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-297-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

三檔改動彼此對應：`automation.md` 僅將 rule 15 的 round-tail 與 round-limit-lead 處理寫入文件；`work_audit.py` 補上 `ROUND_TAIL_RE` 與 `round_tail()`，使 `reply_closed` 連同檔尾 `## 退回第 N 次` 段一起掃描結案標記，並新增 round-limit-lead.md 在 `round_waiting` 為 False 且 main 已有該 Task ID 程式碼 commit 時視為已結；`test_work_audit.py` 補兩測試，分別覆蓋「退回段後的 Done／引用派出單算已結、舊段 Done ＋ 新退回段仍 STALE、非退回段不算」與「task 已合入 main 且不等 lead 算已結、仍等 lead 裁決仍列、未合入 STALE」。自動檢查皆符：crates 外檔與 scripts/.claude 路徑在審查範圍內；無備份/暫存檔、無衝突標記、無憑證外洩；未刪除既有行為、無無關改動、未繞過防護；commit 訊息與實作一致。引用符號 `code_landed`、`reply_region`、`CLOSE_RE`、`pr_lib.round_waiting` 已確定存在。

**Head：** d989513a4722d7b370089efe8c1f0f0214cacef5
**Review：** PASS

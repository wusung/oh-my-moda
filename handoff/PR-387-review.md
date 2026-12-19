**Task ID:** PR-387-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #387（分支 `pr/shared-fail-recheck`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ef1154cb50c8e58a9364ff36f8ced6b22549431b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-387/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-387/PR.diff | 305／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-387/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-387/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-387/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ef1154cb50c8e58a9364ff36f8ced6b22549431b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-387-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

審查完畢：commit 宣稱「多分支共同失敗 WAIT 中 main 已前進 → 自動併 origin/main 重推 PR 分支」，已全面實現。`scripts/py/main_broken.py` 的 `pr-wait` 在判為多分支共同失敗的 WAIT 時，寫入模式下呼叫新增的 `scripts/py/shared_recheck.py`（`shared_recheck.maybe`），並將「已自動併 origin/main 重推（新 head …），等新 CI」附在 WAIT 訊息後。`shared_recheck.py` 以 `merge-tree --write-tree`＋`commit-tree`（第一親代 PR head、第二親代 origin/main；衝突則不動作）建立合併 commit，本機分支以 `git merge --ff-only` 前進（worktree 有未提交追蹤檔改動則不動）、未 checkout 則以 `update-ref`（舊值＝PR head）原子建立，再以 `push-remote.sh --branch`（`OMMD_PR_PUSH=1`、不 force、不 `gh run rerun`，仍過 gitleaks）重推；同一 (PR, head) 600 秒節流（`.pump/shared-recheck-<n>`），失敗原因只寫 `patrol.log`，不寫 verify-fail、不算輪數、不通知作者。參考文件已同步：`.claude/skills/oh-my-moda-workflow/reference/lifecycle.md` §3.11 與 `scripts.md` 中 `main_broken.py` 說明均已改，並新增 `shared_recheck.py` 一行；測試方面新增 `scripts/tests/test_shared_recheck.py`，並補 `scripts/tests/test_main_broken.py` 的 `maybe` mock 與呼叫次數斷言。未發現明顯正確性 bug（例外皆被吞並回空字串，gh 失敗視為不動作）、未刪除既有行為、無無關改動、無繞過防護（未使用 force push / `gh run rerun`，推送仍走 `push-remote.sh` 的 gitleaks 與 fast-forward 檢查）、無憑證或憑證路徑外洩、無備份／暫存檔、無衝突標記；自動檢查列出的項目均非問題。

**Head：** ef1154cb50c8e58a9364ff36f8ced6b22549431b
**Review：** PASS

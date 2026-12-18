**Task ID:** PR-351-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #351（分支 `pr/swe-tab-label-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** c0a361b79f7eb6560851d12903f739d851339aea
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-351/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-351/PR.diff | 243／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-351/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-351/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-351/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c0a361b79f7eb6560851d12903f739d851339aea`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-351-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c0a361b79f7eb6560851d12903f739d851339aea
**Review：** PASS

已讀完 checks.md、files.txt 與 PR.diff 全檔，並交叉核對 herdr-prompt-guard.sh、swe_tab_label.py、兩份 reference 與 hooks-test.sh／test_swe_tab_label.py。判斷：
1. 兩 commit 目的均達成：新增 `scripts/py/swe_tab_label.py` 做 `herdr tab create --label (rel-)swe-<n>` 編號撞號檢查（開著的 tab 同號，或本機／origin 已有同號分支且 `--cwd` 不在該分支 worktree 內 → 擋下）；guard 呼叫為一行，python 非零退出即 `deny`（fail-closed）；測試用 `sys.path.append` 而非 `insert(0`。
2. 無正確性缺陷：編號採 `(?:^|[-/])(?:rel-)?swe-(\d+)$` 完全比對，rel-swe 與 swe 視為同號；cwd 經 `realpath` 與 worktree 路徑比較，自身 worktree 放行；未指定 `--cwd` 且有分支衝突則擋；參數錯誤 exit 2。
3. 無刪除既有行為、無關改動、繞過防護，亦無新增憑證外洩（guards.md:8/:12 與 hooks-test.sh:715/716 的 `moda-master-key` 僅為該檔既有行，非本 PR 改動行）。reference（guards.md、scripts.md）與實作、測試已同步更新。
4. 新增 e2e 測試與 fake herdr 的 `tab list` 輸出格式相容，斷言與實作一致（開著 tab 同號／他 worktree 分支／未給 --cwd 擋下，自身 worktree 放行）。

**Task ID:** PR-723-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #723（分支 `pr/gc-backport-target`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** fc7703899b0bd751308f843d17b9a49b41641667
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-723/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-723/PR.diff | 74／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-723/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-723/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-723/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `fc7703899b0bd751308f843d17b9a49b41641667`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-723-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fc7703899b0bd751308f843d17b9a49b41641667
**Review：** PASS

摘要：改動符合 commit 目的。`<名稱>-backport-vX.Y.Z` 只有在主 repo 存在正式版 tag `vX.Y.Z` 時才解除名稱保護；只有 rc tag、版號格式不符、`git show-ref` 非 0（含逾時的 127）都維持保護。`release/*`、`hotfix/*`、develop、main 分支的保護先判定，不受例外影響。pane／行程 cwd、閒置門檻、`safe_target` 路徑檢查與刪除前重判都照舊套用；normal 模式先擋 OPEN PR，再以正式版 tag 取代合入條件；刪除範圍仍只有 `oh-my-moda/target`。

測試涵蓋兩種模式、使用中、閒置不足、OPEN PR、只有 rc tag、無 tag、tag 查詢失敗與實際刪除。本次審查只讀，未執行測試。automation.md 與 scripts.md 已同步；未見無關改動、繞過防護或憑證外洩。

非阻擋備註：lifecycle.md §7 的 target-gc 摘要仍寫「受保護名稱不碰」，未提已出版 backport 的例外；該段已註明細節見 automation.md 規則 16，可於下次修訂時補上。

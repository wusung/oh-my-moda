**Task ID:** PR-196-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #196（分支 `pr/secret-name-rs`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 535d2f3d167ba8fcf34c0809d0ca9d72a8627b17
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/PR.diff | 21／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `535d2f3d167ba8fcf34c0809d0ca9d72a8627b17`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-196-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 535d2f3d167ba8fcf34c0809d0ca9d72a8627b17
**Review：** PASS

兩個 commit 分別落實 2026-12-16 的使用者決定：commit 535d2f3d 讓 task/fix 的需求／驗收 .md（oh-my-moda/docs/requirements\|acceptance/\*）不套憑證檔名規則；commit d0b8e66b 讓 coordinator pr/* 改 .github/\*、scripts/hooks/\*、scripts/git-hooks/\*、pr_policy.py 由 review PASS＋CI 流程自動合併，task/fix 碰到仍 user-merge。程式碼中 path_class（僅 pr-open/pr-land 呼叫的 pr/* 路徑）與 sensitive_reason（僅 kind=="pr"）對「防護／CI」與「合併策略（pr_policy.py）」豁免 USER，push_policy 的 KIND="push" 不豁免，推 main 的 push_policy 清單未動；測試（test_each_policy_entry、test_path_class、test_secret_like_names）與 lifecycle.md 已同步更新。未發現邏輯錯誤、憑證外洩、備份暫存檔、衝突標記或防護繞過。

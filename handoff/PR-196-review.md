**Task ID:** PR-196-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #196（分支 `pr/secret-name-rs`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d0b8e66b8185673e4c11e03dc44a46cfab605c9b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/PR.diff | 15／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-196/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d0b8e66b8185673e4c11e03dc44a46cfab605c9b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-196-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d0b8e66b8185673e4c11e03dc44a46cfab605c9b
**Review：** PASS

本 PR（pr/secret-name-rs，d0b8e66b）把 coordinator pr/* 觸及 `.github/**`、`scripts/hooks/**`、`scripts/git-hooks/**`、`scripts/py/pr_policy.py` 由 user-merge 改為「review agent PASS＋CI 通過後由流程自動合併」，`.claude/settings*.json`、資源上限、`AGENTS.md`／`CLAUDE.md`、憑證檔名、符號連結、git 屬性、task／fix 觸碰防護等維持 user-merge。四檔改動彼此一致：`pr_policy.py` 新增 `PR_AUTO_REASONS`，`path_class`／`sensitive_reason` 在 `kind == "pr"` 時不將上述兩類視為 USER；`test_pr_policy.py` 與 `pr-flow-test.sh` 預期已同步調整（pr/* 者為 auto／白名單輸出、非 pr 類別與 push 仍為 user-merge）；`lifecycle.md` 合併分級段落已按 2026-12-16 決策重寫。未發現邏輯錯誤、錯誤被吞掉、引號／跳脫問題、刪除既有行為、無關改動、防護繞過、憑證外洩、備份／暫存檔或衝突標記；`git diff` 失敗仍視為分級失敗。

非阻塞觀察：`pr_policy.py` 模組說明仍寫「user-merge（所有類別 batch／pr／task／fix）」並將 `.github`／`hooks`／`pr_policy.py` 列為無條件 user-merge，與程式碼、測試、`lifecycle.md` 在 pr/* 例外上不符，建議補齊該說明，不影響本次合併。

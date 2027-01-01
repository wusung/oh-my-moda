# D-393 PR #1199 verify-fail（head 7916aca27a8160712b0e231f417d104741f73dd2）

## 意見（來自 PR-1199-review.md，review agent FAIL，清單 3 行）

- D-393｜實作缺陷｜參數名稱錯誤：REQ-250 §5.5.1 與 AC-250-06-02 定義 Grep 布林參數為 `-i`，實作卻為 `case_insensitive`，傳入 `-i` 會被忽略（`-i` 不在 input_schema，`additionalProperties: false` 會拒絕），AC-250-06-02 未如規格達成（grep.rs input_schema 欄位宣告與參數解析，PR.diff 新增段；套用後約 grep.rs:105-112、131-136、141-144）。
- D-393｜實作缺陷｜截斷誤報：search_bytes 在比對前即以 `matches.len() >= head_limit` 提前回 true；輸入「剛好 head_limit 筆比對，其後僅不符行」時仍附 `[Showing results with pagination = limit: N]`，誤導模型認為還有結果，且截斷提示未說明以 offset 取得其餘（grep.rs search_bytes，套用後約 grep.rs:240-241；D-393-lead.md 裁決 2）。
- D-393｜實作缺陷｜PR 1 範圍未完成：缺 offset、-A/-B/-C/context、-n、-o、multiline，缺 HiddenPaths/讀取圍檔下的上下文行與 multiline 測試各一，未將新欄位登記 oh-my-moda-config/src/permission_rules/param.rs（已確認無 head_limit/case_insensitive 註記），亦無使用說明（D-393-lead.md 缺項 2、3、6 與步驟 2/4；merge-platform 同為「暫緩合併：PR 1 範圍未完成」）。

## 建議修正點

1. 將 `case_insensitive` 改為 `-i`（布林，加入 input_schema，與 REQ-250 §5.5.1、AC-250-06-02 對齊）。
2. 修正 `search_bytes`：先比對再判斷 `matches.len() >= head_limit`；截斷提示需說明以 `offset` 取得其餘結果。
3. 完成 PR 1 剩餘參數：`offset`、`-A`、`-B`、`-C`、`context`、`-n`、`-o`、`multiline`；補 HiddenPaths/讀取圍檔下的上下文行與 multiline 測試各一。
4. 將新欄位登記到 `oh-my-moda-config/src/permission_rules/param.rs` 欄位表。
5. 補充使用說明（標「v0.12.0 起，尚未出版」，寫明超過 250 筆會截斷）。
6. 在同一 worktree、同一分支（D-393-swe-20262842）補齊後重推；完成後只通知 lead，不執行 `task_pr.py`；重推與解除暫緩由 lead 處理。

**分類：** 實作缺陷

## 重驗：PR #1199 與 main 衝突（head 0056a1f4aaf0d73e36ae75bf8e26eef0548e4697）
**來源：** 推進器（pr_pump.py scan）：分支 `D-393-swe-20262842` 的 PR #1199 與 main 衝突（head 0056a1f4aaf0d73e36ae75bf8e26eef0548e4697），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-393` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1199 CI FAIL（run 53089461919）（head 74bfdb65b6c81c8944951861eceb756a94a2d9eb）
**來源：** 任務分支 `D-393-swe-20262842` 的 PR #1199 CI FAIL（run 53089461919）（head 74bfdb65b6c81c8944951861eceb756a94a2d9eb），PR https://github.com/wusung/oh-my-moda/pull/1199
**失敗項目**：CI FAIL（run 53089461919）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa305_mcp_tools::ac07_tools_list_is_bounded_by_mcp_timeout run=53089461919 base=53082258227

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-393` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

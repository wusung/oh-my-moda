**Task ID:** SA-193
**來源：** lead 審查：分支 `SA-193-swe-20263045` 的 PR #1233（head cd816df8b88c6a9bf0103ed026213b1a76f99378）
**退回原因：** review-fail

## 重驗：PR #1233 lead 審查不通過（head cd816df8b88c6a9bf0103ed026213b1a76f99378）
**來源：** 任務分支 `SA-193-swe-20263045` 的 PR #1233（head cd816df8b88c6a9bf0103ed026213b1a76f99378），PR https://github.com/wusung/oh-my-moda/pull/1233
**失敗項目**：lead 審查（合入 main 前擋下）；CI lint FAIL

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md` 的「Lead 審查 `cd816df8b8`」一節，八項全部處理。在原 worktree 併 main、`quick_test` QUICK PASS（本機不跑 cargo），以 `task_pr.py open SA-193` 重推。

**分類：** 實作缺陷

## 重驗：PR #1233 review agent FAIL（head cd816df8b88c6a9bf0103ed026213b1a76f99378）
**來源：** 任務分支 `SA-193-swe-20263045` 的 PR #1233 review agent FAIL（head cd816df8b88c6a9bf0103ed026213b1a76f99378），PR https://github.com/wusung/oh-my-moda/pull/1233
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-193｜實作缺陷｜`crates/oh-my-moda-agent/src/agent.rs` 共 804 行內容，超過 module_lint FILE_MAX 800（CI 必要規範）；此為新違規或基準超出均必 FAIL，swe 回報「MODULE-LINT OK」與事實不符，CI lint 不綠不可合入（webfetch.rs/agent.rs 的改動只增行未拆模組）。
> SA-193｜實作缺陷｜`crates/oh-my-moda-agent/src/tool/webfetch.rs` fetch() 以 `response.bytes().await?` 先將整體 body 讀入記憶體再截斷（webfetch.rs:162），未做到 10 MB 上限邊讀邊停；truncation 若落在多位元組字元中間，text/plain 走 `String::from_utf8` 失敗並回「binary or unsupported content type」錯誤，違反 FR-193-02「截斷並標註，不得回 binary 錯誤」。
> SA-193｜實作缺陷｜錯誤訊息洩漏完整 URL（含 userinfo 密碼與查詢字串）:`validate_url` 的 `invalid URL: {url}`、`userinfo not allowed in URL: {url}`、`URL has no host: {url}`（webfetch.rs:81/87/89）；非 2xx 回帶 `final URL: {final_url}`（webfetch.rs:157）；reqwest 連線/TLS 錯誤經 `request_error` 原樣 to_string（含 URL）。違反安全條件:錯誤／日誌不得含查詢字串與憑證；AC-193-04 userinfo 拒絕時仍把密碼印進錯誤訊息。
> SA-193｜實作缺陷｜AC-193-04 未文件化:`https://user:pass@host/` 採「拒絕」，但 docs/usage.md（repo 根目錄）未記錄 userinfo 處理方式（Grep 確認 usage.md 無 userinfo／密碼相關 WebFetch 文件），違反「擇一並文件化」。
> SA-193｜實作缺陷｜`remove_tag_block`（webfetch.rs:336 起）對 `<script\r`（境界清單無 `\r`）與 `<style-x>`（`<style` 後緊 `-` 非境界字元）提早 break，將其餘 HTML 原樣輸出，標籤與腳本內容混入純文字，FR-193-03 HTML→文字 於此類輸入失效。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-193` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1233 lead 審查不通過（head ee233c253e2f080144b8c42386eb1ea6c4d3f7a1）
**來源：** 任務分支 `SA-193-swe-20263045` 的 PR #1233（head ee233c253e2f080144b8c42386eb1ea6c4d3f7a1），PR https://github.com/wusung/oh-my-moda/pull/1233
**失敗項目**：lead 審查（合入 main 前擋下）

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md` 的「Lead 重審 `ee233c253e`」一節，七項全部處理。在原 worktree 併 main、`quick_test` QUICK PASS（本機不跑 cargo），以 `task_pr.py open SA-193` 重推。

**分類：** 實作缺陷

## 重驗：PR #1233 lead 審查不通過（head e53332beffe819ed7db9aa416a8553a2753afd65）
**來源：** 任務分支 `SA-193-swe-20263045` 的 PR #1233（head e53332beffe819ed7db9aa416a8553a2753afd65），PR https://github.com/wusung/oh-my-moda/pull/1233
**失敗項目**：lead 審查（合入 main 前擋下）；CI build-test FAIL

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-swe-20263045.md` 的「Lead 重審 `e53332beff`」一節，五項全部處理。併 main、`quick_test` QUICK PASS（含 agent 完整 `--lib`），以 `task_pr.py open SA-193` 重推。

**分類：** 實作缺陷

## 重驗：PR #1233 CI FAIL（run 53236471263）（head e53332beffe819ed7db9aa416a8553a2753afd65）
**來源：** 任務分支 `SA-193-swe-20263045` 的 PR #1233 CI FAIL（run 53236471263）（head e53332beffe819ed7db9aa416a8553a2753afd65），PR https://github.com/wusung/oh-my-moda/pull/1233
**失敗項目**：CI FAIL（run 53236471263）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 oh_my_moda_agent::tool::webfetch::tests::remove_tag_block_keeps_text_before_non_boundary_tag,oh_my_moda_agent::tool::webfetch::tests::sanitize_redirect_url_removes_userinfo_keeps_query run=53236471263 base=53188913091

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-193` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1233 與 main 衝突（head d01199f5bf26807f17a42411187db71e4560675b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-193-swe-20263045` 的 PR #1233 與 main 衝突（head d01199f5bf26807f17a42411187db71e4560675b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-193-swe-20263045 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-193` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1233 review agent FAIL（head d8b0e64f0c03a09775ce6f838e0ceb8b7400b235）
**來源：** 任務分支 `SA-193-swe-20263045` 的 PR #1233 review agent FAIL（head d8b0e64f0c03a09775ce6f838e0ceb8b7400b235），PR https://github.com/wusung/oh-my-moda/pull/1233
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-193｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/agent.rs:PR head 共 801 行（逐行讀取確認，結尾為空行），module_lint `len(lines) > FILE_MAX 800` → `VIOLATION file oh-my-moda/crates/oh-my-moda-agent/src/agent.rs 801 > 800` → `MODULE-LINT FAIL`，CI lint 強制，擋下合入。main 為 800 行，本 PR 淨增 1 行；合併單宣稱「800 行 ≤ module_lint FILE_MAX 800」與實測不符。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-193` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

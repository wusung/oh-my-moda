**Task ID:** SA-098
**來源：** 任務分支 `SA-098-swe-20261608` 的 PR #277 review agent FAIL（head 599952e7876e7f43f5863034b2c3d334e5b329c1），PR https://github.com/wusung/oh-my-moda/pull/277
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-098｜實作缺陷｜scripts/module-baseline.json 將 `interactive.rs::interactive_loop` 基準由 277 下修為 270，但 interactive.rs 未被本 PR 異動；module_lint compare 會以實測 277 > 基準 270 判定新違規（`python3 -I scripts/py/module_lint.py` 回傳 exit 1），違反驗收「LINT_EXIT=0，未引入新違規」。baseline 動作限於 settings.rs 1529→1519，interactive_loop 一項應還原。
> SA-098｜實作缺陷｜`modifier_flags` 將 `meta` 修飾鍵映射到 alt 旗標（crates/oh-my-moda-config/src/settings/keybindings.rs），與 `KeySeq.meta` 文件（cmd／win）及 `cmd|command|super|win` 分支矛盾，導致 `meta+x` 與 `cmd+x` 不等价；應將 `meta` 歸入 meta 旗標分支。
> SA-098｜實作缺陷｜保留鍵僅發警告仍寫入索引（`KeybindingsIndex::build` 命中保留鍵後未 `continue`），違反 FR-078-05／AC-078-04「保留鍵不得被綁定、以保留鍵行為為準」；應略過該綁定並僅保留警告。
> SA-098｜需求待釐清｜AC-078-06 規定 `ctrl+ k`「被解析為 chord 並警告」，實作因 `split_whitespace` 導致該鍵解析失敗（invalid_key、略過），且 `has_plus_space` 警告分支在成功解析後不可達；行為與警告分類與需求不符，請釐清預期並調整。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-17 19:19:19 PM —— dev 要做：(1) 還原 `scripts/module-baseline.json` 將 `interactive.rs::interactive_loop` 基準由 270 還原為 277，僅保留 settings.rs 1529→1519 的 baseline 下修，確保 `python3 -I scripts/py/module_lint.py` exit 0、未引入新違規（LINT_EXIT=0）；(2) 修正 `crates/oh-my-moda-config/src/settings/keybindings.rs` `modifier_flags`，將 `meta` 修飾鍵歸入 meta 旗標分支（不再映射到 alt），使 `meta+x` 與 `cmd+x` 等价；(3) 修正 `KeybindingsIndex::build` 命中保留鍵後 `continue`，略過該綁定並僅保留警告，保留鍵不得被綁定（FR-078-05 / AC-078-04）；(4) 依 REQ-078（已修訂 commit 86a0bbaf）實作 AC-078-06：`ctrl+ k`（`+` 旁有空白）先發出 `has_plus_space` 警告，隨後解析為 chord `ctrl+k`；警告必須在解析成功前發出，不可在成功解析後才不可達。dev 不做：無。REQ：oh-my-moda/docs/requirements/sa/REQ-078-keybindings.md（已修訂 commit 86a0bbaf）。

## 重驗：PR #277 review agent FAIL（head c7b2a84abf81b54aaa643ae59b6e3ea1afb20f6f）
**來源：** 任務分支 `SA-098-swe-20261608` 的 PR #277 review agent FAIL（head c7b2a84abf81b54aaa643ae59b6e3ea1afb20f6f），PR https://github.com/wusung/oh-my-moda/pull/277
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-098｜實作缺陷｜scripts/module-baseline.json 將 settings.rs 基準由 1529 下修為 1519，但套用 diff 後 settings.rs 實際為 1520 行（以 `mod tests;` 結尾，末端多一空行）；`python3 -I scripts/py/module_lint.py` compare 會回報 `VIOLATION file ...settings.rs 1520 > 基準 1519`，exit 1，與驗收條件 LINT_EXIT=0 及「未引入新違規」矛盾。baseline 下修過度，應以 --write-baseline 重測並以正確數值重新 commit。
> SA-098｜需求待釐清｜oh-my-moda/crates/oh-my-moda-cli/src/commands/keybindings.rs:143-147 註解引用 NFR-078-02（keybindings 檔解析失敗不得使 CLI 無法啟動，應退回預設綁定並記錄警告），但 run() 解析失敗分支僅 eprintln 並 std::process::exit(1)，既無退回預設，訊息「已退回預設綁定」與實作不符；需釐清是落實 fallback 還是修正註解。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-17 20:01:18 PM —— dev 要做：(1) 以 `python3 -I scripts/py/module_lint.py --write-baseline` 重測 settings.rs，正確基準數值為 1520（套用 diff 後實測行數），重新 commit 至原分支，確保 `python3 -I scripts/py/module_lint.py` exit 0、未引入新違規（LINT_EXIT=0）；(2) 依 SA 釐清 commit 0538d055 實作：keybindings.rs run() 解析失敗分支不再 `std::process::exit(1)`，改為僅 `eprintln` 記錄警告並繼續，CLI 仍可啟動並使用預設綁定，註解與實作一致，符合 NFR-078-02「keybindings 檔解析失敗不得使 CLI 無法啟動；退回預設綁定並記錄警告」。dev 不做：無。REQ：oh-my-moda/docs/requirements/sa/REQ-078-keybindings.md（已修訂 commit 0538d055）。

## 重驗：PR #277 CI FAIL（run 50051383459）（head de6990bf3fbfd67fa2195f544653069a91170b33）
**來源：** 任務分支 `SA-098-swe-20261608` 的 PR #277 CI FAIL（run 50051383459）（head de6990bf3fbfd67fa2195f544653069a91170b33），PR https://github.com/wusung/oh-my-moda/pull/277
**失敗項目**：CI FAIL（run 50051383459）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50051383459 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #277 CI FAIL（run 50056356764）（head 4d755d86b14f95b21e835cf9e5dad992d1f067f9）
**來源：** 任務分支 `SA-098-swe-20261608` 的 PR #277 CI FAIL（run 50056356764）（head 4d755d86b14f95b21e835cf9e5dad992d1f067f9），PR https://github.com/wusung/oh-my-moda/pull/277
**失敗項目**：CI FAIL（run 50056356764）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50056356764 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #277 CI FAIL（run 50065067947）（head 9ab9fdc76b28580a8e4fc6e61df22c8d482cbed0）
**來源：** 任務分支 `SA-098-swe-20261608` 的 PR #277 CI FAIL（run 50065067947）（head 9ab9fdc76b28580a8e4fc6e61df22c8d482cbed0），PR https://github.com/wusung/oh-my-moda/pull/277
**失敗項目**：CI FAIL（run 50065067947）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50065067947 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #277 CI FAIL（run 50072932452）（head 344722954ad6c07c13356b9eddb58cf820508bb1）
**來源：** 任務分支 `SA-098-swe-20261608` 的 PR #277 CI FAIL（run 50072932452）（head 344722954ad6c07c13356b9eddb58cf820508bb1），PR https://github.com/wusung/oh-my-moda/pull/277
**失敗項目**：CI FAIL（run 50072932452）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50072932452 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #313 CI FAIL（run 50218128484）（head e59746eddba58312f56851cc7e541195cf4e221a）
**來源：** 任務分支 `SA-098-swe-20261690` 的 PR #313 CI FAIL（run 50218128484）（head e59746eddba58312f56851cc7e541195cf4e221a），PR https://github.com/wusung/oh-my-moda/pull/313
**失敗項目**：CI FAIL（run 50218128484）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50218128484 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #313 與 main 衝突（head 4f92789845399639a16a9a61d76fb08bcad93157）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-098-swe-20261690` 的 PR #313 與 main 衝突（head 4f92789845399639a16a9a61d76fb08bcad93157），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-098` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

**Task ID:** D-220
**暫停：** 使用者 2026-12-26 指示由 chat 在原 worktree 直接修，推出新 head 後移除本行；不要派 swe。
**來源：** 任務分支 `D-220-swe-20262457` 的 PR #844 review agent FAIL（head 97982e364af708afee44f6c24b9b21e46c85bdd2），PR https://github.com/wusung/oh-my-moda/pull/844
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-220｜實作缺陷｜acceptEdits 逐段判定的連結防護有兩個缺口，會不經詢問存取工作目錄外的檔案（前置狀態:工作目錄有 `d/link` 指向目錄外、`e` 不存在）。(1) `<` 讀取未套用 `linked`:allow `Bash(cat *)`、acceptEdits，執行 `mv d e && cat < e/link/f`。`mv` 由 acceptEdits 放行並設 `linked`，但 `oh-my-moda/crates/oh-my-moda-config/src/permission_rules/bash/allow.rs:150` 的 `approve_read` 只傳 `self.moved`；判定時 `e` 不存在，路徑被視為在工作目錄內，結果 Allow，執行時讀到目錄外檔案且沒有 `Read` 規則（違反 FR-153-35；同檔 173 行的 `tee` 有用 `self.moved || self.linked`）。(2) 迴圈未回頭套用 `linked`:acceptEdits、沒有任何規則，執行 `for i in 1 2; do to

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-220` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

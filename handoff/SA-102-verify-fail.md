**Task ID:** SA-102
**來源：** 任務分支 `SA-102-swe-20261621` 的 PR #281 review agent FAIL（head f0dd4732abf4cab239348a22af19abca72553af5），PR https://github.com/wusung/oh-my-moda/pull/281
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-102｜實作缺陷｜首次安裝會失敗:`atomic_replace_with_backup`（install.rs:265）未檢查現行執行檔是否存在，直接 `fs::rename(exe, prev)` 更名為 `.prev` 備份；不存在時（新安裝）回傳 Io 錯誤並中斷安裝，違反 REQ-102「安裝或更新」及 AC-102-01/02/03。應先判斷 `exe` 是否存在，不存在則跳過備份步驟。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #281 CI FAIL（run 50064234385）（head f6949fc4ae2c77e309a88cb8f5d6b7b2f077c9f2）
**來源：** 任務分支 `SA-102-swe-20261621` 的 PR #281 CI FAIL（run 50064234385）（head f6949fc4ae2c77e309a88cb8f5d6b7b2f077c9f2），PR https://github.com/wusung/oh-my-moda/pull/281
**失敗項目**：CI FAIL（run 50064234385）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50064234385 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #281 CI FAIL（run 50071336655）（head 34258d01cbbf70b9c6e31d5f90a7c0b043dcddd2）
**來源：** 任務分支 `SA-102-swe-20261621` 的 PR #281 CI FAIL（run 50071336655）（head 34258d01cbbf70b9c6e31d5f90a7c0b043dcddd2），PR https://github.com/wusung/oh-my-moda/pull/281
**失敗項目**：CI FAIL（run 50071336655）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50071336655 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #281 CI FAIL（run 50076241689）（head 0ee591930e7a1c49174c0bf49e18a3cec38819d7）
**來源：** 任務分支 `SA-102-swe-20261621` 的 PR #281 CI FAIL（run 50076241689）（head 0ee591930e7a1c49174c0bf49e18a3cec38819d7），PR https://github.com/wusung/oh-my-moda/pull/281
**失敗項目**：CI FAIL（run 50076241689）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50076241689 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

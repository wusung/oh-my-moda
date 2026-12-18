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

## 重驗：PR #281 review agent FAIL（head 7fffe41660409ab296b6162a74db85e00b916ef4）
**來源：** 任務分支 `SA-102-swe-20261621` 的 PR #281 review agent FAIL（head 7fffe41660409ab296b6162a74db85e00b916ef4），PR https://github.com/wusung/oh-my-moda/pull/281
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-102｜需求待釐清｜oh-my-moda/scripts/module-baseline.json（新檔，43 行）未於任務說明、提交訊息與驗收條件中提及，repo 亦無程式碼消費此檔，與 REQ-102 安裝子命令無關；需確認是移出本 PR，或歸屬平台 module_lint 基準任務後再合入。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-17 23:16:37 PM —— PM 裁決採 REQ-102 方案 (a)（REQ-102 已修訂 commit 113b85f7）：`oh-my-moda/scripts/module-baseline.json`（43 行）記錄 module_lint CI 基線，與 install 安裝子命令無關，亦未於任務說明、提交訊息與驗收條件中提及；移出 SA-102 PR #281，由平台 module_lint 基準任務另行處理，不與本 PR 合入。dev 要做：(1) 從 SA-102 PR #281 分支移除 `oh-my-moda/scripts/module-baseline.json` 新檔；(2) 修正 `oh-my-moda/crates/oh-my-moda-cli/src/commands/install.rs:265` `atomic_replace_with_backup`，先判斷現行執行檔 `exe` 是否存在，不存在（新安裝）則跳過備份步驟，避免 `fs::rename(exe, prev)` 回傳 Io 錯誤中斷安裝（違反 REQ-102 及 AC-102-01/02/03）；(3) 修正首次安裝失敗問題，使 `install latest`/`install stable`/`install 1.2.3` 在新安裝時不因備份步驟而中斷。dev 不做：不將 module-baseline.json 歸入 SA-102 範圍、不補充與安裝子命令無關的任務說明與驗收條件（延到平台 module_lint 基準任務）。REQ：oh-my-moda/docs/requirements/sa/REQ-102-install-command.md（已修訂 commit 113b85f7，新增「範圍釐清（SA-102 / PR #281 驗收失敗後補）」段落）。

## 重驗：PR #281 CI FAIL（run 50088452692）（head 731e5ba216aeead269c2a6c4b8030e68032e4398）
**來源：** 任務分支 `SA-102-swe-20261621` 的 PR #281 CI FAIL（run 50088452692）（head 731e5ba216aeead269c2a6c4b8030e68032e4398），PR https://github.com/wusung/oh-my-moda/pull/281
**失敗項目**：CI FAIL（run 50088452692）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50088452692 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #328 CI FAIL（run 50275353626）（head 63ba6c998d76ec2c8d4f819e05619677d7a3cd8a）
**來源：** 任務分支 `SA-102-swe-20261717` 的 PR #328 CI FAIL（run 50275353626）（head 63ba6c998d76ec2c8d4f819e05619677d7a3cd8a），PR https://github.com/wusung/oh-my-moda/pull/328
**失敗項目**：CI FAIL（run 50275353626）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50275353626 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

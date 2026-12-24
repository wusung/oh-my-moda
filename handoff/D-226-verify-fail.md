**Task ID:** D-226
**來源：** 任務分支 `D-226-swe-20262345` 的 PR #740 review agent FAIL（head e82cc0987712d5900e3ebf1762013651990f6607），PR https://github.com/wusung/oh-my-moda/pull/740
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-226｜實作缺陷｜`allowWrite` 或附加目錄的路徑無法解析時，沙箱照常執行命令，卻不固定、也不登記該路徑，命令因此能留下指向外部的連結，下一個會話會把新目標當成可寫（違反 FR-073-21、FR-073-23；含 D-227a）。位置:`tool/sandbox/policy.rs:95` 的 `filter_map(walk)` 直接略過 `None`；另 `tool/sandbox/restore.rs` 的 `(None, Err(_)) => Ok(None)` 把讀取失敗當成「不是連結」並移除登記。情境與修正方向見下文。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-226` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #740 review agent FAIL（head 46e9d6cc264241997073d1bc8dad36710ba28994）
**來源：** 任務分支 `D-226-swe-20262345` 的 PR #740 review agent FAIL（head 46e9d6cc264241997073d1bc8dad36710ba28994），PR https://github.com/wusung/oh-my-moda/pull/740
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-226｜實作缺陷｜`tool/sandbox/policy.rs:155-156` 的 `protected()` 以現況連結判斷 `.git`、`.claude/skills` 等是否存在，沒有用登記目標。另一個沙箱命令正在移除連結時，後來的命令會漏掉這些位置的保護與登記，因此能改寫 git hooks／config 或技能檔並在結束後留存（違反 FR-073-22、FR-073-23「並行」）。情境與修正方向見下文。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-226` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #740 review agent FAIL（head e6256226e53860e2e6b24baee37576147c8e63a5）
**來源：** 任務分支 `D-226-swe-20262345` 的 PR #740 review agent FAIL（head e6256226e53860e2e6b24baee37576147c8e63a5），PR https://github.com/wusung/oh-my-moda/pull/740
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-226｜實作缺陷｜`tool/sandbox/mounts.rs:103-108` 的 `expect()` 只核對「位於本命令其他可寫目錄內」的掛載，最外層的可寫目錄（工作目錄，或專案外的 `allowWrite`、附加目錄）沒有核對。另一個會話的可寫範圍若涵蓋該目錄，就能在檢查之後、`bwrap` 掛載之前把它換成連結，使外部目標變成可寫。不符合交接單「修正輪 2」A.3（此時必須拒絕執行或仍受保護）。情境與修正方向見下文。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-226` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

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

## 重驗：驗收實測 AC-073-44 FAIL（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-226.md`）
**來源：** qa 實測，部署 ommd @ a72de298b，兩次重現；完整判定見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-226-AC44-triage.md`
**失敗項目**：AC-073-44 FAIL（時間窗內會話二執行 hook，hook 記錄 HOME 為會話二的 `a44-2/home`）

**原因（triage 程式碼讀取，視為資料）**：登記目錄由 `$HOME` 環境變數決定（`tool/sandbox/registry.rs:159` `dir()`；`oh-my-moda-config/src/link_registry.rs:138` `current()`，目錄 `:29`）。會話一的登記在 `a44/home` 下，會話二的 `HOME` 不同、讀不到登記，`current()` 回空 `Expected`，`place()` 回 `Direct`，直接開啟 `ommd.json`（指向 `evil.json`），hook 在沙箱外執行。違反 REQ-073 FR-073-23「寫入使用者的 state 目錄」與「並行：以最早登記的預期目標為準」。

**修正要求：**
- 同一 OS 使用者的所有會話，不論 `$HOME` 為何值，讀寫同一份登記。登記目錄不得只由 `$HOME` 環境變數決定（例如改由 passwd 家目錄 `getpwuid_r(geteuid())` 決定）；寫入端（`registry.rs` `dir()`）與讀取端（`link_registry.rs` `current()`、`make_reachable`）使用同一函式。
- 維持：登記目錄 0700、登記檔 0600、沙箱內登記目錄唯讀且仍被遮蔽（確認改位置後 masking 仍生效）。信任清單（`trust.rs`）不在本次範圍。
- 不改 AC-073-44 的測試流程與斷言，不以 `#[ignore]` 迴避，不把 `HOME` 改成相同。

**驗證（必做，貼實跑輸出）：**
1. 新增整合測試：同一使用者、兩個不同 `HOME` 的會話，會話一換 `ommd.json` 並保持到會話二啟動後，會話二不得執行 hook；同一 `HOME` 的對照情境也要通過。
2. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
3. 交 qa 重跑 `tests/acceptance/D-226.sh`：#44、#44 對照、#43 系列 PASS。

**分類：** 實作缺陷

## 重驗：PR #1192 merge-guard FAIL（head 526b3d510c85be276defff6eb2faaa4d0faf44c6）
**來源：** 任務分支 `D-226-swe-20262814` 的 PR #1192 merge-guard FAIL（head 526b3d510c85be276defff6eb2faaa4d0faf44c6），PR https://github.com/wusung/oh-my-moda/pull/1192
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-226` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

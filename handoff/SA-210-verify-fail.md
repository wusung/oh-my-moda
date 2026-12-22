**Task ID:** SA-210
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 merge-guard FAIL（head aed7d8059e67400bcfdb0a97ca4d657813886e63），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 273 40dbd96 comprehensive_test.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-005.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-023.sh:16 tool if echo "$out" | sed -n '/^● Bash(/,/^$/p' | tail -n +2 | head -1 | grep -q '^⎿'；40dbd96 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #30 merge-guard FAIL（head 7e907f40c6dd16ee817e86ce94b5c56a2c24e040）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 merge-guard FAIL（head 7e907f40c6dd16ee817e86ce94b5c56a2c24e040），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 875 行（新增 96）：oh-my-moda/crates/oh-my-moda-cli/src/main.rs(-853) oh-my-moda/crates/oh-my-moda-agent/src/agent.rs(-18) oh-my-moda/crates/oh-my-moda-agent/src/lib.rs(-1)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 273 40dbd96 comprehensive_test.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-005.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-023.sh:16 tool if echo "$out" | sed -n '/^● Bash(/,/^$/p' | tail -n +2 | head -1 | grep -q '^⎿'；40dbd96 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #30 merge-guard FAIL（head 8db8100471696c462cedb771cd2a8f0ddb88a7f6）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 merge-guard FAIL（head 8db8100471696c462cedb771cd2a8f0ddb88a7f6），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 273 40dbd96 comprehensive_test.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-005.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-023.sh:16 tool if echo "$out" | sed -n '/^● Bash(/,/^$/p' | tail -n +2 | head -1 | grep -q '^⎿'；40dbd96 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #54 merge-guard FAIL（head 4fd398dacca3a6b4e8cb213c1a2ed02537b059a9）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #54 merge-guard FAIL（head 4fd398dacca3a6b4e8cb213c1a2ed02537b059a9），PR https://github.com/wusung/oh-my-moda/pull/54
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 8162 行（新增 8017）：oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs.orig(-2572) oh-my-moda/crates/oh-my-moda-config/src/settings.rs(-1368) oh-my-moda/crates/oh-my-moda-cli/src/main.rs(-1242)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 f3b571a oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #63 與 main 衝突（head 5554ff560384ead43e51d88212f18e051c83486b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-1167` 的 PR #63 與 main 衝突（head 5554ff560384ead43e51d88212f18e051c83486b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；不在本機編譯（cargo 閘門擋 build／check／test，一律由 GitHub Actions 判定）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #63 review agent FAIL（head 5554ff560384ead43e51d88212f18e051c83486b）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #63 review agent FAIL（head 5554ff560384ead43e51d88212f18e051c83486b），PR https://github.com/wusung/oh-my-moda/pull/63
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜實作缺陷｜PR 說明僅宣稱移除 D-018.sh 與 crates/ 清理（.orig 檔、重複目錄），但實際 diff 觸及數百個與任務無關的檔案:.claude/skills/oh-my-moda-workflow/（新增 SKILL.md ＋ 7 份 reference 文檔）、.github/workflows/（ci.yml 549 行等 CI 設定）、AGENTS.md、READMEs、LICENSE、docs/batches/*、docs/qa/*、docs/test-reports/*、handoff/* 等；docs/requirements/backlog.md 被刪除（264 行）；docs/bootstrap/ommd-watch.md 變更 992 行。D-018.sh 並未在 diff 中實際刪除，反而新增 D-018.py，與說明與驗收條件不符。修改了 .claude/skills/*、.github/workflows/*、.gitignore、AGENTS.md 等敏感路徑，per checks.md 這些屬 PASS 後不自動合併、須使

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #63 CI FAIL（run 48861511496）（head 482903d9ee46265136d461ec1a03496063309263）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #63 CI FAIL（run 48861511496）（head 482903d9ee46265136d461ec1a03496063309263），PR https://github.com/wusung/oh-my-moda/pull/63
**失敗項目**：CI FAIL（run 48861511496）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 48861511496 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #63 review agent FAIL（head 8d7ec94148a35567fd05e1449168621f01485175）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #63 review agent FAIL（head 8d7ec94148a35567fd05e1449168621f01485175），PR https://github.com/wusung/oh-my-moda/pull/63
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜實作缺陷｜SA-210 僅為 CLI crate 補齊 unicode-width 依賴（修復 CI cargo build 失敗），實際 diff 卻將 main.rs 重寫為單一約 4500 行巨檔並刪除 app/args/editor/interactive/session_helpers/setup/tools 子模組，新增 session 管理、remote control、teleport、tmux、--from-pr、--ide、完整插件指令集（Install/List/Enable/Disable/Uninstall/Update/Validate/Details/Init/New/Test/Eval/Marketplace/Prune/RestoreSetAside/Tag/Configure）、ForwardSubagent／Subagent 子代理指令、plan mode、歡迎畫面等大量與任務無關的改動，並刪除 docs/acceptance/SA-049.md、docs/qa/SA-063-swe-1139.md、docs/test-reports
> SA-210｜實作缺陷｜loop_.rs 的 stdin_echo_suspended 移除了 cfg(unix) / cfg(not(unix)) 分支保護，直接呼叫 libc::tcgetattr 與 libc::STDIN_FILENO，非 unix 平台（如 Windows）會編譯失敗，是明顯的正確性缺陷。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #63 與 main 衝突（head 8d7ec94148a35567fd05e1449168621f01485175）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-1167` 的 PR #63 與 main 衝突（head 8d7ec94148a35567fd05e1449168621f01485175），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；不在本機編譯（cargo 閘門擋 build／check／test，一律由 GitHub Actions 判定）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #75 review agent FAIL（head 73ef69ba14d2231e13b31ce7d5e07ed7c19000ab）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #75 review agent FAIL（head 73ef69ba14d2231e13b31ce7d5e07ed7c19000ab），PR https://github.com/wusung/oh-my-moda/pull/75
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜實作缺陷｜oh-my-moda/crates/oh-my-moda-cli/Cargo.toml 補入 `unicode-width = { workspace = true }`，但 workspace 的 `[workspace.dependencies]`（oh-my-moda/Cargo.toml）並未定義 unicode-width，cargo build 會因此失敗，與任務宣稱「修正 CI cargo build 失敗」相反；且 cli crate 主程式碼 src/main.rs（已還回 main 的 256 行模組化版本）全文並無 `use unicode_width::UnicodeWidthStr` 或任何 unicode_width 用法，合併單所述「main.rs 使用但未宣告依賴」不符程式碼，該依賴並非必需。請退回 SA-210 原分支修正後重推。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #75 與 main 衝突（head 73ef69ba14d2231e13b31ce7d5e07ed7c19000ab）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-1167` 的 PR #75 與 main 衝突（head 73ef69ba14d2231e13b31ce7d5e07ed7c19000ab），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；不在本機編譯（cargo 閘門擋 build／check／test，一律由 GitHub Actions 判定）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #75 merge-guard FAIL（head c863d35ad115a409d9f119905862624c3ceb7c1a）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #75 merge-guard FAIL（head c863d35ad115a409d9f119905862624c3ceb7c1a），PR https://github.com/wusung/oh-my-moda/pull/75
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #219 review agent FAIL（head 95c5a8a8fd808ce5ea468bf3df8c4817425b8cc9）
**來源：** 任務分支 `SA-210-swe-20261510` 的 PR #219 review agent FAIL（head 95c5a8a8fd808ce5ea468bf3df8c4817425b8cc9），PR https://github.com/wusung/oh-my-moda/pull/219
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜需求待釐清｜REQ-207 FR-207-03／FR-207-09 規定輸入提示符必須為 `> `，但 `render::input_prompt` 在 `console::measure_text_width("❯") > 1` 時輸出 `❯ `（commit 訊息、PR 標題與 swe 筆記均明確採用 `❯ `），與 REQ 文字衝突；需 PM/Lead 裁決是改回 `> ` 還是變更 REQ，再決定是否合入。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-16 21:06:03 PM —— dev 要做：將 `render::input_prompt` 的輸入提示符從 `❯ ` 改回 `> `（ASCII 大於號），使輸入提示符與 REQ-207 FR-207-03／FR-207-09 與 AC-207-03／AC-207-09 一致（`> `）。只修本任務的問題，不動與提示符無關的檔案。dev 不做：不變更 REQ-207；不將提示符改為 `❯ ` 或其他 Unicode 字元（違反 FR-207-10 不客製化原則，使用者 2026-12-06 指示「對齊 Claude Code、不做客製化」）。REQ：docs/requirements/sa/REQ-207-interactive-layout.md（無修訂）。

## 重驗：PR #219 CI FAIL（run 49805248792）（head 80470a3abc3ce06c6b7ee5d0813f949a0b78c5a4）
**來源：** 任務分支 `SA-210-swe-20261510` 的 PR #219 CI FAIL（run 49805248792）（head 80470a3abc3ce06c6b7ee5d0813f949a0b78c5a4），PR https://github.com/wusung/oh-my-moda/pull/219
**失敗項目**：CI FAIL（run 49805248792）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49805248792 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #219 CI FAIL（run 49817739093）（head 1ac3b56d92596c49f473d207ddd86365a867f136）
**來源：** 任務分支 `SA-210-swe-20261510` 的 PR #219 CI FAIL（run 49817739093）（head 1ac3b56d92596c49f473d207ddd86365a867f136），PR https://github.com/wusung/oh-my-moda/pull/219
**失敗項目**：CI FAIL（run 49817739093）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49817739093 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #489 與 main 衝突（head c829171fd1dd392cc6037dcd02a90d67c62b176b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-20261952` 的 PR #489 與 main 衝突（head c829171fd1dd392cc6037dcd02a90d67c62b176b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #489 與 main 衝突（head 7543fc5ed69ad7df80be056c49ac6cc3dfef7a5e）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-20261952` 的 PR #489 與 main 衝突（head 7543fc5ed69ad7df80be056c49ac6cc3dfef7a5e），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #489 與 main 衝突（head f511807a4750f94ae8696222a4243f3e192718dc）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-20261952` 的 PR #489 與 main 衝突（head f511807a4750f94ae8696222a4243f3e192718dc），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #489 與 main 衝突（head 691ca7a937898e1152b8321a1e30f3e20263b7f8）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-20261952` 的 PR #489 與 main 衝突（head 691ca7a937898e1152b8321a1e30f3e20263b7f8），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #489 與 main 衝突（head 8573ed0929e3bf2c4dcff44b4fc88d714dc7ef0d）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-20261952` 的 PR #489 與 main 衝突（head 8573ed0929e3bf2c4dcff44b4fc88d714dc7ef0d），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #489 CI FAIL（run 50608631344）（head a7fcc48a28e018d3ff85a5e8f21f9ee6999a1d62）
**來源：** 任務分支 `SA-210-swe-20261952` 的 PR #489 CI FAIL（run 50608631344）（head a7fcc48a28e018d3ff85a5e8f21f9ee6999a1d62），PR https://github.com/wusung/oh-my-moda/pull/489
**失敗項目**：CI FAIL（run 50608631344）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50608631344 job=scripts-e2e

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**lead 處置（2026-12-20 19:10，工作歸屬稽核）：** 實測 `git merge-tree --write-tree main SA-210-swe-*`（分支 head 3cfef490f）衝突在 `oh-my-moda/crates/.../render.rs`，確為衝突退回；本檔已有衝突退回段，由推進器規則 10 以 swe-fix-start.sh 開 swe 在原 worktree `git merge main` 解衝突、task_pr.py 重推（lead 不代解）。目前 swe 4/4 已滿，等名額。另：PR #489 的 CI 失敗同屬 main 互鎖（#513／#514），由 /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-unblock-main-swe.md 解；swe 併 main 時請在 #514 合入之後併，可一次帶入修正。

## 重驗：PR #580 merge-guard FAIL（head d3e04db50fbc1fd14413486304b340fc067905cc）
**來源：** 任務分支 `SA-210-swe-20262152` 的 PR #580 merge-guard FAIL（head d3e04db50fbc1fd14413486304b340fc067905cc），PR https://github.com/wusung/oh-my-moda/pull/580
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #590 CI FAIL（run 50958740894）（head 541bb3e6c79afc7e3d17158804e0b0cbfbd6a34b）
**來源：** 任務分支 `SA-210-swe-20262165` 的 PR #590 CI FAIL（run 50958740894）（head 541bb3e6c79afc7e3d17158804e0b0cbfbd6a34b），PR https://github.com/wusung/oh-my-moda/pull/590
**失敗項目**：CI FAIL（run 50958740894）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50958740894 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #590 與 main 衝突（head 7e592d8a540785ecc695b6be11f96a15d61d54b6）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-20262165` 的 PR #590 與 main 衝突（head 7e592d8a540785ecc695b6be11f96a15d61d54b6），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #590 CI FAIL（run 50972621950）（head 67af953e289a648ed1989bbab34dc21d1407a55d）
**來源：** 任務分支 `SA-210-swe-20262165` 的 PR #590 CI FAIL（run 50972621950）（head 67af953e289a648ed1989bbab34dc21d1407a55d），PR https://github.com/wusung/oh-my-moda/pull/590
**失敗項目**：CI FAIL（run 50972621950）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 4 sa096_statusline::ac076_01_02_shows_output_and_passes_session_json,sa096_statusline::ac076_03_refresh_interval_runs_every_second,sa096_statusline::ac076_04_slow_script_is_killed_and_ui_stays_responsive,sa096_statusline::ac076_05_control_sequences_are_filtered run=50972621950 base=509688

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #590 review agent FAIL（head 9be65f2eb8b654388730eab50f1250712790ecba）
**來源：** 任務分支 `SA-210-swe-20262165` 的 PR #590 review agent FAIL（head 9be65f2eb8b654388730eab50f1250712790ecba），PR https://github.com/wusung/oh-my-moda/pull/590
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜實作缺陷｜PR 併入與任務無關的檔案 `handoff/D-102-swe-20262186.md`（D-102 分派單，assignee 為 `swe-20262186`，與 SA-210 statusline 修復無關），屬「與任務無關的改動／他人列混入本分支 commit」，須從分支移除後重推。
> SA-210｜需求待釐清｜REQ-207 對底部輸入列提示符自相矛盾:FR-207-03／AC-207-09 規定 `> `，而 FR-207-14／AC-207-14 與 2026-12-16 變更紀錄採 `❯ `；render.rs 硬編碼 `"> "`，SA-210.sh 與 session_name.rs 測試放寬為二者皆可，未釐清以哪者為準，且與 commit 訊息宣稱之「符合 2026-12-16 REQ-207 釐清」衝突，建議與 PM/lead 釐清後再合入（若以 `❯ ` 為準，render.rs 與兩處測試需改；若以 `> ` 為準，REQ-207 需修訂）。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-22 14:14:43 PM —— dev 要做：(1) 將 render.rs 與所有提示符欄位（FR-207-03／09、AC-207-03／09、AC-207-11、FR-207-14／AC-207-14）統一為「❯ 」，使 SA-210 實作符合 REQ-207 2026-12-22 修訂版；(2) 檢查 SA-210.sh 與 session_name.rs 測試，不得將提示符放寬為「> 」與「❯ 」二者皆可，須僅採「❯ 」。dev 不做：不將提示符改回「> 」；不改動與提示符無關的檔案；commit 中不得混入與 SA-210 無關的檔案（如 D-102 分派單）。REQ：docs/requirements/sa/REQ-207-interactive-layout.md（SA 已修訂，統一提示符為「❯ 」，commit 0511075d9）。

## 重驗：PR #590 CI FAIL（run 51003164059）（head 2818ccb6415b2b08f3a90e2eb4b26a5633f7f3db）
**來源：** 任務分支 `SA-210-swe-20262165` 的 PR #590 CI FAIL（run 51003164059）（head 2818ccb6415b2b08f3a90e2eb4b26a5633f7f3db），PR https://github.com/wusung/oh-my-moda/pull/590
**失敗項目**：CI FAIL（run 51003164059）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 12 d018_input_echo::d018_backspace_edits_line,d018_input_echo::d018_echo_restored_after_session_exit,d018_input_echo::d018_per_key_echo_visible_before_enter,d088_background_review::code_review_does_not_block_and_notifies_main_chat,d088_background_review::ultra_does_not_block_and_notifies_

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #590 review agent FAIL（head 2818ccb6415b2b08f3a90e2eb4b26a5633f7f3db）
**來源：** 任務分支 `SA-210-swe-20262165` 的 PR #590 review agent FAIL（head 2818ccb6415b2b08f3a90e2eb4b26a5633f7f3db），PR https://github.com/wusung/oh-my-moda/pull/590
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜實作缺陷｜併入與 SA-210 無關的 handoff/D-102-swe-20262186.md（D-102 外掛技能斜線命令分派單），違反 merge-platform 範圍「未混入與 SA-210 無關的檔案（如 D-102 分派單）」與驗收條件 #4「未混入 D-102 等無關檔」。
> SA-210｜實作缺陷｜PR 說明承諾將 FR-207-03／09、AC-207-03／09、AC-207-11、FR-207-14／AC-207-14 統一為 "❯ "，但 REQ-207-interactive-layout.md 只改了前四項，AC-207-11 仍保留「> 」，與 AC-207-09／FR-207-14／AC-207-14 的 ❯ 互相矛盾，需求文件自相衝突。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #598 review agent FAIL（head cf99b04e6152797e7a5e15f72f498b1c319d1498）
**來源：** 任務分支 `SA-210-swe-20262200` 的 PR #598 review agent FAIL（head cf99b04e6152797e7a5e15f72f498b1c319d1498），PR https://github.com/wusung/oh-my-moda/pull/598
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜實作缺陷｜在 y/n 權限提示按 Ctrl+C（或被 `ommd stop`、逾時中斷）後，底部區在後續 turn 停止更新，違反 FR-207-11／FR-207-14。路徑:`agent/src/loop_/prompt_answer.rs:139` 與 `classifier.rs:456` 以 `spawn_blocking` 讀答案；中斷只丟棄 turn future，讀取執行緒仍持有 `PromptGuard`。`Turn::drop` 先把 `BUSY` 設為 false，沒有清 `Bar.paused`；之後讀取執行緒讀完一行，`on_prompt(false)` 因 `!BUSY` 提早返回，`paused` 一直是 true，收起的 `draft` 也沒放回。`begin_turn` 同樣不重設 `paused`，所以下一個 turn 的 `tick()` 每次都提早返回:進度列不出現、不處理縮放，且 ECHO 已關閉，鍵入的字看不到；`set_status()` 也不重繪。要等到下一次 turn 內的提示正常結束才恢復。修正方向:`Turn::dro
> SA-210｜實作缺陷｜turn 期間終端縮到放不下底部區（小於 20x10）時，該 turn 剩餘時間 ECHO 維持關閉。`tick()`→`paint()` 把 `ACTIVE` 設為 false，但 `begin_turn` 關閉的 ECHO 要到 `Turn::drop` 才恢復，鍵入的字看不到。此時若出現 y/n 提示，`on_prompt(true)` 因 `!active()` 提早返回，不開 ECHO、也不收起打到一半的字；`stdin_echo_suspended()` 又因 hook 已登記而固定回傳 false，結果答案不顯示，且先前打的字會併入答案。修正方向:退回逐行輸出時立即恢復 ECHO，提示端的草稿收起與 ECHO 處理不可依賴 `active()`；補 turn 中縮小的測試（現有 `tiny_terminal_falls_back` 只測閒置）。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #598 與 main 衝突（head 11cddfc64b4dee7f9023b2cc5f138821651dd393）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-20262200` 的 PR #598 與 main 衝突（head 11cddfc64b4dee7f9023b2cc5f138821651dd393），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262200 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262200 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262200 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

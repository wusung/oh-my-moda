**Task ID:** SA-095
**來源：** 任務分支 `SA-095-swe-20261602` 的 PR #273 review agent FAIL（head c5d5a6fc02decc4dfbcfc05a81ba92c9ac9611dd），PR https://github.com/wusung/oh-my-moda/pull/273
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-095｜實作缺陷｜OutputStyleSet::selected() 對 settings 選用名稱使用不分大小寫比對（find），outputStyle: "explanatory" 會解析為 Explanatory 而非退回 Default，違反 AC-075-02 與 REQ-075 §5（設定值大小寫敏感、拼錯退回 Default）。
> SA-095｜實作缺陷｜Agent::new 建立 OutputStyleSet 時 selected 為 None，未從 settings.output_style 種子，已寫入 .claude/settings.local.json 的 outputStyle 在新會話不生效（需先執行一次 /output-style），違反 FR-075-05 與 AC-075-02 設定檔路徑。
> SA-095｜需求待釐清｜keep-coding-instructions 已從 frontmatter 解析並儲存，但 system_prompt_parts / output_style_system_part 未依此旗標移除或保留內建 SWE 指令，AC-075-06 的 true/false 行為差異不存在；REQ-075 自身亦將 full prompt 開關列為開放問題，請先釐清機制後再實作。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-095` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-17 18:22:38 PM —— dev 要做：(1) 修正 OutputStyleSet::selected() 對 settings 選用名稱使用不分大小寫比對，改為大小寫敏感，拼錯退回 Default（AC-075-02 / REQ-075 §5）；(2) 修正 Agent::new 建立 OutputStyleSet 時 selected 從 settings.output_style 種子，讓 .claude/settings.local.json 的 outputStyle 在新會話生效（FR-075-05 / AC-075-02）；(3) 依 REQ-075（已修訂 commit f4459ac0）實作 keep-coding-instructions：false（預設）時 system_prompt_parts / output_style_system_part 移除內建 SWE 指令，true 時保留（AC-075-06）。dev 不做：無。REQ：oh-my-moda/docs/requirements/sa/REQ-075-output-style.md（已修訂 commit f4459ac0；full prompt 開關 CLAUDE_CODE_SIMPLE_SYSTEM_PROMPT 已確定行動，ommd 支援該環境變數）。

## 重驗：PR #273 CI FAIL（run 50033797100）（head 175f4a8d384d77243466064e41e1399053521074）
**來源：** 任務分支 `SA-095-swe-20261602` 的 PR #273 CI FAIL（run 50033797100）（head 175f4a8d384d77243466064e41e1399053521074），PR https://github.com/wusung/oh-my-moda/pull/273
**失敗項目**：CI FAIL（run 50033797100）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50033797100 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-095` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #273 與 main 衝突（head ed484243223ba4a1d2d7e31c738edd2f317cf065）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-095-swe-20261602` 的 PR #273 與 main 衝突（head ed484243223ba4a1d2d7e31c738edd2f317cf065），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261602 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261602 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261602 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-095` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #345 merge-guard FAIL（head e5952225c770a6e72dcdcb535dd9c8ff04b7c55b）
**來源：** 任務分支 `SA-095-swe-20261754` 的 PR #345 merge-guard FAIL（head e5952225c770a6e72dcdcb535dd9c8ff04b7c55b），PR https://github.com/wusung/oh-my-moda/pull/345
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-095` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #345 merge-guard FAIL（head f661fbf4e0a9aa72953397519fb83d2dcadd78e0）
**來源：** 任務分支 `SA-095-swe-20261754` 的 PR #345 merge-guard FAIL（head f661fbf4e0a9aa72953397519fb83d2dcadd78e0），PR https://github.com/wusung/oh-my-moda/pull/345
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-095` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

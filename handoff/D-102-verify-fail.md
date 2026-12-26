**Task ID:** D-102
**來源：** 任務分支 `D-102-swe-20262433` 的 PR #816 review agent FAIL（head fc6f61aa0ab9cab695af26ea1062cb436909a4a0），PR https://github.com/wusung/oh-my-moda/pull/816
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-102｜實作缺陷｜驗收條件未達成:`D-102-redo-lead.md`「測試」要求「頂層 `/<名稱>` 對三種來源皆觸發技能內文（stub 收到技能內文）」並由 qa 重跑 #1～#3。重現:互動模式 `ommd --plugin-dir <qadir>` 送 `/qadir` → `interactive.rs:386-391` 只 `println!` handler 回傳字串後 `return`，不呼叫模型；回傳值是 `skills.rs:270-276` 的技能內文（經 `slash_commands.rs:214-221`）→ 畫面印出內文，模型請求 0 次，`tests/acceptance/D-102.sh` 的 `hit=False`，#1～#3 仍 FAIL（`--plugin-url`、registry 同路徑）。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #816 review agent FAIL（head acbef5fd18f3072b31a2be270b7ecb5931bfc32c）
**來源：** 任務分支 `D-102-swe-20262433` 的 PR #816 review agent FAIL（head acbef5fd18f3072b31a2be270b7ecb5931bfc32c），PR https://github.com/wusung/oh-my-moda/pull/816
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-102｜實作缺陷｜安全問題:遠端控制可繞過限制執行本機技能腳本。狀態:`skills.paths` 內有腳本型技能 `deploy`，已通過認證的遠端用戶端送 `/deploy x`。結果:腳本在本機以參數 `x` 執行、輸出回傳遠端（main 上回 `Unknown command: /deploy`）。路徑:`oh-my-moda/crates/oh-my-moda-cli/src/remote_control/slash.rs:14-18` 對判定表外名稱不拒絕 → `remote_control.rs:188-193` 呼叫 `handle_command` → `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs:213,219-224` 新增的 `_ =>` 分支執行技能。違反同檔 `slash.rs:3-5` 明定的限制（`/run`、`/skill` 會在本機執行程式故不放行、新增指令預設不放行）與 REQ-047 FR-047-05（遠端會話無工具）。修正方向:遠端路徑一律不得解析頂層技能（例:`ref

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #861 merge-guard FAIL（head da5e5d567ee3de60eba201e40537813b3d7ada07）
**來源：** 任務分支 `D-102-swe-20262489` 的 PR #861 merge-guard FAIL（head da5e5d567ee3de60eba201e40537813b3d7ada07），PR https://github.com/wusung/oh-my-moda/pull/861
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-102` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

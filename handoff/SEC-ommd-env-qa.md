**Task ID:** SEC-ommd-env
**From:** lead（wD:pT）
**To:** qa（臨時 tab qa，單一；cwd /home/ubuntu/Workspace/ommd-sandbox）
**Background:** 用戶回報：驗收 SEC-ommd-env 證據不足，缺 qa 驗收腳本 oh-my-moda/tests/acceptance/SEC-ommd-env.sh（不存在於 main，cat-file 退出碼 128）。oh-my-moda/docs/acceptance/SEC-ommd-env.md 已存在（4 條 AC，均為 ⏭，未填實測結果）。部署 ommd @ deployed.json hash 78bf1e5c（0.6.0-rc.3，ci-run-49513212532）。PM 不判定，本輪結束。
**Assignee:** qa
**Scope:** 依 ACCEPT-procedure-qa.md，用已部署 ommd（~/.cargo/bin/ommd @ 78bf1e5c）在 boot-sandbox.sh 沙盒逐條實測 SEC-ommd-env 的 4 條驗收條件；寫 oh-my-moda/tests/acceptance/SEC-ommd-env.sh（可重跑驗收腳本）；填入 oh-my-moda/docs/acceptance/SEC-ommd-env.md 的 4 條實測結果，最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`。不判定、不改 backlog。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
**Acceptance Criteria:**
- oh-my-moda/tests/acceptance/SEC-ommd-env.sh 存在且可重跑（對應 docs/acceptance/SEC-ommd-env.md 的 4 條 AC）。
- docs/acceptance/SEC-ommd-env.md 4 條 AC 實測結果皆從 ⏭ 改為 PASS/FAIL（附真實輸出摘要）；最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SEC-ommd-env.md（現有 4 條 AC 與不符合／疑點說明）。
2. Write /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SEC-ommd-env.sh（可重跑驗收腳本，對應 4 條 AC：bash 工具敏感變數移除、hook 子行程敏感變數移除、session 目錄權限 700、cargo test --workspace 通過）。
3. 用已部署 ommd @ 78bf1e5c 在 boot-sandbox.sh 沙盒逐條實測，填入每條 AC 的真實輸出摘要與實測結果（PASS/FAIL）。
4. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SEC-ommd-env.md：各條實測結果從 ⏭ 改為 PASS/FAIL；最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`。
5. git -C /home/ubuntu/Workspace/oh-my-moda add tests/acceptance/SEC-ommd-env.sh docs/acceptance/SEC-ommd-env.md；git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SEC-ommd-env: qa 驗收腳本與實測報告"（訊息含 Task ID；只提交自己改的檔案）。

**Notes:** 不要載入任何技能（例外：專案 skill oh-my-moda-workflow）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；改 repo 內任何檔案用 Claude Code 的 Edit／Write 工具（新檔 Write、改既有檔先 Read 再 Edit，old_string 從 Read 輸出逐字複製；交接單在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/，程式碼一律用自己 worktree 的絕對路徑）；只改本任務檔案，不碰其他 Task ID。

## Reply
**Done：** coordinator 代結案（2026-12-16，qa tab 已關）。交付物已在 main：oh-my-moda/tests/acceptance/SEC-ommd-env.sh、docs/acceptance/SEC-ommd-env.md（fe527817，QA 實測 FAIL：AC-4 本機 cargo test 被 cargo-gate 擋）；PM 判定 ACCEPTANCE PASS（ef59c579，AC-4 以 CI PR #101 Test PASS 為準），backlog SEC-ommd-env＝Done。

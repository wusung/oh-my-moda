**Task ID:** D-200
**來源：** 推進器（pr_pump.py scan）：分支 `D-200-swe-20262347` 的 PR #737 與 main 衝突（head ce5e3fdc8eae9d78346df2ccf4cff89c69df6380），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-200-swe-20262347 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-200-swe-20262347 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-200-swe-20262347 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-200` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

## 重驗：驗收實測 AC-315-01 #01b、#01c FAIL（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-200.md`，部署 ommd @ a72de298b）
**來源：** qa 實測；判定與根因見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-200-bg-triage.md`
**失敗項目：** 多行與折行使用者訊息的後續列沒有底色 `48;2;50;50;50`，未填滿終端寬度（100 欄）。首列正常。

**修正要求：**
1. 重現（多行 bracketed paste、200 個中文字），擷取送出後畫面，確認哪一路徑印出後續列（`crates/oh-my-moda-cli/src/dialogue.rs` `user_row` 的輸出不符 QA 擷取，疑為 TTY 回顯列未被重繪，`interactive.rs:206` 附近）。
2. 修正使所有列經 `user_row` 或等效的上色重繪，底色 50,50,50、填滿終端寬度、後續列縮排兩格。
3. 不退步：單行、60 欄、工作中、閒置、草稿、五種模式、256 色、NO_COLOR。

**驗證（必做，貼實跑輸出）：**
1. 測試：多行與 200 中文字送出後，畫面每列底色與寬度正確（SGR 狀態機）。
2. 既有 `dialogue` 與 `d200_dialogue_style` 測試通過。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 D-200 #01b、#01c。

**分類：** 實作缺陷

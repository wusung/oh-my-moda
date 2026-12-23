**Task ID:** D-193
**來源：** 任務分支 `D-193-swe-20262322` 的 PR #710 review agent FAIL（head 5f56fbf63d0a0ac90f38c6d4f7c84c7d752fb510），PR https://github.com/wusung/oh-my-moda/pull/710
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-193｜實作缺陷｜大括號群組內「不一定執行」的設定被當成確定的固定文字，使原本的關鍵路徑變成可由 allow 規則放行（本 PR 造成的退步）。例:`a && { b; D=sub; }; rm -rf "$D"/*`。`bash_script.rs:270` 的 `finish()` 直接丟掉 `{`、`}`，不產生任何 Item；`b` 後面的 `;` 又把 `before` 設為 `Seq`，所以 `command.rs:178` 對 `D=sub` 算出 `certain = true`，`vars.rs:74-75` 記入 `known`，目標代入成 `sub/*`，結果是 `UnknownRemoval`。實際執行時若 `a` 失敗，`D` 未設定，命令等於 `rm -rf /*`。main 沒有 `known`，同一命令依 f-1 第一列判為關鍵路徑；現有測試 `a && D=sub; rm -rf $D/*` 也要求這種情況為關鍵路徑，只是沒測大括號。同一原因的寫法:`a || { b; D=sub; }; rm -rf "$D"/*`、`{ D=sub; } | 

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-193` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

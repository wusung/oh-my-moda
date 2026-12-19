**Task ID:** PARITY-swe
**來源：** 任務分支 `PARITY-swe-20261809` 的 PR #376 review agent FAIL（head 672d0e5647ef4e5cdd635508214f1d931712b34f），PR https://github.com/wusung/oh-my-moda/pull/376
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> PARITY-swe｜實作缺陷｜狀態欄從 ❌/🟡/⚠️ 批次改為 ✅/🟡，卻未附任何新部署執行檔實測紀錄（無日期、無 deployed hash、無指令與輸出），違反 PARITY-claude-code.md「以已部署執行檔實測為準，不以 backlog／部署報告為準」原則；且與既有 REQ 驗收測試紀錄直接矛盾:(1) REQ-010-session-resume.md 2026-12-07 實測（deployed 3c27af4）:`--continue`、`--resume` 不存在（`unexpected argument`，exit 2），同一 `--session-id` 二度呼叫模型回答「沒有」，歷史未注入；單中卻將 `-c/--continue`、`-r/--resume` 列 ✅、將 session 歷史回放列 🟡（宣稱 attach_history 已把 persisted history 註入模型上下文）。(2) REQ-012-non-interactive.md 2026-12-05 實測（deployed 3c27af4）:`--print` 為必帶值旗標

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open PARITY-swe` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

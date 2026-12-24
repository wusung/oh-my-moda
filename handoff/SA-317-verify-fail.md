**Task ID:** SA-317
**來源：** 任務分支 `SA-317-swe-20262362` 的 PR #798 review agent FAIL（head ca1382178398a8fbb5bdf1870eca408ea59e1246），PR https://github.com/wusung/oh-my-moda/pull/798
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-317｜實作缺陷｜驗收條件未達:AC-073-48 的 managed 端到端只有 enabled: true、allowUnsandboxedCommands: false、denyRead: [] 三情境，缺 managed denyWrite（含寫入驗證）、managed denyRead 雙檔（A、B）、managed allowWrite；AC-073-09 的專案放寬端到端（touch 放寬、未鎖定對照、鎖定後 touch 失敗、專案 denyRead 仍生效、使用者單獨 false 不鎖定）完全無測試，PR 自承未完成。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-317` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

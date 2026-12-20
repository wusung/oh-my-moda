**Task ID:** D-071
**來源：** 任務分支 `D-071-swe-20262002` 的 PR #512 review agent FAIL（head 47cb18c7749ad585635b320099e684d61be82e80），PR https://github.com/wusung/oh-my-moda/pull/512
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-071｜實作缺陷｜process.rs:43 `record.pgid.filter(|g| *g == pid && ...)` 的前提「supervisor 為群組 leader」不成立:Cargo.lock 鎖定 daemonize 0.5.0，其 execute_child（~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/daemonize-0.5.0/src/lib.rs:374-379）先 setsid 再 fork 一次、由孫程序繼續執行，所以 supervise() 所在程序的 pgid＝已結束的中間程序 pid，不等於 supervisor pid。結果正式環境每筆紀錄都不會走 killpg，只會 kill(supervisor pid)；supervise() 沒有處理訊號、也不會轉送給子程序，用 Command 啟動的 worker ommd 因此存活成孤兒。stop／kill／respawn 原本會停掉整個群組（supervisor＋worker），改動後退化，不再停 worker（respawn

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-071` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

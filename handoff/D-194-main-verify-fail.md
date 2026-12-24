**Task ID:** D-194-main
**來源：** 任務分支 `D-194-main-swe-20262332` 的 PR #759 review agent FAIL（head 734a49265654eb0e44efeabd32b4b683d41e7cbe），PR https://github.com/wusung/oh-my-moda/pull/759
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-194-main｜實作缺陷｜`-c` 腳本後面的引數沒有計入總量上限，約 100 字元的命令就會讓權限判定的記憶體用量逐層加倍，最多 40 層，`ommd` 會因記憶體不足而中止。`protected/inline.rs:112-117` 先以 `outer.vars.replace` 展開腳本與全部引數，之後的 `state.spend(text.text.len())` 只計腳本長度；`vars/replace.rs:62-66` 也沒有長度上限。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-194-main` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

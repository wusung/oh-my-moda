**Task ID:** D-225
**來源：** 任務分支 `D-225-swe-20262343` 的 PR #736 review agent FAIL（head 39c3f0472ec912ed8ef73c7bbc990e11ac2226f4），PR https://github.com/wusung/oh-my-moda/pull/736
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-225｜實作缺陷｜陣列元素指定的索引在單引號內含 `$(…)` 時，deny、ask 會漏擋，例如 deny `Bash(touch *)`、bypassPermissions 下的 `a['b[$(touch PWN)]']=1` 與 `a['$(touch PWN)']=1`。bash 會計算索引並執行其中的命令（與本 PR 已擋的 `${a['$(touch PWN)']}`、`declare 'a[$(touch PWN)]=1'` 同一機制）；改用 bash 前 dash 只把它當成找不到的命令，所以這是本 PR 在 dash 系統上新出現的繞過，不符 FR-320-08（判定須與實際執行的 shell 相同）與 FR-153-29。原因:`bash_script/word.rs` 的 `word_parts` 把單引號內容當成純文字，不產生 `subs`；`permission_rules/bash/restrict.rs` 的 `Texts::words` 只對 `evaluated::operands` 的結果再解析，而 `operands` 只列測試式與 `let

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-225` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

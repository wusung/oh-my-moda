**Task ID:** SA-117
**來源：** 任務分支 `SA-117-swe-20261786` 的 PR #362 merge-guard FAIL（head 9e109f38101094dcfd9cff032dc620201d710d48），PR https://github.com/wusung/oh-my-moda/pull/362
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-117` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #475 review agent FAIL（head 85d2bc3daeb6600d54b9da42d4aab41626a8bdbf）
**來源：** 任務分支 `SA-117-swe-20261935` 的 PR #475 review agent FAIL（head 85d2bc3daeb6600d54b9da42d4aab41626a8bdbf），PR https://github.com/wusung/oh-my-moda/pull/475
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-117｜實作缺陷｜`accepted_programs::command_programs` 會略過開頭的 `VAR=value` 才取程式名稱，`resolve_program` 用的是 ommd 行程自己的 PATH；但 Bash 工具（tool/bash.rs:86 `sh -c`）實際執行時會套用命令內的環境變數設定。所以 `PATH=./evil git status` 會被判定成已受理的 /usr/bin/git（大小與 SHA-256 相符）而回 Allow，實際卻執行 ./evil/git。`LD_PRELOAD=./x.so git …` 同理，可以注入任意程式碼。例如在 acceptEdits 模式下，模型先在 cwd 寫入 evil/git，再用這種前綴呼叫，就能免詢問執行任意程式。這等於繞過 Redo 範圍要求的「核對 SHA-256／大小，符合時才放行」，也和 PR 說明的「保守設計」相反。修正方向:任一段帶環境變數設定前綴時回 NotAccepted（至少要涵蓋 PATH、LD_*、DYLD_*），並補測試證明 `PATH=<dir> mytool` 

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-117` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

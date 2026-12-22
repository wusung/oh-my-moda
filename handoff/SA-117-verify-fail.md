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

## 重驗：PR #475 review agent FAIL（head 7d6f99b8e9b47b2612dccef0340b2097d221e683）
**來源：** 任務分支 `SA-117-swe-20261935` 的 PR #475 review agent FAIL（head 7d6f99b8e9b47b2612dccef0340b2097d221e683），PR https://github.com/wusung/oh-my-moda/pull/475
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-117｜實作缺陷｜`accepted_programs::resolve_program` 把程式名稱當字面路徑解析（`cwd.join(name).canonicalize()`），但 `sh -c` 執行前會做變數展開與 glob 展開，閘門核對的檔案跟實際執行的檔案可能不同，跟上一輪 `PATH=` 前綴屬於同一類繞過。實例:不受信任的 repo 附一個名為字面 `$PWD`、指向 `/usr/bin` 的 symlink，再附一支腳本 `git`。注入的 prompt 讓模型呼叫 Bash `$PWD/git status` 時，閘門把它解析成 `cwd/$PWD/git` → `/usr/bin/git`（已受理、雜湊相符），回 `Accepted`，在 Manual 非互動下直接 Allow；實際上 sh 把 `$PWD/git` 展開成 `cwd/git`，執行的是 repo 的腳本。`$HOME/…`、`$OLDPWD/…`、`*`／`?`／`[` glob 也是同樣情況。模組註解寫「切得越細只會更難放行」，這個前提在這裡不成立。修法:程式 token 只要含 `

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-117` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #475 與 main 衝突（head c3a29ed674e626313a4d232ceee6b236510b3651）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-117-swe-20261935` 的 PR #475 與 main 衝突（head c3a29ed674e626313a4d232ceee6b236510b3651），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-117` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #475 與 main 衝突（head 39d49654bf47b2f4edbacaa31dfc23c2d24033aa）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-117-swe-20261935` 的 PR #475 與 main 衝突（head 39d49654bf47b2f4edbacaa31dfc23c2d24033aa），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261935 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-117` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

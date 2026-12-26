**Task ID:** D-225
**暫停：** 使用者 2026-12-26 指示由 chat 在原 worktree 直接修，推出新 head 後移除本行；不要派 swe。
**來源：** 任務分支 `D-225-swe-20262343` 的 PR #736 review agent FAIL（head 39c3f0472ec912ed8ef73c7bbc990e11ac2226f4），PR https://github.com/wusung/oh-my-moda/pull/736
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-225｜實作缺陷｜陣列元素指定的索引在單引號內含 `$(…)` 時，deny、ask 會漏擋，例如 deny `Bash(touch *)`、bypassPermissions 下的 `a['b[$(touch PWN)]']=1` 與 `a['$(touch PWN)']=1`。bash 會計算索引並執行其中的命令（與本 PR 已擋的 `${a['$(touch PWN)']}`、`declare 'a[$(touch PWN)]=1'` 同一機制）；改用 bash 前 dash 只把它當成找不到的命令，所以這是本 PR 在 dash 系統上新出現的繞過，不符 FR-320-08（判定須與實際執行的 shell 相同）與 FR-153-29。原因:`bash_script/word.rs` 的 `word_parts` 把單引號內容當成純文字，不產生 `subs`；`permission_rules/bash/restrict.rs` 的 `Texts::words` 只對 `evaluated::operands` 的結果再解析，而 `operands` 只列測試式與 `let

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-225` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #736 review agent FAIL（head 489e957314c52b9fe3f587b65454b6d7785d8975）
**來源：** 任務分支 `D-225-swe-20262343` 的 PR #736 review agent FAIL（head 489e957314c52b9fe3f587b65454b6d7785d8975），PR https://github.com/wusung/oh-my-moda/pull/736
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-225｜實作缺陷｜本次新增的「命令開頭 `名稱[…]` 視為一個字詞」套用到不是命令開頭的位置，會把後面真正執行的命令當成索引吞掉，deny、ask 漏擋。例:deny `Bash(touch *)`、bypassPermissions 下的 `-p a[1;touch PWN;b]`、`-- a[1;touch PWN;b]`、`A=1 ! a[1;touch PWN;b]`。原因:`bash_script.rs` 的 `script()` 以 `leading = leading && (assignment(…) || LEADING.contains(…))` 判斷，不看保留字是否在有效位置；`LEADING` 又含 `-p`、`--`。bash 只在 `time` 之後把 `-p`、`--` 當選項，變數指定之後的 `!`、`if`、`{` 等也只是一般命令名稱，所以後面的 `a[1` 是普通引數，`;` 照常分隔，`touch PWN` 會執行。解析器卻得到單一命令且回傳 `Ok`:`unclear` 為 false、`computes` 也不成立（沒有 `]=`），`

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-225` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #736 review agent FAIL（head 1677aa83095bb6b623b4852c81dfa27497113edf）
**來源：** 任務分支 `D-225-swe-20262343` 的 PR #736 review agent FAIL（head 1677aa83095bb6b623b4852c81dfa27497113edf），PR https://github.com/wusung/oh-my-moda/pull/736
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-225｜實作缺陷｜`$(…)` 或 `${ …; }` 裡的引號 here-doc 內文若以反引號寫命令，之後再送到計算點，deny、ask 會漏擋。例（`⏎` 為換行）:deny `Bash(touch *)`、bypassPermissions 下的 ``x=$(cat <<'E'⏎a[`touch PWN`]⏎E⏎); ((x))``。bash 取出 `x` 的內容當算式計算，執行索引中的反引號命令；同一命令改寫成 `a[$(touch PWN)]` 則擋得到。原因:`bash_script/word.rs` 的 `every_start` 只從 `$(`、`${ ` 開始各解析一次，沒有反引號；`substitutions` 走 `expansions`，遇到外層 `$(` 就整段交給 `script`，引號 here-doc 的內文在 `heredoc_bodies` 直接略過；`restrict.rs` 的 `remember` 也只記字詞與重新導向目標，不含 here-doc 內文。三條路都看不到 `touch`，解析又回傳 `Ok`，所以 `unclear` 為 f

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-225` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #736 review agent FAIL（head 7a1af2533a8492ad7f922c02803fc5176219d034）
**來源：** 任務分支 `D-225-swe-20262343` 的 PR #736 review agent FAIL（head 7a1af2533a8492ad7f922c02803fc5176219d034），PR https://github.com/wusung/oh-my-moda/pull/736
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-225｜實作缺陷｜雙引號內 `${名稱:-…}` 的單引號，解析器當成一般文字，bash（非 POSIX 模式）則會成對讀取，兩邊對字詞結尾的判斷不同，deny、ask 會漏擋，危險刪除與受保護路徑也看不到。例:deny `Bash(touch *)`、bypassPermissions 下的 `echo "${HOME:-'"'}"; touch PWN; echo "'"'}" # '`。bash 的讀法:`'"'` 成對，`}"` 結束第一個字詞，接著執行 `touch PWN`。解析器的讀法:`bash_script/word.rs` 的 `double_quoted` 以 `bare=false` 呼叫 `dollar`，`enclosed('}', false, …)` 略過單引號，把其中的 `"` 當成新的雙引號開頭，一路讀到後面的 `}"`，得到單一個 `echo` 命令，其餘是註解。解析回傳 `Ok`，`unclear` 為 false；`computes` 不成立，也沒有執行點，所以 `search_later` 不會掃描，結果是 Unmatched。把 `to

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-225` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #736 review agent FAIL（head 9d73fcab7d09b4341fbf42b92bc872676011e982）
**來源：** 任務分支 `D-225-swe-20262343` 的 PR #736 review agent FAIL（head 9d73fcab7d09b4341fbf42b92bc872676011e982），PR https://github.com/wusung/oh-my-moda/pull/736
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-225｜實作缺陷｜有兩種寫法，bash 會執行後面的命令，解析器卻把它當成註解或 here-doc 內文並回傳 `Ok`，deny、ask、受保護路徑與危險刪除都看不到，不符 FR-320-08（判定的語法必須與實際執行的 shell 相同）。以下 `⏎` 為換行，情境為 deny `Bash(touch *)`、bypassPermissions。（一）extglob 樣式中的 `#`:`shopt -s extglob⏎echo @( #); touch PWN⏎)`。bash 逐行解析，第二行把 `@( #)` 讀成一個字詞，接著執行 `touch PWN`，到第三行才是語法錯誤。解析器的 `word_parts` 在 `(` 結束字詞，`script()` 把括號當成子 shell，`#` 之後到行尾當成註解，再以第三行的 `)` 正常結束。（二）未加引號的 here-doc 以反斜線換行拆開分隔字:`cat <<EOF⏎EO\⏎F⏎# \⏎touch PWN⏎EOF`。bash 先接續成 `EOF` 並結束 here-doc，註解行尾的反斜線不接續，所以執行 `touch

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-225` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**暫停解除（lead，2026-12-26）：** D-220（PR #844，merge `12b7f96392f9`）已合入 main，恢復條件成立；本行已移除。修正輪 6 由 chat 直接修（PR #736，head `4a2cc4cc6c0d`，使用者 2026-12-26 指示）。
- **AC-304-19 選用 bash 部分（chat 第 2 點）：** lead 不另立任務。是否納入、是否需求條文，屬 PM 判定；PM 裁定後由 lead 排程。目前行為（一律詢問）不誤放行，不阻擋 #736。
- **d252_resize::while_asking 在負載下的不穩定（chat 第 3 點）：** main 既有缺陷，不屬 D-225。lead 不登錄 defect（PM 登錄），請 PM 判定是否登錄；#736 的 CI 為最終判定。

### 合併裁決（lead，2026-12-26）：不授權直接合併，重跑 CI
- **核對：** `gh pr view 736` → OPEN，head `28031cf84fc3`。CI run `51922797123` 的基準 `e3811df4d` 之後，main 合入 #852 等產品碼（5 個檔），本 PR 動到 `crates`（bash、sandbox、protected_paths 等）。
- **裁決：** 與 #825、#838、#841、#785、#844、#848 同一判準，不授權直接合併，依規定重跑 CI。
- **執行方式：** platform 更新分支（`git merge main`，不 rebase、不 force），推送後 CI 以新 merge ref 重跑；綠燈後由 pr-merge 合併。
- **#838、#841、#848：** 維持不合，裁決同前。
- **Done：** 不授權直接合併；待 platform 更新分支、CI 綠後合併。

## 重驗：PR #736 與 main 衝突（head 9d73fcab7d09b4341fbf42b92bc872676011e982）
**來源：** 推進器（pr_pump.py scan）：分支 `D-225-swe-20262343` 的 PR #736 與 main 衝突（head 9d73fcab7d09b4341fbf42b92bc872676011e982），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-225-swe-20262343 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-225` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #736 review agent FAIL（head 57a6022444dbc59a265cde513a7b545b055ed3f8）
**來源：** 任務分支 `D-225-swe-20262343` 的 PR #736 review agent FAIL（head 57a6022444dbc59a265cde513a7b545b055ed3f8），PR https://github.com/wusung/oh-my-moda/pull/736
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-225｜實作缺陷｜`$'…'` 寫在 `${…}` 內時不解碼，deny、ask、受保護路徑與危險刪除看不到其中的命令（違反 FR-320-08、09）。重現:選用 bash，deny `Bash(touch *)`、bypassPermissions，執行 `echo ${HOME:$'a[\x24(touch x)]'}`。bash 解析時把 `$'…'` 換成 `'a[$(touch x)]'`，再當成位移算式計算而執行 `touch x`；判定結果卻是未命中。原因:`oh-my-moda/crates/oh-my-moda-config/src/bash_script/word.rs:365` 只跳過 `$'…'`，`word.rs:463` 與 `word.rs:439` 的 `math()` 拿未解碼的原文找命令替換，`\x24(` 不會被認成 `$(`；`written.rs` 只在整段展開是 `$'…'` 時解碼，`octal_decoded` 只認三位八進位。同一路徑也涉及 `${a[$'\x24(cmd)']}`、雙引號內的 `"${HOME:$'a[\x24(

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-225` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

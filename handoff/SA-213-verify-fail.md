**Task ID:** SA-213
**來源：** 任務分支 `SA-213-swe-20261307` 的 PR #113 review agent FAIL（head dcd7011ae7116558749f212b15180d372f12b0d3），PR https://github.com/wusung/oh-my-moda/pull/113
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-213｜實作缺陷｜ExitWorktreeTool 移除 worktree 前未檢查未提交的變更，也未詢問使用者是否繼續，直接執行 `git worktree remove`（髒樹會失敗、無確認提示）；違反 FR-189-05 與 AC-189-05（應先提示「工作樹內有未提交變更，是否仍要移除？[y/N]」，使用者輸入 y 才移除，n 則保持不變）。
> SA-213｜實作缺陷｜`worktree.baseRef` 設定未讀取:`resolve_base_ref()` 永遠使用 `git branch --show-current`（失敗則退回 main），未從設定讀取 fresh/head；違反 FR-189-07 與 AC-189-06。
> SA-213｜實作缺陷｜`EnterWorktreeTool` 的 `path` 指向 `.claude/worktrees/` 外部時，未實作額外權限批准機制，僅驗證是否為有效 worktree；違反 FR-189-03 與 AC-189-04（外部有效 worktree 應被擋下，除非顯式允許）。
> SA-213｜實作缺陷｜TUI 呈現（● EnterWorktreeTool(<name|path>) / ● ExitWorktreeTool，⎿ 縮排結果＋… +N lines）未實作，diff 未觸及 TUI；違反 FR-189-11 與 AC-189-01／AC-189-02。
> SA-213｜實作缺陷｜worktree 內部存取隔離、`.worktreeinclude` 安全名單、`permissions.blockWritesOutsideWorkingDirectories`、風險 worktree 移除額外權限均未實作（僅將 enterworktree/exitreeworktree 加入 KNOWN_TOOLS）；違反 FR-189-04/06/08/09/10 與 AC-189-03/07/08。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #113 review agent FAIL（head 6ab5ab58140e81724bb5cf0fea57904b131c547f）
**來源：** 任務分支 `SA-213-swe-20261307` 的 PR #113 review agent FAIL（head 6ab5ab58140e81724bb5cf0fea57904b131c547f），PR https://github.com/wusung/oh-my-moda/pull/113
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-213｜實作缺陷｜`resolve_base_ref()` 將 `worktree.baseRef`（"fresh"/"head"）原樣當作 `git worktree add -b <branch> <path> <base>` 的修訂本引數，未解析為主分支最新提交或目前 HEAD；預設值即為 "fresh"，`git` 會將其視為無效修訂本而失敗，EnterWorktreeTool({name}) 在預設設定下無法建立 worktree，AC-189-06 與 FR-189-02 無法滿足。
> SA-213｜實作缺陷｜`EnterWorktreeTool` 從不將處理序工作目錄切換至目標工作樹，`ExitWorktreeTool` 亦不還原原始目錄（兩者皆無 `set_current_dir`）；進入/退出後後續 Read/Write/Edit/Bash 仍在原目錄執行，違反 FR-189-03 與 AC-189-02，且 loop_.rs 隔離檢查以 state 內的 worktree 根為唯一允許根，導致進入工作樹後反而無法存取原目錄檔案。
> SA-213｜實作缺陷｜`worktree_access::tool_main_path` 不包含 "bash"，`is_write_tool` 不將 bash 列為寫入操作；FR-189-04/09 明確將 Bash 列入 worktree 隔離對象，且 `blockWritesOutsideWorkingDirectories=true` 對 bash 寫入不生效，與規格不符。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #113 review agent FAIL（head 36ca7249f2fffcba2f4e8be94d69cd3ce218623a）
**來源：** 任務分支 `SA-213-swe-20261307` 的 PR #113 review agent FAIL（head 36ca7249f2fffcba2f4e8be94d69cd3ce218623a），PR https://github.com/wusung/oh-my-moda/pull/113
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-213｜實作缺陷｜狀態檔定位以處理序 cwd 為基準:EnterWorktreeTool 在 `set_current_dir` 切換至 worktree 前，把 `.enter_worktree_state.json` 寫入原目錄的 `.claude/worktrees/`；進入 worktree 後，`ExitWorktreeTool::load_state()` 與 `worktree_access::current_worktree_root()` 均以新 cwd（即 worktree 本身）尋找同一檔案，找不到狀態。後果:(1) ExitWorktreeTool 回報「No active worktree session」，無法回原目錄亦無法移除 worktree（AC-189-02 不成立）；(2) worktree 內的存取隔離因 `current_worktree_root()` 回傳 `None` 而一律放行，主工作樹外檔案不會被擋下（AC-189-03、AC-189-08 不成立）。須改為以 git 庫根目錄（`git rev-parse --show-top

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 退回（推進器規則 10）

**退回原因：** 衝突（task PR #113 與 main 衝突，且無負責的 swe tab）。

**事實核對：** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-213-swe-20261307` 分支 `SA-213-swe-20261307` 與 main 衝突，須以 `git merge main` 解衝突後 commit，再以 `task_pr.py open SA-213` 重推重新 review。不得代解；修正內容以 verify-fail 記載的實作缺陷為準（多項 FR-189 缺陷，詳見 verify-fail 各重驗段）。

## 重驗：PR #159 merge-guard FAIL（head 361c53879682da1f510fa837df4648c46970e6e6）
**來源：** 任務分支 `SA-213-swe-20261392` 的 PR #159 merge-guard FAIL（head 361c53879682da1f510fa837df4648c46970e6e6），PR https://github.com/wusung/oh-my-moda/pull/159
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #159 merge-guard FAIL（head 75ffd5c04aed38cae095e0e399973a3ef1a46699）
**來源：** 任務分支 `SA-213-swe-20261392` 的 PR #159 merge-guard FAIL（head 75ffd5c04aed38cae095e0e399973a3ef1a46699），PR https://github.com/wusung/oh-my-moda/pull/159
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #171 merge-guard FAIL（head 75ffd5c04aed38cae095e0e399973a3ef1a46699）
**來源：** 任務分支 `SA-213-swe-20261392` 的 PR #171 merge-guard FAIL（head 75ffd5c04aed38cae095e0e399973a3ef1a46699），PR https://github.com/wusung/oh-my-moda/pull/171
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-213` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

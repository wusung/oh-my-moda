**Task ID:** D-220
**暫停：** 使用者 2026-12-26 指示由 chat 在原 worktree 直接修，推出新 head 後移除本行；不要派 swe。
**來源：** 任務分支 `D-220-swe-20262457` 的 PR #844 review agent FAIL（head 97982e364af708afee44f6c24b9b21e46c85bdd2），PR https://github.com/wusung/oh-my-moda/pull/844
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-220｜實作缺陷｜acceptEdits 逐段判定的連結防護有兩個缺口，會不經詢問存取工作目錄外的檔案（前置狀態:工作目錄有 `d/link` 指向目錄外、`e` 不存在）。(1) `<` 讀取未套用 `linked`:allow `Bash(cat *)`、acceptEdits，執行 `mv d e && cat < e/link/f`。`mv` 由 acceptEdits 放行並設 `linked`，但 `oh-my-moda/crates/oh-my-moda-config/src/permission_rules/bash/allow.rs:150` 的 `approve_read` 只傳 `self.moved`；判定時 `e` 不存在，路徑被視為在工作目錄內，結果 Allow，執行時讀到目錄外檔案且沒有 `Read` 規則（違反 FR-153-35；同檔 173 行的 `tee` 有用 `self.moved || self.linked`）。(2) 迴圈未回頭套用 `linked`:acceptEdits、沒有任何規則，執行 `for i in 1 2; do to

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-220` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #844 review agent FAIL（head fc3cf35b9efab9bf4a54ecfdcab5bd93077cb567）
**來源：** 任務分支 `D-220-swe-20262457` 的 PR #844 review agent FAIL（head fc3cf35b9efab9bf4a54ecfdcab5bd93077cb567），PR https://github.com/wusung/oh-my-moda/pull/844
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-220｜實作缺陷｜`find … -exec` 的 `{}` 代換少算長度，可耗盡記憶體。`oh-my-moda/crates/oh-my-moda-config/src/permission/protected/found.rs:51` 的 `marks` 只數「含 `{}` 的字詞數」，`:67` 以 `len + marks * with.len()` 扣預算；`replaced`（`:14`）卻換掉字詞內每一處 `{}`。輸入:起點為約 15,000 字元的路徑 `/aaa…`，命令 `find /aaa… -exec echo {}{}…{} \;`（單一字詞含 8,000 個 `{}`，整串約 3.1 萬字元）。預算 50,000 放行前兩種內容（約 16,007＋31,007），實際配置 8,000 × 15,001 ≈ 1.2 億個 `Ch`（數 GB），在權限判定階段就讓 ommd 記憶體耗盡或被系統終止；此判定沒有命令長度上限，各權限模式都會執行。修法:依 `{}` 的出現次數扣預算（或代換前先算出實際總長度），並加一個單一字詞含多個 `{}` 的回歸測試。（由

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-220` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #844 review agent FAIL（head b3cd5e8361bf7f29341145bbaa9c2b52b6b54bf7）
**來源：** 任務分支 `D-220-swe-20262457` 的 PR #844 review agent FAIL（head b3cd5e8361bf7f29341145bbaa9c2b52b6b54bf7），PR https://github.com/wusung/oh-my-moda/pull/844
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-220｜實作缺陷｜`find` 條件在括號內用 `-o` 時，起點被誤判為已排除，刪除家目錄的寫法不判為關鍵路徑。輸入:`find ~ \( -name x -o -type d \) -exec sh -c 'rm -rf "$1"' _ {} \;`，allow `Bash` 或 bypassPermissions。`oh-my-moda/crates/oh-my-moda-config/src/permission/protected/found.rs:90` 只在 `depth == 0` 時把 `-o`／`-or`／`,` 標為 `unsure`，第 92 行仍讓括號內的 `-name x` 設定 `excluded`，第 45 行因此得到 `includes_start = false`。剩下的候選只有「未知」與 `~/…`，兩者搭配 `rm -rf "$1"` 都不算關鍵路徑；但 `~` 本身符合 `-type d`，實際會執行 `rm -rf` 家目錄。違反 `docs/usage.md` 本 PR 新增的敘述「起點是家目錄、`/` 等關鍵路徑時，`rm -rf "

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-220` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

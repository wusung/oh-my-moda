**Task ID:** D-172
**來源：** 任務分支 `D-172-swe-20262374` 的 PR #761 CI FAIL（run 51498645440）（head 4ad37cb8f3b2c355146e8e0b13fe37de664e3c70），PR https://github.com/wusung/oh-my-moda/pull/761
**失敗項目**：CI FAIL（run 51498645440）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 51498645440 build cargo build 失敗

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #761 review agent FAIL（head 4ad37cb8f3b2c355146e8e0b13fe37de664e3c70）
**來源：** 任務分支 `D-172-swe-20262374` 的 PR #761 review agent FAIL（head 4ad37cb8f3b2c355146e8e0b13fe37de664e3c70），PR https://github.com/wusung/oh-my-moda/pull/761
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-172｜實作缺陷｜與 allow 規則混用時，唯讀段落可能不經詢問就執行工作目錄內的程式（違反 FR-304-06）；另有萬用字元落在選項值時漏查目錄的問題（違反 FR-304-11、FR-304-19）。細節見下方 1～3。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #761 review agent FAIL（head f92f97b7663c2bb937359fb0c780d0541dcd47fd）
**來源：** 任務分支 `D-172-swe-20262374` 的 PR #761 review agent FAIL（head f92f97b7663c2bb937359fb0c780d0541dcd47fd），PR https://github.com/wusung/oh-my-moda/pull/761
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-172｜實作缺陷｜`printf` 的 `%n` 會改寫 shell 變數，但仍判為唯讀（違反 FR-304-06）。`readonly/special.rs` 的 `printf()` 只擋開頭為 `-` 的第一個引數，沒有檢查格式字串。bash 內建 `printf` 的 `%n` 會把已輸出的字元數存入引數指定的變數，所以 `sh` 是 bash 時，`printf 'abc%n' PATH && ls` 會把 PATH 設成 `3`，接著執行工作目錄內的 `3/ls`。兩段都判為唯讀，不需要任何 allow 規則就免詢問執行，條件比上一輪的 `printf -v` 更寬。同一寫法也能改 `HOME`，使 `~/…` 的路徑檢查與實際讀取的檔案不同。`permission_rules/bash/allow.rs` 的 `is_harmless` 也只擋 `-` 開頭，之後的唯讀段落同樣受影響。建議:格式字串含 `%n`（含旗標、寬度、精度與長度修飾）時不算唯讀，最好只接受列出的轉換字元；兩處共用同一判定，並把 `%n` 加入固定測試、端到端測試與隨機測試片段。
> D-172｜實作缺陷｜有無法解析的 `Read(…)` deny 或 ask 規則時，萬用字元讀取仍免詢問（違反 FR-304-19「規則無法解析時視為無法確定」，該條同時適用遞迴與萬用字元）。`unclear_rules` 只在 `readonly/files.rs` 的 `tree()` 檢查；`readonly.rs` 的 `check_wild` 對會讀取內容的命令只呼叫 `content()`，沒有看這個旗標，而 `Restrictions` 又會略過 `Form::Inert` 的規則。例如 deny 為 `Read(!x)` 或漏了右括號的 `Read(secret.txt` 時，`grep -r L1 .` 會詢問，`cat *.txt`、`head *` 卻直接執行。`tests/rules.rs` 對 `Read(!x)` 只測了 `grep -r`、`rg`、`diff`。建議:`row.reads` 的命令帶未加引號的萬用字元且 `unclear_rules` 為真時不算唯讀，並補 `cat *.txt`、`head *`、`grep L1 *` 的測試。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #761 review agent FAIL（head 2ac18c1968d3ae272bdb8cf7fb0c0942f5748033）
**來源：** 任務分支 `D-172-swe-20262374` 的 PR #761 review agent FAIL（head 2ac18c1968d3ae272bdb8cf7fb0c0942f5748033），PR https://github.com/wusung/oh-my-moda/pull/761
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-172｜實作缺陷｜`strings -o <外部檔案>` 不詢問就讀出工作目錄外的檔案，違反 FR-304-11。`readonly/commands.rs:211` 把 `o` 列為取值的短選項（`"enostTU"`），但 binutils 的 `-o` 不取值，是 `--radix=o` 的別名。`options::parse` 因此把 `strings -o ../../out/o.txt`、`strings -o /etc/passwd`、`strings -o ~/.ssh/id_rsa` 的路徑當成選項的值，既不放進 `operands`，也不放進 `paths`，`scope.content` 完全沒有檢查。寫明路徑的 `Read(路徑)` 規則不受影響:`permission/bash_files/commands.rs:74` 的 `strings` 取值選項是 `"TUenst"`，沒有 `o`，兩份清單不一致。修正:`o` 移到不取值的 `flags`，補上這幾個命令的測試，並逐一核對其他命令的取值選項與手冊一致。
> D-172｜實作缺陷｜`ls | rg L1 </dev/null` 不詢問就搜尋整個目前目錄，可讀出被 deny `Read` 的檔案，違反 FR-304-19。`readonly.rs` 的 `search` 只要 `piped` 為真且沒有路徑就略過 `scope.tree(".")`，但 `</dev/null` 取代了管線的標準輸入，而 `syntax.rs` 的 `redirect` 對 `/dev/null` 回傳 `None`，`Stage` 沒有留下這項資訊。`rg` 的標準輸入不是檔案、管線或 socket 時會改為搜尋目前目錄。修正:這一段有任何標準輸入重新導向時，不視為讀取管線，並補上搭配 deny `Read(./secret.txt)` 的測試。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #761 review agent FAIL（head 7a505cedc0945fa8c049857a02f65d16a7611624）
**來源：** 任務分支 `D-172-swe-20262374` 的 PR #761 review agent FAIL（head 7a505cedc0945fa8c049857a02f65d16a7611624），PR https://github.com/wusung/oh-my-moda/pull/761
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-172｜實作缺陷｜`ps -auxe`、`ps -axe`、`ps -ax -e` 會被判為唯讀，不詢問就列出同一使用者其他行程的環境變數，可能包含 ommd 本身的 API 金鑰。`readonly/special.rs` 的 `ps()` 只在「有不以 `-` 開頭的引數」時（`bsd`）才檢查小寫 `e`，這三種寫法的引數全部以 `-` 開頭，所以放行。但 procps 先以 SysV 語法解析，`-x` 不被接受、或 `-u` 後面的使用者 `xe` 不存在時，會改用 BSD 語法重新解析同一組引數（man ps 對 `ps -aux` 的說明），此時 `e` 是「顯示環境變數」。`BashTool` 以 `remove_inherited_credentials` 移除子行程的金鑰，這個寫法可從 ommd 行程的環境讀回來，且 `-p`、`plan`、`dontAsk` 都直接執行。修正:引數可能退回 BSD 解讀時（以 `-` 開頭的短選項群組同時含 `x` 與 `e`、`-u` 的值含 `e`，或分散在不同引數），一律不算唯讀；較簡單的做法是只接受列出的寫法，例如 `

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

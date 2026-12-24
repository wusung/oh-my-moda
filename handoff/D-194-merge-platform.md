**Task ID:** D-194
**PR:** #759 https://github.com/wusung/oh-my-moda/pull/759
**分支：** D-194-main-swe-20262332
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-194-swe-20262332
**Head：** a9a5919f278e0ea2bdb72f6735110ec3ef13a882
**標題：** D-194: 檢查 -c 內嵌腳本中的刪除，HOME、PWD 可能重設時從嚴
**開立：** task_pr.py 2026-12-24 13:57:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-194
**分支：** D-194-main-swe-20262332（以 main 為基底，不依賴 #736／D-225）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-194-swe-20262332
**交接單：** handoff/D-194-swe-20262332.md（「接續 2 Reply」）

## 修正輪 3（審查 FAIL：清除環境之前的設定）

- `sudo`、`env -i`、`env -u`、`exec -c`、`xargs --process-slot-var` 之前的變數設定（含 `export` 與 `HOME`）同時以原值與空值判定；之後的 `NAME=value` 才算確定。
- 一併修正：`env -C`、`sudo -D`、`find -execdir` 之後雙引號內的 `$PWD`；連續的 `env -C`；`time` 之後的設定。
- 新增 `tests/real_shell.rs`：700 個隨機命令與真正的 shell 比對，不符 0 個；修正前的實作不符 101 個。`sudo` 是測試目錄中的替身，命令不含 `rm`。
- 12,688 個命令新舊版比對：41 筆有差異，判定種類都沒有改變。
- 整個 workspace 4116 通過、1 失敗；失敗的是受新測試搶 CPU 影響的計時測試，改為不同時執行後，該執行檔重跑 4 次全部通過。
- 各指令對環境的影響與已知限制見 `handoff/D-194-swe-20262375.md` 的「修正輪 3 Reply」。

## 修正輪 2（堆疊溢位）

- `-c` 腳本、相接的指令（`xargs`、`find -exec` 等）與群組共用同一個總深度 40；原本各有 40 層的上限會相乘，約 1,000 字元的命令就讓 debug 版 `ommd` 在 8 MB 堆疊下中止。
- debug 版判定需要的堆疊由約 7.0 MB 降為最多 446 KB。
- 新增 `tests/d194_nesting_stack.rs`（子行程、1 MB 執行緒，含隨機混合），以及完整 `ommd` 在 8 MB 下的端對端測試。
- 12,688 個命令（含巢狀 1～10 層）新舊版判定相同。整個 workspace 4080 通過、0 失敗、10 略過。
- 合計超過 40 層時，含 `rm`、`rmdir` 的視為關鍵路徑；較深處的受保護路徑寫入與 `Read`、`Edit` 規則不檢查，usage.md 已寫明。
- 遞迴函式與上限的清單見 `handoff/D-194-swe-20262375.md` 的「修正輪 2 Reply」。

## 修正輪 1（審查 FAIL 之後）

- 內嵌腳本、引數、環境變數、刪除目標與大括號展開，都先計量再複製，同一個命令的各層共用總量（`protected/budget.rs`）。超過時從嚴，並同時看腳本與引數是否含刪除命令。
- 同類一併修正：`{,,,…}<長文字>`、相接的 `xargs`（記憶體）與相接的 `find -exec`（堆疊溢位）。
- 移除 `Visitor::unread` 固定傳 `false` 的 `removes`。
- **`Read(路徑)`、`Edit(路徑)` 的 deny、ask 規則現在也套用到 `-c` 腳本內的檔案**（從嚴），usage.md 已寫明並有測試。
- `bypassPermissions` 不套用刪除檢查，`sh -c` 內的刪除仍會執行；usage.md 已寫明並有測試。
- 新增 `tests/d194_expansion_limits.rs`：以計量配置器確認每個案例不超過 256 MB、CPU 時間 1 秒，含隨機組合。12,000 個隨機的一般命令，新舊版判定相同。
- 已合併 main（含 #740）。各位置的上限與合併前後的測試結果見 `handoff/D-194-swe-20262375.md` 的 Reply。
- 已知未處理新增：`sh $X -c '…'`（`$X` 是空的時會執行）；展開超過上限時，`Read`、`Edit` 規則不檢查超過的部分。

下列測試數字與 commit 清單是第一輪的紀錄。

## 改了什麼

- `sh`、`bash`、`zsh`、`dash`、`ksh` 以 `-c` 執行的腳本，以同一套規則判定其中的刪除與受保護路徑寫入，包含 `find -exec`、`xargs`、`sudo`、`timeout` 執行的與多層巢狀。
- `HOME`、`PWD` 可能重設時，原值與未知值都判定；帶重新導向的變數設定不採用固定文字。
- `sh` 可能是 dash，也可能是 bash，因此以兩種讀法判定；`bash -c` 只用 bash。`$'…'`、`${ 命令; }`、大括號寫成的命令也會判定。

解析器與 Bash 工具執行用的 shell（`sh`）沒有改動。這項檢查用來避免誤刪，不是安全邊界。

## Commit（`git log --oneline --no-merges main..HEAD`）

```
ec4016994 D-194: 內嵌腳本以 bash 與 dash 兩種讀法判定
b5fd7e120 D-194: 補內嵌腳本的端對端測試與說明
1da422de4 D-194: 上百段內嵌腳本的判定在 1 秒內結束
e5aa5524c D-194: 檢查 -c 內嵌腳本中的刪除，HOME、PWD 可能重設時從嚴
```

e5aa5524c 的說明提到的 `inline/read.rs`，已在 ec4016994 由 `reading.rs` 取代。

## 檔案

| 檔案 | 原因 |
|---|---|
| `bash_script/invocation.rs`（新） | 解析 shell 的選項，找出 `-c` 腳本的位置 |
| `permission/protected/inline.rs`（新） | 取出 `-c` 腳本、帶入引數與變數後走訪 |
| `protected/reading.rs`、`bash_only.rs`、`ampersand.rs`（新） | bash、dash 兩種讀法，以及 bash 專有寫法 |
| `protected/vars.rs`、`vars/inherit.rs`、`vars/replace.rs` | 不確定的重設、匯出的變數、帶入固定文字 |
| `protected.rs`、`protected/check.rs`、`command.rs`、`walk.rs`、`wrapper.rs` | 呼叫點，以及 cwd、家目錄只解析一次 |
| `protected/tests/{inline,inline_shells,resets}.rs`、`d135_protected_paths.rs` | 單元與端對端測試 |
| `docs/usage.md`、`docs/notes/swe/D-194.md` | 說明與紀錄 |

## 驗收與測試

- AC-289-09 f-3 與 G 段的 `-c` 案例（含不應誤擋的案例）、`HOME`／`PWD` 重設、帶重新導向的設定，都有單元測試。
- 端對端（假 `rm`）：有 `Bash(sh *)`、`Bash(bash *)` allow 規則時，`sh -c 'rm -rf .'` 在 default、acceptEdits 詢問，`-p` 與 dontAsk 拒絕；一般腳本照常執行。
- 10 層巢狀與 200 段的判定在 1 秒內結束；既有斷言沒有刪減。
- 整個 workspace：4001 通過、0 失敗、10 略過。`cargo check --workspace --tests` 結束碼 0。這兩項在合併 REFAC-006 之前執行。
- 合併 REFAC-006 之後重跑：端對端測試在有、沒有 bwrap 的環境各 9 通過；agent、cli 單元測試通過；module lint OK。

`within_a_second` 量的是實際時間，取最多 5 次中最快的一次。機器負載很高時可能誤報，請先看 CPU 時間，不要直接放寬上限。

## 已知未處理

| 判定不出的寫法 | 哪個 shell 會執行 |
|---|---|
| `eval`、`command eval`、`trap '…' EXIT`、`bash -c 'eval …'` | dash 與 bash --posix |
| 腳本由標準輸入讀入：`sh <<X`、`echo '…' \| sh`、`. /dev/stdin <<X` | dash 與 bash --posix |
| 命令或腳本來自變數、命令替換：`$x`、`sh -c "$x"`、`sh -c '$x'`、`sh -c 'eval "$x"'`、`sh -c "$(echo '…')"` | dash 與 bash --posix |
| `bash -c` 腳本內：here-doc 內的 `${ 命令; }`、`x='a[$(命令)]'; ((x))` | dash 與 bash --posix |
| 最外層 here-doc 內的 `${ 命令; }`、`source <(…)` | 只有 bash --posix |

- 腳本總量超過 50,000 字元或巢狀超過 40 層：含 `rm`、`rmdir` 時視為關鍵路徑；只寫入受保護路徑時不會命中。
- `cd sub > /不存在/x; rm -rf .`：`cd` 因重新導向失敗而沒有執行的情況沒有處理。
- 迴圈或函式內，較晚才重設的 `HOME` 對前面的命令沒有涵蓋。
- zsh、ksh 沒有以真正的程式對照。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

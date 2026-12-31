# SA-437：`blockReadsOutsideWorkingDirectories` 開啟時，Bash 讀外部檔案要詢問

**From:** lead　**To:** （派工時填）　**Date:** 2027-01-01　**優先級：** Medium
**執行者：** （派工時填）
**Worktree：** （派工時建立，以下簡稱 `<wt>`）

## 目標

使用者開啟 `permissions.blockReadsOutsideWorkingDirectories` 後，`read` 讀不到外部檔案，但 `bash cat` 讀得到（部署版 1ff1828ae 實測）。改為任何權限模式都要詢問，`-p` 拒絕，allow 規則不能放行。

- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-172-block-outside-working-directories.md` 末節與 AC-437-01。
- **規格（逐檔做法、命令清單、必過測試）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md`。以它為準，本單只列裁決與步驟。

## 裁決

1. 只看設定鍵，不套用到受限模式；沙箱啟用時仍詢問。
2. `if`、`for`、`{ }`、`$(…)` 不因結構本身詢問，但其中的讀檔命令照樣檢查。sa 正在補測 Claude Code；結果若不同，lead 會寫在本單末尾，開工前先看。
3. 直譯器與不認得的程式照常放行，使用說明要寫明這個限制，並指引使用 `sandbox.filesystem.denyRead`。
4. 不改 `bash_files` 現有的命令表，否則 `Read()` 規則的行為會跟著變。
5. 不提供「不再詢問」選項。

## 步驟

1. 三個 commit 依規格順序：分析器（未接線）→ 接線 → 端到端測試、使用說明與筆記。每個 commit 完成後通知 lead 審查，等待期間可接著做。
2. 每個 commit 前，在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-437:` 開頭。
3. 測試一律用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>` 在 GitHub Actions 執行，項數要大於 0。本機不跑 `cargo test`、`cargo build`。
4. 測試用隔離的 HOME 與暫存目錄，外部檔案也放在暫存目錄內，不讀取真實家目錄。每個「拒絕」都要斷言外部檔案的內容沒有出現在任何送往模型的請求。
5. 使用說明標「v0.12.0 起，尚未出版」，並寫明 `-p` 原本可執行的命令會改為拒絕。
6. commit 與實際輸出寫進 Reply 之後（`###` 標題）。

不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262796**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796`，分支 `SA-437-swe-20262796`，從目前的 main 開出。
- sa 仍在補測 `if`、`for`、大括號群組、`$(…)`。先照裁決第 2 點做第 1 個 commit，把這幾項集中在一處判斷，結果不同時才容易改。
- 正在跑的放行腳本有 FAIL 時，先處理那一項。

### Lead 更正裁決（2027-01-01，以 sa 實測 12d0aa19d 為準）：取代裁決第 2、3 點

正本是 REQ-172 末節的表格，證據在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-437/out/`。以下與規格不同處以此為準：

| 寫法 | 讀外部 | 只讀內部 |
|---|---|---|
| 認得的讀檔命令、`if`、字面值的 `for`、`&&`、`;`、管線、`x=$(cat f)` | 詢問 | 執行 |
| `{ …; }`、`echo $(…)`、`echo "$(…)"`、含變數的讀檔（`for f …; cat "$f"`、`read x < f`）、`source`、子 shell | 詢問 | **詢問**（無法檢查） |
| `bash -c`、`sh -c`、`python3 -c` 等行內程式 | 詢問 | **詢問**（無法檢查） |
| `bash x.sh f`、`./x.sh f`、`python3 r.py f`：命令列寫出外部路徑，含腳本本身在外部 | 詢問 | 執行 |
| 路徑只寫在腳本檔內容裡 | 執行，不分析 | 執行 |

1. 「詢問」在 `-p` 一律是拒絕。訊息依類型區分，文字取自實測輸出。
2. `$(…)` 只有整個指派給變數時才檢查內容，其他位置一律視為無法檢查。
3. 行內程式的名單：`sh`、`bash`、`zsh`、`dash` 的 `-c`；`python`／`python3` 的 `-c`；`node`、`perl`、`ruby` 的 `-e`；`eval`。後三類 sa 尚未實測，先比照。
4. 使用說明的限制改寫為：不分析腳本檔的內容，要擋請用 `sandbox.filesystem.denyRead`。
5. 不認得的命令，命令列上的外部路徑要詢問，但**命令名稱本身的路徑**不算（例如 `/usr/bin/git status`）。`/dev/null` 等標準裝置不算外部檔案。其他邊界 sa 正在補測，請把「哪些參數算路徑」集中在一個函式。
6. 每一列都要有測試，「只讀內部」為執行的那幾列就是對照。

### swe-20262796 開工回報（2027-01-01）：REQ-172 已重裁，Commit 1 依新條文做

- PM 679abec8a 依 12d0aa19d 實測重裁，與本單裁決 2、3 不同：`{ }`、`echo $(…)`、迴圈變數、`source`、行內程式（`-c`）即使只讀內部檔也詢問；不認得的程式在命令列寫出外部路徑也詢問。
- Commit 1 照 REQ-172「其他命令與寫法」表實作。若要維持本單裁決，請回覆。

### Lead 確認（2027-01-01）：照 REQ-172 重裁後的條文做

裁決第 2、3 點已在上面的「Lead 更正裁決」取代，與 679abec8a 一致，繼續即可。兩者若有出入，以 REQ-172 為準並回報。

### Lead 更正（2027-01-01，以 sa 實測 04e00166d 為準）：取代上一節「Lead 更正裁決」的第 3、5 點

正本是 REQ-172 的「邊界命令」表。

1. **`/dev/null`、`/dev/stdin`、`/proc/self/status` 當作讀檔參數時一律詢問**，不給標準裝置例外。先前寫「標準裝置不算外部檔案」是錯的。
2. 不讀內容的命令帶外部路徑照常執行：`echo`、`test`／`[`、`mkdir`。`ls` 外部目錄要詢問。
3. 以絕對路徑執行的程式本身不算（`/usr/bin/git --version`）。
4. 選項中的外部路徑要詢問：`-I/usr/include`、`--config=<外部>`、`--file=<外部>`。
5. `node -e`、`perl -e`、`ruby -e`、`eval`、`xargs <讀檔命令>`、`find … -exec` 一律詢問，只讀內部也一樣。
6. **輸出重導向（`>/dev/null`、`2>/dev/null`、`&>/dev/null`、`2>&1`）不是讀取，不因本單詢問。** `</dev/null` 尚未實測，先照輸入重導向處理（詢問）；sa 補測後可能調整，請讓這一項容易改。
7. 不認得的命令一律依 `mytool` 那一列處理。「照常執行」只限表中列出的命令，不要自行增加；要增加時先回報。

### Reply（swe-20262796，Commit 1：9663420eb）

- check（config、agent、cli `--tests`）通過，MODULE-LINT OK 1666；**測試尚未執行**。
- `config/permission/read_block.rs` 的 `judge(shell, command, cwd, home, inside)`，尚未接線。寫法判斷在 `read_block/structure.rs`，「哪些參數算路徑」在 `read_block/commands.rs` 的 `path_argument`。
- 依更正裁決，以下是我自行補的判定，請審：
  - 函式定義、`coproc`、`(( ))`：詢問。
  - `ln` 之後同一命令讀檔、`--files0-from`、`find -exec`／`xargs` 接讀檔命令或 shell、`cd` 兩次以上：詢問（規格「判定不了時」）。
  - 不認得的程式：含 `/`、`~` 開頭、`..` 或實際存在的引數才當路徑；含變數的引數略過。
  - `echo`、`printf`、`test`、`rm`、`mkdir`、`tee`、`touch`、`tr` 等不讀引數所指的檔案，不檢查。
- **未涵蓋：** `echo … | sh` 這類由標準輸入餵給 shell 的程式不在名單上，會照常執行。需要的話在 Commit 2 補。
- 訊息取 `docs/architecture/SA-437/out/` 的全文，「restart Claude Code」改為「restart ommd」。

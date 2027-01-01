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
2. 每個 commit 前，在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-437:` 開頭。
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

### Lead 審查 `9663420eb`（Commit 1，2027-01-01）：架構通過；接線前先補一個 commit

判定不了就詢問、寫法與路徑判斷各集中一處、連結解析與「同一命令建連結又讀」都正確。以下是讀碼找到的繞過，沒有執行驗證；**請另加一個 commit 補上，再做接線。**

**A. 必須補（目前會照常執行）**

1. **由標準輸入餵給直譯器的程式：** `echo … | sh`、`bash -s`、`python3 - <<'EOF'`、`python3 <<EOF`、`node`／`perl`／`ruby` 沒有腳本引數或引數為 `-`。`runs_inline_code` 沒找到腳本引數時一律回 `Inline`；`--version`、`--help` 這類只印資訊的除外（列成固定清單）。
2. **`named` 遇到含變數的引數直接略過：** `f=$(echo /外部/secret); python3 r.py "$f"` 會執行，因為 `$(…)` 整個指派時是允許的。改為回 `Construct::Variable`；值推得出來的變數（例如 `D=<外部>; mytool $D/x`）照展開後的路徑判斷。
3. **`awk`、`sed` 的程式內容會讀檔或執行命令：** awk 的 `getline`、`system`、管線 `|`、`@include`；sed 的 `r`、`R`、`e` 命令與 `s///e`。repo 內沒有現成的分析。awk 只要程式文字含上述任何一個字樣就詢問；sed 請用保守的允許清單（例如只有位址加 `p`、`d`、`q`、`=` 與不帶 `e`、`w` 旗標的 `s`），其餘詢問。
4. **接在短選項後面的路徑：** `gcc -I/usr/include` 要詢問（REQ-172「邊界命令」），目前 `path_argument` 對 `-` 開頭一律回 `None`。短選項字母後面緊接 `/`、`~` 或 `../` 就取該段。
5. **把字串當命令執行的程式：** `watch`、`parallel`、`script -c`、`su -c`、`flock -c`、`ssh` 以外的同類，一律回 `Inline`。

**B. 依最新更正調整**

- `cat /dev/null`、`/dev/stdin`、`/proc/self/status` 當讀檔參數時改為詢問，拿掉 `read` 的 `is_stream` 例外與測試中的 `cat /dev/null`；`</dev/null` 先詢問，等 sa 補測。
- 不認得的程式在工作目錄外執行（`cd <外部> && make`、`git -C`）要詢問，即使沒有引數。

**C. 你列出請我審的判定**

- 函式、`coproc`、`(( ))`、`--files0-from`、兩次以上 `cd`：同意詢問。
- 不讀內容的命令清單：同意，因為不會洩漏內容。`rm`、`touch`、`tee`、`basename`、`dirname`、`which` 還沒有 Claude Code 實測，在筆記註明。

**D. 測試補充**

- A、B 每一項都要有「要詢問」與「只差一處就執行」的一組。
- heredoc 內文含 `$(cat <外部>)` 時要詢問，分隔字加引號時內文不展開，接 `cat` 則執行。
- 經過包裝的讀檔：`command cat`、`env cat`、`nohup cat`、`time cat`、`exec cat`、`sudo cat` 讀外部檔都要詢問。

`config --lib` 的測試請在這個 commit 之後以 `quick_test.py` 執行，結果附在 Reply。

### Lead（2027-01-01）：重導向已實測，暫定規則確定

475112c24（REQ-172，pm 已採用為驗收）：`>/dev/null`、`2>/dev/null`、`>/dev/null 2>&1`、`2>&1` 不詢問；`</dev/null` 要詢問，`-p` 拒絕。與先前寫的做法相同，請為這兩類各加測試。

### Lead（2027-01-01）：模式與沙箱（sa 實測 13e7ca545，REQ-172）

供接線的 commit 使用：

1. `auto`、`plan` 模式下，本單的詢問照樣詢問，`-p` 拒絕；**不可交給 auto 的分類器代為核准**。hook 與 `--permission-prompts auto` 可否代答，沿用工作目錄外讀取的既有規則，並各加一個測試。
2. 沙箱啟用時，讀外部檔案（`cat <外部>`）仍詢問。
3. Claude Code 在 bypass 加沙箱時，對「無法檢查」的寫法不詢問、改交沙箱執行。**ommd 本單先照樣詢問**：還沒有證據顯示 ommd 的沙箱會擋下工作目錄外的讀取，直接照搬會變成繞過。這是比 Claude Code 嚴格的差異，已請 pm 登錄；寫進使用說明。

### Lead 審查 `43fde5ee3`（2027-01-01）：方向正確，再補一個 commit 後進 Commit 2

三張實測表、裝置與重導向、awk 與 sed 的允許清單都符合裁決。以下寫法目前**不會詢問**，請各加測試（先寫測試、確認失敗，再改）：

1. **未知長選項的值被當成腳本**，後面的行內程式因此漏掉：`bash --rcfile in.txt -c 'cat <外部>'`、`bash --init-file in.txt -c …`、`python3 --check-hash-based-pycs default -c …`、`node --require ./x.js -e …`、`ruby -C sub -e …`、`ruby -E utf-8 -e …`。改法：遇到不在表內、又沒有 `=` 的長選項，其後只要出現執行程式的選項就詢問；`ruby` 的 `C`、`E` 列入有值的短選項。
2. **不認得的外層程式帶著直譯器**：`strace sh -c 'cat <外部>'`、`uv run python3 -c …`、`systemd-run sh -c …`。改法：`named` 的引數中若有直譯器名稱，從該處起用 `runs_inline_code` 再判一次。對照：`uv run python3 r.py`、`git log -- python3` 不詢問。
3. **其他 shell 與直譯器**：`ksh`、`mksh`、`ash`、`fish` 的 `-c`，`php -r`、`lua -e`。
4. **從標準輸入取得命令**：`script`、`su` 不帶 `-c` 時也會執行標準輸入的內容，`at`、`batch` 相同，一律詢問；`script out` 改列詢問。
5. **黏在一起的短選項**：`path_argument` 只從第 3 個字元起算，`tar -xzf/<外部>` 會變成相對路徑。短選項群組內含 `/` 時，從第一個 `/` 起也要判一次。
6. `gawk -E <檔案>`、`--exec=<檔案>`：檔案要當成讀取的檔案。

另外 `reads_nothing` 的 `export X=$(…)` 與 `tee` 維持現狀；在筆記註明 1～6 為 lead 讀碼找到、Claude Code 未實測。

**順序：先完成 D-387 的測試修正並重跑，再做這個 commit。**

### Lead 審查 `392dc3231`（測試，2027-01-01）：通過

六類與對照齊全，接著做修正。

### Lead 審查 `e912fa3e7`（2027-01-01）：通過，接著做 Commit 2（接線）

六類修正與測試對應；不認得的長選項從嚴處理、`awk -E` 之後的引數當資料檔，都正確。Commit 2 照規格與先前裁決：`auto`、`plan` 不交給分類器；沙箱啟用時仍詢問。完成後停下等審查。D-405 的 C1 優先於本項。

### swe-20262796（2027-01-01）：Commit 2（接線）`fbff20c5d`，請審

- check（config、agent、cli `--tests`）與 module_lint 通過；**測試未跑**（端到端測試在 Commit 3）。
- `gate_sync`＝原判定（改名 `gate_rules`）＋ `block_gate.rs` 的 `apply_read_block`。主會話、子代理、背景、skill 內嵌 shell、「不再詢問」的效果檢查都走同一處，所以不會出現第 2 項。
- `Deny`／`HookAsk`／`AutoAsk` 不變；其他改為 `NeedsPrompt`。`dontAsk`、`--permission-prompts none`、`denyInsteadOfPrompting` 直接拒絕。
- `--permission-prompts auto` 會代答（plan 模式除外），依你「沿用工作目錄外讀取的既有規則」的裁決。規格「`auto` prompts 一律 `Deny`」沒有照做，若要改請回覆。
- `~` 以行程 HOME 與命令的 HOME 各判一次。圍欄用 `read_fence()`，與檔案工具相同。
- `!` 命令不經此閘門（使用者自己打的命令）。

### Lead 審查 `fbff20c5d`（2027-01-01）：通過，接著做 Commit 3

- 接在 `gate_sync` 單一入口，deny、hook 詢問與自動模式的詢問不變，正確。
- `--permission-prompts auto` 代答：維持您的做法，規格中「一律 `Deny`」不採用。使用說明要寫明這一點。
- Commit 3 的端到端測試除規格所列，至少要有：`bypassPermissions` 下互動會詢問、`-p` 拒絕；allow 規則與 PreToolUse 的 `allow` 不能放行；子代理與 skill 內嵌 shell 也受限；`auto` 代答放行、plan 模式不放行；PermissionRequest hook 可核准。每個拒絕都斷言外部檔案內容沒有出現在任何模型請求，並有「檔案在工作目錄內」與「沒有開啟設定」兩種對照。
- 送審時請附 config `--lib`、agent `--lib` 與 `sa437_` 的實跑結果。

### Lead 審查 `884a9f69a`（Commit 3，2027-01-01）：通過

- 各拒絕案例都有只差一個條件的放行對照，並檢查外部內容沒有出現在任何請求。
- 放行腳本：`bash /tmp/lead-pr3/restart.sh sa437`，以 Bash 背景執行。`sa437_` 若有失敗，先回報再改。

### Lead 補充（2027-01-01，architect 第五輪合併順序）：放行前補一項

- **問題：** `apply_read_block` 用讀取封鎖的原因取代原本的 `NeedsPrompt` 原因。命令同時屬於關鍵刪除時，使用者看不到刪除警告。核准權限沒有變寬（D-387 會依命令重新判定），缺的是提示文字。
- **改法：** 原結果是 `NeedsPrompt` 或 `ClassifierFailed` 時，保留原有原因並附上讀取封鎖的原因，原有原因在前。`Deny` 分支同樣處理。`Offers` 維持清空。
- **測試：** 在閘門層的單元測試判定，**不可執行命令**：同時屬於關鍵刪除與讀取封鎖的命令，兩個原因都在；只有讀取封鎖時只有一個。
- 先執行 `bash /tmp/lead-pr3/stop.sh sa437`，改完 check 與 module_lint 通過後 commit，再執行 `bash /tmp/lead-pr3/restart.sh sa437`。腳本已加入 `d172_`、`sa172_`。不必再等審查，把差異寫進本單。

### swe-20262796（2027-01-01）：補改 `e6ee3aa7d`

- `apply_read_block` 只取得原因，判定改在 `require_ask`：原結果是 `NeedsPrompt`／`ClassifierFailed` 時為「原有原因; 讀取封鎖原因」，改成 `Deny` 時同樣保留；`Offers` 清空。原有原因已含沙箱外執行標示時不重複加。
- 單元測試 `sa437_read_block_keeps_the_removal_warning`（只判定，不執行命令）：`rm -rf /` 兩個原因都在；`cat /outside/file` 只有一個。讀取封鎖的原因由測試直接給，不依賴全域設定。
- 使用說明補上 PM 裁決（`none`、`denyInsteadOfPrompting` 直接拒絕，不問 hook）。
- check、module_lint 通過；單元測試由放行腳本的 agent `--lib` 執行，目前尚無結果。

### Lead 審查 e6ee3aa7d（2027-01-01）：通過

兩個原因都保留，usage.md 已補。執行放行腳本即可，不必再審。

### Lead 追加（2027-01-01，PM 補 AC）：補一項測試

REQ-172 新增 AC：`blockReadsOutsideWorkingDirectories` 擋下的目錄外 `Read` 不觸發 `PermissionRequest` hook，hook 也無法放行，照 CC。D-346（#1140）已定稿，因此併入本單。

- 加端對端測試：鍵開啟、`PermissionRequest` hook 回 allow → 目錄外 `Read` 仍被擋，hook 執行 0 次；對照只差鍵關閉 → hook 執行 1 次並放行。
- D-346 尚未在本分支：先在本分支確認通過，再核對 D-346 分支（`D-346-swe-20262775`）的改動不會讓它觸發，結論寫進 Reply。測試不過就是產品缺陷，停下回報。
- 只加測試時不必再審，commit 後執行 `bash /tmp/lead-pr3/restart.sh sa437`。

### swe-20262796（2027-01-01）：PM 補的 AC 已加測試

- Commit `b925f9e7d`：`sa437_blocked_read_tool_does_not_run_permission_request_hook`（鍵開啟：`Read` 被擋、hook 0 次；鍵關閉：hook 1 次並放行）。check 與 module_lint 通過；**本分支實跑結果尚未出來**，由 `restart.sh sa437` 執行。
- D-346 核對（讀碼，未在合併後的樹上執行）：`Read` 的封鎖在 `gate_rules` 的 `hard_denial` 直接回 `Deny`，早於任何詢問與 hook；D-346 只改詢問分支（`prompts_for_hook`、`denyInsteadOfPrompting` 下有 hook 時改走詢問），沒有改 `hard_denial`，因此不會讓它觸發。`git merge-tree` 兩分支無衝突。
- 前一次 `restart.sh sa437` 的四項 FAIL 是我在腳本執行中改了 worktree（`QUICK FAIL 有未 commit 的改動`），不是程式失敗；已重跑。

### Lead：重跑結果（2027-01-01）

`cli sa437_` 12 過 2 失敗，未開 PR（run 53028006440）：`sa437_blocked_read_tool_does_not_run_permission_request_hook`（`sa437_read_block.rs:169`）、`sa437_plan_mode_auto_prompts_cannot_approve`（`:57`）。

待派 swe（名額空出即派）：沿用 `SA-437-swe-20262796` worktree，併 main、修到通過；不放寬斷言。

**Done：** 已派 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-437-swe-20262986.md`。

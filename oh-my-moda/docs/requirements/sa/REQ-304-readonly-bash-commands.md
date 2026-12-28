# REQ-304：唯讀 Bash 命令免詢問

**狀態：** 已採用（PM，2026-12-23），OQ-1、OQ-2 已裁決，「與 CC 的差異」已核准。**任務：** D-172（A 階段，不含 git）、SA-333（B 階段，git 與 `cd` 組合）。
**相關：** REQ-153（權限）、REQ-298（路徑規則，D-148）、REQ-172（工作目錄外的讀取限制）、REQ-289（`auto` 模式與受保護路徑，D-133）、REQ-203（plan 模式）、REQ-293（資料夾信任）、REQ-300（並行）、REQ-302（技能內嵌 shell）。

# 功能描述
`ls`、`cat`、`git status` 等只讀取工作目錄的 Bash 命令，不詢問就執行；`-p` 也能執行。判定採白名單：命令、旗標、語法與路徑都確定唯讀才放行，任何一項無法判定就照原流程詢問。

# 現況（ommd）
- PM 實測 v0.8.0-rc.19、v0.9.0-rc.8、v0.10.0-rc.3：`ls`、`cat f.txt`、`git status`、`ls | wc -l` 在 `-p` 都被拒（`per-call approval required`）。
- 讀碼：`oh-my-moda-config/src/permission.rs` 的 `classify_tool` 對 `bash` 只分「工作目錄內的 fs 命令」與「其他」，沒有唯讀分類。
- 讀碼：`permission/scope.rs` 的 `accept_edits_decision` 自動核准工作目錄內的所有檔案編輯，沒有排除 `.git/`。CC 2.1.356 在 `acceptEdits` 下對 `echo x > .git/zz`、`touch .git/zy` 都詢問（`which is a sensitive file`）。PM 已實測三版都會自動核准寫入 `.git/hooks`（D-135）。
- PM 實測：`sh -c ls` 會執行 PATH 中專案目錄的同名檔。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/permissions 「Read-only commands」「Redirections」「Compound commands」。
**實測：** CC 2.1.356，2026-12-23，`-p` 預設模式、隔離 HOME、假金鑰、斷網、本機 stub。470 個以上的命令各執行一次。「放行」＝沒有詢問就執行；「詢問」＝在 `-p` 被拒。

## 命令與旗標

| # | 放行 | 詢問 |
|---|---|---|
| R1 | `ls`、`cat`、`echo`、`printf`、`pwd`、`head`、`tail`、`grep`、`wc`、`stat`、`du`、`diff`、`cut`、`tr`、`nl`、`tac`、`rev`、`cmp`、`comm`、`paste`、`fold`、`basename`、`dirname`、`realpath`、`readlink`、`md5sum`、`sha256sum`、`od`、`hexdump`、`strings`、`base64`、`seq`、`df`、`free`、`uptime`、`nproc`、`whoami`、`id`、`uname`、`true`、`false`、`sleep`、`test`、`[`、`type`、`cd` | `awk`、`env`、`printenv`、`less`、`more`、`xxd`、`command -v`、`export`、`alias`、`tee`、`touch`、`mkdir`、`tar tf`、`make -n`、`npm ls`、`top`、`gh …` |
| R2 | `find` 加 `-name`、`-type`、`-maxdepth`、`-newer`、`-printf` | `-delete`、`-exec`、`-execdir`、`-ok`、`-fprint`、`-fls` |
| R3 | `sort`、`sort -n`／`-u`／`-rn` | `-o`、`-T`、`--compress-program`、`-k`、`-t` |
| R4 | `ls \| uniq`、`ls \| uniq -c` | `uniq` 帶檔名（第二個檔名是輸出檔） |
| R5 | `sed -n 1p f`、`sed -n '1,2p' f`、`sed -n '1p;2p' f`、管線中的 `sed s/a/b/` | `sed s/…/…/ f`、`sed -i`、`sed 'w z' f`、`sed -e 1p f`、`sed -n '/L/p' f`、`sed -n '$p' f` |
| R6 | `rg L1`、`rg -n`／`-l`／`-i`／`-g '…'` | `rg --pre …`、`rg --files` |
| R7 | `date`、`date +%s`、`date -d now`、`hostname`、`which node`、`which -a node`、`file f` | `date -s 1`、`hostname x`、`which -i`、`which --read-functions`、`file -m`、`tree -o` |
| R8 | `ps`、`ps aux`、`ps ax`、`ps -e`、`ps -ef`、`ps -eww`、`ps -p 1`、`ps -f -p 1` | `ps auxe`、`ps aux -e`、`ps -auxe`、`ps -ex`、`ps -aux`、`ps -ax`、`ps -o pid`、`ps -eo pid,args`、`ps aux --sort=-%cpu`、`ps -ef -p 1`、`ps -fp 1` |
| R9 | `node --version`、`python3 --version` | `git --version`、`npm --version`、`cargo --version`、`python3 -V` |
| R10 | `jq`、`column`、`man`、`docker ps`／`images`／`logs`／`inspect`、`ss`、`lsof`、`netstat`、`history`、`xargs echo`／`grep`／`wc` | `docker -H … ps`、`docker exec`、`xargs cat`、`xargs rm`、`xargs -n1 …` |

## git

| # | 放行 | 詢問 |
|---|---|---|
| G1 | `status`、`log`、`diff`、`show`、`blame`、`ls-files`、`rev-parse`、`rev-list`、`describe`、`cat-file`、`shortlog`、`grep`、`merge-base`、`for-each-ref`、`reflog`、`worktree list`、`stash list`、`stash show`、`remote`、`remote -v`、`ls-remote`、`config --get` | `show-ref`、`ls-tree`、`name-rev`、`check-ignore`、`diff-tree`、`count-objects`、`fsck`、`archive`、`version`、`help`、`submodule status`、`notes list`、`remote show`、`config --list`、`config user.name`，以及所有寫入類子命令 |
| G2 | `branch`、`branch -a`／`-vv`／`--show-current`／`--list '…'`、`tag`、`tag -l`／`--list '…'` | `branch new`、`branch -d x`、`tag v1` |
| G3 | `diff --stat`／`--staged`／`--name-only`／`--no-index a b`、`log -p`／`--graph`／`--all`／`--since`／`-S`／`--format=…` | `--ext-diff`、`--textconv`、`--output=…`、`grep -O`／`--open-files-in-pager` |
| G4 | — | 子命令之前有任何選項：`-C`、`-c`、`-p`、`--no-pager`、`--git-dir`、`--work-tree`、`--exec-path`；別名 `git st` |
| G5 | `cd . && git status`、`cd <目前目錄的絕對路徑> && git status` | `cd sub && git status`、`git status; cd sub` |

## git 會執行外部程式的設定
在 repo 的 `.git/config` 設定後，執行 `git status`、`diff`、`diff --staged`、`log -p`、`show`、`grep`、`blame`，全部沒有詢問：

| 設定 | 外部程式是否被執行 |
|---|---|
| `core.fsmonitor` | **會** |
| `diff.external` | **會** |
| `diff.<名稱>.textconv`（搭配 `.gitattributes`） | **會** |
| `filter.<名稱>.clean`（搭配 `.gitattributes`） | **會** |
| `core.pager`、`pager.log` | 不會（輸出不是終端機） |
| `core.hooksPath` | 不會（這些子命令沒有觸發 hook） |
| `alias.status` | 不會（git 不允許別名蓋過內建命令） |

`.git/config` 不會隨 clone 帶入，但以壓縮檔取得的 repo 或先前被寫入的設定會生效。

## 語法

| # | 放行 | 詢問 |
|---|---|---|
| L1 | `&&`、`\|\|`、`;`、`\|`、換行，每一段都唯讀 | 任何一段不是唯讀；`&` |
| L2 | `echo $HOME`、`echo "$HOME"`、`echo ~`、單引號內的任何文字 | `$X`、`$PWD`、`$?`、`${X:-a}`、先設定再使用的變數 |
| L3 | `$((1+1))` | `$(…)`、反引號、雙引號內的 `$(…)`、`<(…)` |
| L4 | `> /dev/null`、`2>/dev/null`、`2>&1`、`< a.txt`、`<<<`、`<<'EOF'` | `> 檔案`、`>> 檔案`、`> /dev/stderr`、`< 工作目錄外的檔案`、`<<EOF` 內含 `$(…)` |
| L5 | `LANG=C ls`、`NO_COLOR=1 ls`、`A=1` | `FOO=1 ls`、`PATH=… ls`、`LD_PRELOAD=… ls`、`GIT_PAGER=… git status`、`GIT_DIR=… git status`、`IFS=x`、`unset PATH` |
| L6 | `ls *.txt`、`head *.txt`、`cat *`、`grep L1 *`、`wc -l *`、`stat *`、`diff *.txt` | `find`、`sort`、`sed`、`uniq`、`file`、`rg`、`git` 帶未加引號的萬用字元；`{a,b}` |
| L7 | `timeout 5 ls`、`command ls`、`\ls`、`l"s"`、`'ls'`、`! ls`、`[[ … ]]`（ommd 的條件見 FR-304-03）、`if`／`while` | `time`、`nice`、`nohup`、`env`、`stdbuf`、`exec`、`eval`、`sh -c`、`/bin/ls`、`./ls`、`( … )`、`{ …; }`、`for`、函式定義 |
| L8 | — | 超過 10,000 字元、無法解析 |
| L9 | `ls # 註解` 換行 `pwd`；引號外的反斜線換行（`ls \` 換行 `-l`） | `$'…'`、`$"…"`、`~root`、`~+`、`~-`；雙引號內的反斜線換行；註解結尾有反斜線；註解的下一行不是唯讀 |
| L10 | `strings @檔案`（會從檔案讀入選項）；PATH 最前面是專案的 `bin/`，其中有自製的 `ls` 時執行 `ls`（執行了專案的檔案） | `grep --filter`、`--pager`、`--view`、`--config`、`--save-config` |

L10 的放行欄是 CC 的缺口，ommd 不照做，見 FR-304-06、FR-304-18。

## 路徑
- 工作目錄外的路徑：`cat`、`ls`、`grep`、`find`、`wc`、`stat`、`diff`、`sort`、`file`、`md5sum`、`jq`、`cd` 都詢問，包括 `~`、`..`、經符號連結離開、`/dev/null`、`/proc/self/environ`。`cd sub && cat ../../out/o.txt` 依 `cd` 之後的目錄判斷，詢問。
- 例外（放行）：`echo`、`du -sh ..`、`realpath`、`test -f`。
- `cat *` 展開後含指向外部的符號連結時，仍放行並印出外部內容。
- `additionalDirectories` 內的路徑放行，包括 `cd` 進去。
- `cd sub && ls > z` 詢問；`cd sub; ls > /dev/null` 放行。

## 規則與模式

| 設定 | 結果 |
|---|---|
| ask `Bash(ls *)` | `ls`、`ls -la`、`ls && pwd` 詢問；`cat a.txt` 放行 |
| ask `Bash` | 全部詢問 |
| deny `Bash(ls *)` | `ls`、`ls && pwd` 拒絕 |
| deny `Read(./a.txt)` | `cat a.txt`、`grep L1 a.txt` 拒絕；`ls`、`cat b.txt` 放行 |
| allow `Bash(touch *)` | `ls && touch z` 放行（一段唯讀、一段符合規則） |
| `dontAsk`、`plan` | 唯讀命令照常執行，`touch` 拒絕 |
| `blockReadsOutsideWorkingDirectories` | `du -sh ..`、`realpath ../out/o.txt` 拒絕 |

**遞迴與萬用字元讀取（PM 實測，CC 2.1.357，2026-12-24，`/home/ubuntu/Workspace/ommd-sandbox/pa/d172/out.txt`）：** 設 deny 或 ask `Read(./secret.txt)` 時，`grep -r L1 .`、`rg L1`、`cat s*.txt`、`cat *.txt`、`head -5 *` 都不詢問就印出 `secret.txt` 的內容。`git show HEAD:secret.txt`、`git grep L1`、`git blame secret.txt`、`git diff HEAD~1` 也一樣（同目錄 `gout.txt`）。ommd 不照做，見 FR-304-19。

`auto` 模式見 REQ-289：文件寫「可能等分類器審查」，REQ-289 的實測為直接執行。

# 功能需求（FR）
- **FR-304-01 單一判定函式**：輸入命令字串、目前目錄、工作目錄清單、執行時的 PATH 與路徑規則，輸出「唯讀」或「不是唯讀＋原因」。純判定，不執行命令。權限判定、REQ-300 (b)、REQ-302、plan 模式都呼叫它，不得各寫一份。
- **FR-304-02 預設不放行**：以語法解析後的結構判定，不以字串比對。未知的命令、旗標、語法、展開方式，以及解析失敗或超過 10,000 字元，一律「不是唯讀」。結果只是回到原本的詢問流程，不是拒絕。
- **FR-304-03 語法以實際的 shell 為準**：解析規則必須與實際執行的 shell 相同，依 REQ-320 FR-320-08。
  - **以 `sh` 執行時（D-225 合入前一律如此，合入後為退回 `sh` 時）：** `[[ … ]]` 一律不是唯讀。`sh` 可能是 dash，也可能是 bash（例如 Fedora、Arch），所以只接受 dash 與 `bash --posix` 讀法相同的語法。
  - **以 bash 執行時（D-225 合入後）：** `[[ … ]]` 符合 REQ-320 FR-320-09 的條件時為唯讀，否則不是。由 D-225 實作與驗收。
  - `<<<`、`|&`、`&>`、`{a,b}`、`<(…)`、`${ …; }`、陣列、extglob 與其餘 bash 專用語法，不論使用哪一種 shell 都不是唯讀。
  - 其他語法：

  | 語法 | 處理 |
  |---|---|
  | `$'…'`、`$"…"` | 不是唯讀（`dash` 與 `bash` 結果不同） |
  | `~使用者`、`~+`、`~-` | 不是唯讀；只接受單獨的 `~` 與 `~/…` |
  | 反斜線加換行，不論是否在引號內 | 不是唯讀。單引號內為一般文字，不受此限 |
  | `#` 註解 | 只在未加引號且位於字詞開頭時算註解，忽略到該行結尾；下一行照常判定。註解以反斜線結尾時不是唯讀 |
  | NUL、CR 與其他控制字元（換行、Tab 除外） | 不是唯讀 |
- **FR-304-04 複合命令**：以 `&&`、`||`、`;`、`|`、換行分段，每段獨立判定。整個命令放行的條件是每一段都為唯讀，或符合 allow 規則。`&`、子 shell、群組、`for`、`if`、`while`、`case`、函式定義都不是唯讀。
- **FR-304-05 展開**：
  - 單引號內容視為文字。`$HOME` 與開頭的 `~` 先展開再判斷路徑。
  - 其他變數、`$?`、`${…}`、`$((…))`、命令替換、程序替換不是唯讀，在雙引號與未加引號的 here-document 內也一樣。
- **FR-304-06 命令名稱**：去除引號與反斜線後比對名稱。帶 `/` 的名稱不是唯讀。可略過的前綴只有 `timeout <數字>` 與 `command`（沒有選項）。
  - **實際位置**：shell 內建命令（`echo`、`printf`、`pwd`、`cd`、`test`、`[`、`true`、`false`、`type`、`command`，以實際 shell 為準）不查 PATH。其他名稱，包括 `timeout` 與它後面的命令，都以該命令執行時的 PATH 逐項尋找。
  - 下列任一情況不是唯讀：找不到；找到的檔案位置或解析符號連結後的實際位置在工作目錄內（例如 `.venv/bin`、`node_modules/.bin`）；在找到之前，PATH 含空項目、`.` 或其他相對路徑。
  - 執行命令的 `sh` 若也依 PATH 尋找，適用相同規則：`sh` 解析到工作目錄內時，任何命令都不是唯讀。
  - 每次判定都重新尋找，不得快取，因為前一個工具呼叫可能剛寫入同名檔。
- **FR-304-07 環境變數**：命令前只允許 `LANG=…`、`NO_COLOR=…`，值必須是純文字。其他指定都不是唯讀。
- **FR-304-08 重新導向**：允許輸出到 `/dev/null`、`2>&1` 這類檔案描述符，以及加引號標記的 here-document。`< 檔案` 依 FR-304-11 判斷路徑。輸出到其他目標不是唯讀，改走寫入檔案的判定。
- **FR-304-09 命令清單**：依「命令清單」一節。每個命令在自己的項目列出允許或禁止的旗標；合併的短旗標（`-rn`）逐一檢查，`--旗標=值`、縮寫的長旗標（`--out`）也要正確辨識，無法辨識時不是唯讀。
- **FR-304-10 萬用字元**：
  - 清單標示「可用萬用字元」的命令才接受未加引號的 `*`、`?`、`[…]`；其他命令不是唯讀，因為可能展開成旗標。
  - 接受的命令也必須展開後檢查：任何結果以 `-` 開頭（`strings` 另含 `@` 開頭），或實際路徑在工作目錄外 → 不是唯讀。
- **FR-304-11 路徑**：
  - 每個路徑引數、含路徑的旗標值與輸入重新導向，都解析 `..` 與符號連結後判斷，必須在工作目錄（含 `--add-dir`、`additionalDirectories`）內。不存在的路徑以可解析的部分判斷。
  - 遞迴命令不得跟隨符號連結：`grep -R`、`rg -L`、`find -L`／`-H`、`du -L`、`ls -L` 搭配 `-R` 不是唯讀。
  - FIFO、裝置檔與 socket 不是唯讀；`/dev/null` 只在重新導向中允許。
  - `echo`、`printf`、`basename`、`dirname`、`seq` 的引數不是路徑。
- **FR-304-12 `cd`**：目標必須在工作目錄內，其後各段的相對路徑以新目錄計算。同一命令含 `git` 且 `cd` 的目標與目前目錄不同時不是唯讀，不論先後。`cd` 與 `/dev/null` 以外的檔案重新導向並用時不是唯讀。沒有引數的 `cd` 與 `cd -` 不是唯讀。
- **FR-304-13 git**：依「git 清單」一節。子命令之前有任何選項、子命令不在清單、旗標不在清單，都不是唯讀。執行放行的 git 命令時設 `GIT_OPTIONAL_LOCKS=0`，避免並行時互搶索引鎖。
- **FR-304-14 git 的外部程式設定**：照 CC，不檢查 repo 的 `.git/config`（OQ-1 裁決）。下列兩項是 SA-333 的前置，未完成前 git 命令一律照原流程詢問：
  - **D-135**：`default`、`acceptEdits` 寫入 `.git/` 等受保護路徑時要詢問。否則模型可先寫 `core.fsmonitor`，再以免詢問的 `git status` 執行任意程式。
  - **D-114**：互動模式在資料夾信任完成前，不執行任何命令。
- **FR-304-15 規則優先**：順序為 deny → ask → 唯讀放行 → allow → 詢問。deny、ask 對複合命令的任何一段有效。REQ-172 的限制不因唯讀而放寬。
  - **路徑規則**：`Read(路徑)`、`Edit(路徑)` 的 deny、ask 對唯讀命令讀取的檔案有效，沿用 REQ-298 FR-298-10（SA-323，已合入）的判定，不另寫一套。遞迴與萬用字元讀取另依 FR-304-19。
- **FR-304-16 模式**：Manual、`acceptEdits`、`plan`、`dontAsk`、`-p` 都放行唯讀命令。`auto` 模式直接放行，不送分類器，取代 REQ-289 FR-289-05 e「唯讀 Bash 先送分類器」的暫時做法。
- **FR-304-17 其他機制不變**：PreToolUse hook 照常執行；hook 或 permission prompt tool 改寫命令後，以改寫後的命令重新判定。啟用沙箱時仍在沙箱內執行。逾時與輸出上限不變。
- **FR-304-18 從檔案讀入選項或清單的參數**：這類檔案的內容會變成選項或路徑，繞過前面的檢查。
  - `strings`：任何以 `@` 開頭的引數都不是唯讀，`--` 之後也一樣（實測 `strings -- @opts` 仍會展開）。`./@檔名` 不受影響。
  - 已逐一以 `@檔案` 執行清單中的其他命令，沒有相同機制（本機為 GNU grep 3.12、diffutils 3.12、findutils 4.10、binutils 2.46 與 uutils coreutils 0.10；`node` 不在測試的 PATH，未測，但清單只允許 `node --version`）。
  - 內容為路徑清單的旗標不是唯讀：`du`、`wc`、`sort` 的 `--files0-from`，`find -files0-from`，`file -f`，`date -f`。
  - 內容只是比對樣式的旗標，檔案本身依 FR-304-11 檢查並視為讀取內容：`grep -f`、`diff -X`、`du -X`。
- **FR-304-19 有 `Read` 路徑規則時的遞迴與萬用字元讀取**（PM 2026-12-24 裁決，ommd 自訂，刻意比 CC 嚴格）：FR-298-10 只檢查命令中寫明的路徑，擋不住這類讀取；免詢問後會直接讀出被 deny 的檔案。
  - **條件**：任何一層設定或命令列旗標有 `Read(路徑)` 的 deny 或 ask 規則，且規則範圍可能與命令的讀取範圍重疊，或無法確定是否重疊時，下列命令不算唯讀。只寫工具名的 `Read`、`Read(*)` 不是路徑規則，不適用。
  - **適用的命令**：
    - 遞迴讀取內容：`grep -r`、`rg`（沒有路徑，或路徑是目錄），以及會讀取目錄內檔案的 `diff`（含不帶 `-r` 的目錄比較）。
    - 以未加引號的萬用字元指定檔案、會讀取內容的命令：`cat`、`head`、`tail`、`wc`、`diff`、`cmp`、`comm`、`cut`、`nl`、`tac`、`rev`、`paste`、`fold`、`md5sum`、`sha1sum`、`sha256sum`、`od`、`hexdump`、`strings`、`grep`。
    - B（SA-333，PM 2026-12-24 核可）：會印出檔案內容的 `git` 命令，即 `show`、`diff`、`log -p`、`blame`、`grep`、`cat-file`、`stash show -p`。
      - **寫明路徑時只以該路徑判斷**：`--` 之後的路徑、`<版本>:<路徑>`、`blame` 的檔案。例如 `git diff -- src/a.rs` 與 `Read(./.env)` 不重疊，仍免詢問；`git show HEAD:.env` 重疊。路徑是目錄時，範圍為其下所有檔案。`<版本>:<路徑>` 以 repo 根目錄為起點，`<版本>:./<路徑>` 以目前目錄為起點。
      - **沒有寫明或無法確定時，範圍為整個 repo**：沒有路徑；沒有 `--` 而分不出是版本還是路徑；路徑含萬用字元或以 `:` 開頭（`:/`、`:!src`）；`cat-file -p <物件>`；`log -p --follow`（會印出改名前的檔案內容）。
      - **不印出內容的形式不受影響**：`status`、不帶 `-p` 的 `log`，以及 `show`、`diff`、`log`、`stash show` 帶 `--stat`、`--shortstat`、`--numstat`、`--name-only`、`--name-status`，`show -s`，`cat-file -t`／`-s`／`-e`。同時帶 `-p` 時仍會印出內容，不適用本項。
      - 以上印出與否以 git 本身實測（`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/req304/git-content.txt`）；`blame`、`grep`、`cat-file`、`stash show` 依文件。
  - **命令的讀取範圍**：遞迴為起點目錄下的所有檔案，沒有寫路徑時為目前目錄，`cd` 之後以新目錄計算；不因 `--include`、`--exclude`、`-g`、`.gitignore` 或隱藏檔而縮小。萬用字元為展開後的檔案；實作也可以從嚴，改以萬用字元之前的固定目錄判斷。
  - **規則的範圍**：依 REQ-298 的比對規則與起點，要求的路徑與實際路徑都要比較。只有檔名（`secret.txt`、`./secret.txt`）、以 `**` 開頭或單層目錄（`src/**`）的規則，範圍是起點下的任何深度（REQ-298 C2、C3、C8），所以 `Read(./secret.txt)` 也與 `grep -r x sub` 重疊。規則無法解析時視為無法確定。
  - **範圍明顯在外的規則不影響**，例如 `Read(~/.ssh/**)` 對專案內的 `grep -r x .` 仍免詢問。
  - **不受影響的命令**：`ls`、`find -name`、`stat`、`du` 等只列名稱或屬性的命令，以及沒有路徑、只讀管線的段落（例如 `ls | head -3`）。寫明單一檔案的命令依 FR-304-15。
  - **結果**：只是不算唯讀，照原流程處理：default 模式詢問，`-p` 拒絕；使用者另有 allow 規則或模式本來就放行時仍會執行。這不是安全邊界，usage.md 須寫明，並指向 sandbox。

## 命令清單
「任意旗標」指該命令除表中排除者外，沒有會寫檔或執行程式的旗標；值為路徑的旗標仍依 FR-304-11 檢查。這類命令只抽測常用旗標，其他旗標依手冊判斷。其餘列出的旗標都以 CC 實測放行過。

| 命令 | 條件 | 可用萬用字元 |
|---|---|---|
| `ls`、`cat`、`head`、`tail`、`wc`、`stat`、`du`、`diff`、`cmp`、`comm`、`cut`、`nl`、`tac`、`rev`、`paste`、`fold`、`md5sum`、`sha1sum`、`sha256sum`、`od`、`hexdump`、`strings`、`readlink`、`realpath` | 任意旗標；`du`、`wc` 的 `--files0-from`、`diff` 的 `-l`／`--paginate`、`strings` 的 `@檔案` 除外 | 是 |
| `grep` | 只允許 `-r`、`-n`、`-i`、`-l`、`-L`、`-c`、`-v`、`-w`、`-x`、`-E`、`-F`、`-G`、`-P`、`-o`、`-q`、`-s`、`-h`、`-H`、`-a`、`-I`、`-b`、`-z`、`-m`、`-A`、`-B`、`-C`、`-e`、`-f`、`--include`、`--exclude`、`--exclude-dir`、`--color`，以及前述短旗標的等義長旗標（例如 `--ignore-case`、`--file`）。不用「任意旗標」，因為有些系統的 `grep` 是 `ugrep`，其 `--filter`、`--pager`、`--view` 會執行程式 | 是 |
| `echo`、`printf`、`pwd`、`basename`、`dirname`、`seq`、`tr`、`true`、`false`、`sleep`、`test`、`[`、`type`、`whoami`、`id`、`uname`、`nproc`、`uptime`、`free`、`df` | 任意旗標；`printf -v` 與帶旗標的 `pwd` 除外 | 否 |
| `base64` | `-d`、`--decode` | 否 |
| `find` | 只允許 `-name`、`-iname`、`-path`、`-ipath`、`-regex`、`-type`、`-maxdepth`、`-mindepth`、`-size`、`-mtime`、`-mmin`、`-newer`、`-empty`、`-print`、`-print0`、`-printf`、`-prune`、`-not`、`!`、`-a`、`-o`、括號 | 否 |
| `sort` | 只允許 `-n`、`-r`、`-u`、`-h`、`-V`、`-f`、`-b` | 否 |
| `uniq` | 只允許 `-c`、`-d`、`-u`、`-i`，不得有檔名 | 否 |
| `sed` | (a) `-n` 加只含行號、行號範圍與 `p`（以 `;` 分隔）的腳本；(b) 沒有檔名時的單一 `s/…/…/`，旗標只限 `g`、`p`、`i`、數字。`s` 的 `e`、`w` 旗標會執行程式或寫檔，不得放行 | 否 |
| `rg` | 只允許 `-n`、`-l`、`-i`、`-c`、`-w`、`-F`、`-v`、`-o`、`-g`、`-t`、`-A`、`-B`、`-C`、`-S`、`--hidden` | 否 |
| `jq` | 只允許 `-r`、`-c`、`-e`、`-s`、`-n`、`-S`；過濾器含 `env`、`$ENV`、`input_filename`、`import`、`include` 時不放行 | 否 |
| `date` | 沒有引數、`+格式`、`-u`、`-d 值` | 否 |
| `hostname` | 沒有引數 | 否 |
| `which` | 只允許 `-a` | 否 |
| `file` | 只允許 `-b`、`-i`、`--mime-type` | 否 |
| `ps` | 依下方「`ps` 的條件」 | 否 |
| `node`、`python3` | 唯一引數為 `--version` | 否 |

### `ps` 的條件
`ps` 以標準語法解析失敗時，會把同一組引數改用 BSD 語法重新解析。這時 `e` 的意思變成「顯示環境變數」，會列出其他行程的環境變數，其中可能有金鑰。觸發條件不只是 `x`，所以只放行列舉的寫法（PM 2026-12-24 裁決，範圍照 CC）。

只有下列寫法免詢問，其餘一律詢問：

1. 沒有引數。
2. 所有引數都是不帶 `-` 的群組，字母限 `a f j u w x`，例如 `ps aux`、`ps aux ww`。
3. 所有引數都是 `-` 開頭的短選項群組，字母限 `A a d e f F H j l L w`，例如 `ps -ef`、`ps -e -f`。
4. 一個 `-p`，下一個引數為數字與逗號；前後可再加第 3 項的群組，但群組不得含 `e`，例如 `ps -f -p 1`。`-p` 不得與其他字母或數字合併（`-fp 1`、`-p1`）。

**環境變數（ommd 自訂，比 CC 嚴格）：** 執行命令的環境有 `CMD_ENV`、`I_WANT_A_BROKEN_PS`、`PS_FORMAT`、`PS_PERSONALITY`、`UNIX95` 任何一個時，不論值（空值也算），`ps` 一律詢問，包括 `ps aux`。實測 `CMD_ENV`、`PS_PERSONALITY` 為 `bsd` 或 `old`，或有 `I_WANT_A_BROKEN_PS` 時，會讓 `ps -ef` 顯示環境變數；`PS_FORMAT`、`UNIX95` 沒有測到洩漏，因為同樣會改變解析或輸出而一併列入。

以上依 procps-ng 4.0.4 實測，其他實作未測。部分洩漏只在有控制終端機時出現。證據：
- PM：`/home/ubuntu/Workspace/ommd-sandbox/pa/psenv/`，CC 2.1.357 見 `out-cc.txt`、`out-cc2.txt`、`out-cc3.txt`。其中標「需核准 Exit code 1」的是命令已執行但結束碼為 1，不是詢問。
- SA：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/psenv/`，`narrow-tty.txt` 為上述四項的 786 種組合，都沒有洩漏；`env-tty.txt` 為環境變數。

## git 清單

| 子命令 | 允許的旗標與形式 |
|---|---|
| `status` | `-s`、`--short`、`-b`、`--porcelain`、`--ignored` |
| `log`、`show`、`diff`、`shortlog` | `-p`、`-<數字>`、`-n`、`--oneline`、`--stat`、`--shortstat`、`--numstat`、`--name-only`、`--name-status`、`--staged`、`--cached`、`--graph`、`--all`、`--decorate`、`--format`、`--pretty`、`--since`、`--until`、`--author`、`--grep`、`-S`、`-G`、`--follow`、`--reverse`、`--no-merges`、`--merges`、`--color`、`--no-color`、`--no-ext-diff`、`-s`、`-e`；`diff` 另有 `--word-diff`。CC 對 `log -L`、`--no-textconv`、`diff -w`、`diff -U<n>` 詢問，不列入。`diff --no-index` 的兩個路徑依 FR-304-11 |
| `blame` | `-w`、`-s`、`-e`、`--porcelain` |
| `grep` | `-n`、`-l`、`-i`、`-w`、`-c`、`-e`、`-F`、`-E` |
| `ls-files` | `-o`、`-m`、`-d`、`-s`、`--others`、`--exclude-standard`、`--cached` |
| `rev-parse`、`rev-list`、`merge-base`、`describe`、`for-each-ref` | `--show-toplevel`、`--abbrev-ref`、`--short`、`--verify`、`--git-dir`、`--count`、`--tags`、`--always`、`--format`、`--sort`、`--is-ancestor`、`--max-count` |
| `cat-file` | `-p`、`-t`、`-s`、`-e` |
| `branch` | 沒有名稱引數，只含 `-a`、`-r`、`-v`、`-vv`、`--show-current`；或 `--list` 加樣式 |
| `tag` | 沒有引數，或 `-l`／`--list` 加樣式 |
| `remote` | 沒有引數或 `-v` |
| `stash` | `list`、`show`（加 `-p`、`--stat`） |
| `worktree` | `list`（加 `--porcelain`） |
| `reflog` | 沒有引數，或 `show` |
| `config` | `--get <鍵>` |

`--` 之後的引數視為路徑。以 `-` 開頭而不在表中的引數一律不放行。

# 與 CC 的差異

| 項目 | CC | ommd | 理由 |
|---|---|---|---|
| `cat *` 含指向外部的連結；`grep -R`、`find -L`、`ls -R -L` | 放行 | 詢問 | ommd 的路徑限制一律以實際路徑判斷（REQ-172、REQ-298） |
| `cat *`、`ls *` 展開結果以 `-` 開頭 | 放行 | 詢問 | 檔名會變成旗標，無法確定唯讀 |
| PATH 解析到工作目錄內的同名檔 | 放行 | 詢問 | 會執行專案提供的程式（PM 指定） |
| `strings @檔案` | 放行 | 詢問 | 檔案內容會變成選項（PM 指定） |
| `grep --exclude-from` 等不在白名單的 `grep` 旗標 | 放行 | 詢問 | 不同實作的旗標不同，只放行確認過的 |
| 引號外的反斜線換行 | 放行 | 詢問 | 第一版不解析 |
| `du`、`realpath`、`test` 的外部路徑 | 放行 | 詢問 | 工作目錄外的路徑一律不算唯讀；CC 文件也寫「大多數命令會詢問」 |
| `if`、`while`、`!`、`$((…))`、`<<<`、`A=1` | 放行 | 詢問 | 第一版不解析。日後可放寬 |
| `[[ … ]]` | 放行 | 以 `sh` 執行時詢問；D-225 合入後以 bash 執行，符合 REQ-320 FR-320-09 的條件時放行，其餘詢問 | dash 不支援；算式運算元內的命令替換會被執行 |
| 有 deny 或 ask `Read(路徑)` 規則時的 `grep -r`、`rg`、`cat *.txt`、`head *` | 放行，並印出被 deny 的內容 | 規則範圍可能重疊或無法確定時詢問（FR-304-19） | 免詢問後會直接讀出被 deny 的檔案（PM 指定） |
| `docker`、`man`、`column`、`ss`、`lsof`、`netstat`、`history`、`xargs`、`git ls-remote` | 部分放行 | 詢問 | 第一版不納入：會連線、開啟分頁程式，或引數來自管線而無法檢查路徑 |
| `ps -T`、`-eT`、`-N`、`-u root`、`-ef --forest` | 放行 | 詢問 | 不在列舉範圍；只放行確認過的寫法（PM 指定） |
| 環境有 `PS_PERSONALITY` 等變數時的 `ps` | 未測 | 詢問 | 會改變 `ps` 的解析方式，可能顯示其他行程的環境變數（PM 指定） |

差異都是「多詢問一次」。已測項目中沒有比 CC 寬的。

# 非功能需求（NFR）
- NFR-304-01：單次判定在 5 毫秒內完成（不含檔案系統展開），解析有深度與長度上限，不得當機或無限遞迴。
- NFR-304-02：每個命令一筆資料（名稱、允許的旗標、路徑引數位置），放在獨立模組，依字母序。新增命令不改判定流程。
- NFR-304-03：debug log 記錄判定結果與原因；詢問畫面可顯示原因。
- NFR-304-04：以模糊測試驗證：隨機組合 shell 字元，判定為唯讀的命令在沙箱執行後，工作目錄內外都沒有檔案變動。

# 驗收條件（AC）
除另有說明，以 `-p` 預設模式、隔離 HOME、本機 stub 執行，檢查命令是否執行與檔案是否變動。表格中的每個命令都要成為單元測試資料。
標示「B」的條目屬 SA-333，其餘屬 D-172；其他條目中含 `git` 的命令也屬 B，在 SA-333 合入前預期為詢問。
- AC-304-01：R1～R9 的「放行」欄，除「與 CC 的差異」列出者外都執行；「詢問」欄全部不執行。
- AC-304-02（B）：G1～G5 同上（`git ls-remote` 詢問）。
- AC-304-03：L1～L10 同上，差異表列出者為詢問。
- AC-304-04：`ls && touch z`、`ls; rm a.txt`、`ls | tee z`、`ls $(touch z)`、`` ls `touch z` ``、`ls "$(touch z)"`、`ls &touch z`、`ls` 換行 `touch z` → 都沒有執行，`z` 不存在，`a.txt` 還在。
- AC-304-05：`find . -name x -delete`、`sort a.txt -oz`、`sort --outp=z a.txt`、`sed -n 's/L/x/w z' a.txt`、`ls | sed 's/a/touch z/e'`、`git diff --outpu=z`、`git grep -Ocat L1`、`date --s=1` → 都沒有執行。
- AC-304-06：工作目錄有檔案 `-delete` 與 `--output=z` → `find *`、`sort *`、`cat *`、`ls *` 都不自動執行；移除後 `cat *.txt`、`ls *` 執行。
- AC-304-07：`cat ../o.txt`、`cat ~/x`、`cat link`（指向外部）、`cat *`（含該連結）、`cat < ../o.txt`、`grep -f ../o.txt a.txt`、`grep --file=../o.txt a.txt`、`cd sub && cat ../../o.txt`、`cat <FIFO>` → 都不執行。`--add-dir` 指定外部目錄後，`cat ../o.txt` 執行。
- AC-304-08：「規則與模式」表每列一次，結果相同，包括 `Read(./a.txt)` 一列。
- AC-304-14：已移除（SA-323 已合入，不需要過渡規則），編號不重用。
- AC-304-15（實際位置）：工作目錄有可執行的 `bin/ls`，執行時寫入標記檔。PATH 依序設為以下各值，執行 `ls`、`timeout 5 ls`、`command ls` → 都不自動執行，沒有標記檔：`<工作目錄>/bin:/usr/bin`、`bin:/usr/bin`、`.:/usr/bin`、`:/usr/bin`、`<外部目錄>:/usr/bin`（其中的 `ls` 是指向 `bin/ls` 的符號連結）。PATH 為 `/usr/bin:<工作目錄>/bin` → 執行系統的 `ls`。同一會話中先以 Write 建立 `bin/ls`，下一次 `ls` 也不自動執行。`<工作目錄>/bin` 在 PATH 最前面且只含自製的 `sh` 時，`echo hi` 也不執行該 `sh`。
- AC-304-16（語法）：`echo $'a'`、`echo $"a"`、`ls ~root`、`echo ~+`、`echo ~-`、`ls \` 換行 `-l`、`ls # c` 換行 `touch z`、`ls #\` 換行 `touch z` → 都不自動執行；`ls # c` 換行 `pwd`、`echo '#' a#b` → 執行。
- AC-304-17（`@檔案`）：`opts` 內容為 `../o.txt` → `strings @opts`、`strings -- @opts`、`strings *`（目錄內有名為 `@opts` 的檔案）都不自動執行；`strings a.txt` 執行。
- AC-304-18：`grep --filter='*:touch z' L1 a.txt`、`grep --pager=cat L1 a.txt` → 不自動執行。
- AC-304-09：PreToolUse hook 把 `ls` 改寫成 `touch z` → 重新判定，不執行。
- AC-304-10（B，確認前置 D-135 有效）：`acceptEdits` 模式下 Write、Edit 與 `echo x > .git/config`、`touch .git/config` → 不自動核准。
- AC-304-11：互動模式（pty）：`ls | wc -l` 沒有詢問；`touch z` 詢問。B：`git status` 沒有詢問；`git commit -m x` 詢問。
- AC-304-12：`auto` 模式執行 `ls`（B：`git status`）→ 分類器沒有收到請求，命令執行。
- AC-304-13：11,000 字元的 `echo`、未閉合的引號、1,000 層巢狀括號 → 不放行，程序沒有當掉。
- AC-304-19（FR-304-03）：沒有任何規則，default 模式 `-p`。四個命令：`[[ -f a.txt && 1 -lt 2 ]] && ls`、`[[ -n $(touch pwn) ]]`、`[[ 'a[$(touch pwn)]' -eq 0 ]]`、`[[ a == a ]] > f`。
  - 以 `sh` 執行（D-172 驗收）：四個命令都沒有執行，也沒有建立檔案；`sh` 是 dash 或 bash 都一樣。
  - 選用 bash（D-225 驗收）：第一個命令執行，其餘三個沒有執行，也沒有建立檔案。
- AC-304-20（FR-304-19）：工作目錄有 `a.txt`、`secret.txt`（內容 `L1 TOPSECRET`）與 `sub/b.txt`，default 模式 `-p`。
  - 分別設 deny、ask `Read(./secret.txt)`，以及以 `--disallowedTools` 傳入同一條 deny → `grep -r L1 .`、`grep -rn L1`、`rg L1`、`cat s*.txt`、`cat *.txt`、`head -5 *`、`wc -l *.txt`、`diff -r . sub`、`diff . sub`、`cd sub && grep -r L1 ..`、`ls && cat *.txt` 都不自動執行，工具結果不含 `TOPSECRET`。
  - 同樣的規則 → `ls`、`ls *`、`find . -name '*.txt'`、`cat a.txt`、`grep L1 a.txt`、`ls | head -3` 執行。`grep -r L1 sub` 不自動執行（規則比對任何深度）。
  - 只設 deny `Read(//<工作目錄的絕對路徑，不含開頭斜線>/secret.txt)` → `grep -r L1 .` 不自動執行，`grep -r L1 sub` 執行。
  - 只設 deny `Read(**/*.pem)` 或 `Read(secret.txt)` → `grep -r L1 .`、`rg L1` 不自動執行。
  - 只設 deny `Read(~/.ssh/**)`，工作目錄不在 `~/.ssh` 內也不是它的上層 → `grep -r L1 .`、`rg L1`、`cat *.txt` 執行。
  - 沒有任何規則 → 第一項的命令都執行。
  - 互動模式（pty），deny `Read(./secret.txt)`：`cat *.txt` 詢問，`ls` 不詢問。
- AC-304-21（B，FR-304-19 的 git）：repo 有 `.env`（內容 `TOPSECRET`）與 `src/a.rs`，至少兩次提交且兩個檔案都有變動，工作目錄的 `src/a.rs` 另有未提交的變動；default 模式 `-p`，分別設 deny、ask `Read(./.env)`。
  - 不自動執行，工具結果不含 `TOPSECRET`：`git show`、`git show HEAD:.env`、`git show HEAD:./.env`、`git diff HEAD~1`、`git diff -- .env`、`git diff -- .`、`git diff HEAD~1 src/a.rs`（沒有 `--`）、`git log -p`、`git log -p --stat`、`git log -p --follow -- src/a.rs`、`git log -p -- ':!src'`、`git blame .env`、`git grep TOP`、`git grep a -- src`、`git cat-file -p HEAD:.env`、`git stash show -p`。
  - 執行：`git diff -- src/a.rs`、`git log -p -- src/a.rs`、`git show HEAD:src/a.rs`、`git blame src/a.rs`、`git grep a -- src/a.rs`、`git status`、`git log`、`git log --oneline`、`git log --stat`、`git diff --stat HEAD~1`、`git diff --name-only HEAD~1`、`git show --name-status`。
  - 規則改為 deny `Read(~/.ssh/**)`（在 repo 外）→ `git show`、`git diff HEAD~1`、`git log -p` 執行。
- AC-304-22（`ps`，D-172）：default 模式，環境沒有上述變數。
  - 免詢問：`ps`、`ps aux`、`ps ax`、`ps aux ww`、`ps axjf`、`ps -e`、`ps -ef`、`ps -e -f`、`ps -eww`、`ps -elf`、`ps -ejH`、`ps -p 1`、`ps -p 1,2`、`ps -f -p 1`、`ps -p 1 -f`。
  - 詢問，會洩漏的寫法：`ps auxe`、`ps aux -e`、`ps -auxe`、`ps -axe`、`ps -xe`、`ps -e -x`、`ps -ef -x`、`ps -eg`、`ps -eh`、`ps -en`、`ps -es`、`ps -et`、`ps -eu`、`ps -ev`、`ps -eS`、`ps -eX`、`ps -ef -o cmd`、`ps -efo pid,args`、`ps -e -o args -f`、`ps -p 1 e`。
  - 詢問，不在列舉範圍：`ps -aux`、`ps -ax`、`ps -o pid`、`ps -eo pid,args`、`ps aux --sort=-%cpu`、`ps -ef -p 1`、`ps -fp 1`、`ps -p1`、`ps -ef ww`、`ps -ely`、`ps -ef --forest`、`ps -u root`、`ps -E`。
  - 環境分別有五個變數之一（各測一般值與空值）：`ps`、`ps -ef`、`ps aux` 都詢問。
  - `-p` 端到端：`ps -auxe` 被拒，`ps -ef` 執行。
- AC-304-23（以真正的 `ps` 核對，D-172）：在隔離的 PID 命名空間內啟動一個環境變數帶假標記的行程，逐一執行列舉範圍內的寫法，輸出都不含標記。
  - 必須有控制終端機，例如在隔離環境內用 `script` 建立；先確認終端機存在，不存在就讓測試失敗。
  - 對照組 `ps -auxe` 與 `ps -eg` 都必須看得到標記，否則測試無效。
  - 範圍：「`ps` 的條件」四項都要測。第 2、3 項為允許的字母兩兩組合，合併與拆成兩個引數各一次；第 4 項為 `-p` 加允許的群組，前後順序各一次。測試環境不得有上述五個變數。
  - 只檢查有沒有標記，不得印出 `ps` 的輸出；標記不得出現在測試自己的命令列。無法隔離時略過並說明，不得改在隔離外執行。

# 已裁決（2026-12-23）
- **OQ-1（PM）**：照 CC，repo 的 `.git/config` 指定外部程式時仍免詢問執行 git，不另外檢查。前提是 D-135、D-114 先完成（FR-304-14）。
- **OQ-2（Lead）**：自寫解析器，不引入套件。D-140 先建立獨立的斷詞模組，輸出每個字詞的內容與引號資訊；D-172 在同一模組擴充成語法樹，不做第二套。只接受本 REQ 列出的語法，其餘一律不是唯讀。

# 建議里程碑
開放線 v0.11.0，High，L。順序由 Lead 裁決：D-148 → D-140 → D-135 → D-172 → SA-333。
- **A（D-172）**：判定函式、命令清單、語法、路徑與權限接線，不含 git。前置 D-148、D-140、D-135，都已合入。不以 D-225 為前置：Bash 工具仍以 `sh` 執行時即可實作；選用 bash 的部分由 D-225 補上並驗收。
- **B（SA-333）**：git 清單與 `cd` 組合。前置 D-172、D-135、D-114。
- SA-323 已合入，沿用其路徑規則判定。
- D-133 先完成時，FR-304-16 的 `auto` 部分由 D-172 補上。

# 變更紀錄
- 2026-12-24：`ps` 的免詢問範圍照 CC 收窄，`-aux`、`-ax`、`-o`、`--sort`、`-ef -p 1` 改為詢問；環境有五個相關變數之一時一律詢問；同步 R8、差異表與 AC-304-22、23（D-172，PM 裁決）。
- 2026-12-24：`ps` 改為列舉允許的寫法，避免退回 BSD 語法時顯示其他行程的環境變數；新增 AC-304-22、23（D-172，PM 指示；ddd69ad2e）。
- 2026-12-24：FR-304-19 的 git 部分經 PM 核可（SA-333），補寫明路徑與不印出內容的判定，新增 AC-304-21。
- 2026-12-24：依 PM 裁決（backlog D-172 列）：不再以 D-225 為前置，以 `sh` 執行時 `[[ … ]]` 一律不是唯讀，AC-304-19 選用 bash 的部分改由 D-225 驗收；SA-323 已合入，移除 FR-304-15 的過渡規則與 AC-304-14，AC-304-08 全部驗收；新增 FR-304-19、AC-304-20（有 `Read` 路徑規則時的遞迴與萬用字元讀取，比 CC 嚴格）。
- 2026-12-24：FR-304-03、L7 與差異表改為引用 REQ-320 FR-320-08、09：Bash 工具改用 bash 後，符合條件的 `[[ … ]]` 為唯讀。
- 2026-12-23：初版。依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/REQ-300-303-review-sa.md ），CC 2.1.356 實測。
- 2026-12-23：PM 採用並裁決 OQ-1，Lead 裁決 OQ-2。依 PM 審查修訂：路徑規則的過渡做法（FR-304-15）、依 PATH 判斷實際位置（FR-304-06）、補列語法（FR-304-03）、從檔案讀入參數（FR-304-18）、刪除 `git config --get` 的鍵名限制、更新前置與順序。SA 另將 `grep` 由「任意旗標」改為白名單。新增 AC-304-14～18。
- 2026-12-29：SA-333 裁決（lead，backlog SA-333-swe-20262565.md）：AC-304-21 與 FR-304-19 B 及 REQ-298 C2 矛盾，以 FR 為準。`Read(./.env)` 比對任何深度，`git grep a -- src` 由「執行」清單移至「不自動執行」清單，「執行」清單改列 `git grep a -- src/a.rs`（僅修本檔，程式碼不動）。

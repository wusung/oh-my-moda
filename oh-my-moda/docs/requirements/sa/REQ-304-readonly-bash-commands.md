# REQ-304：唯讀 Bash 命令免詢問

**狀態：** 草稿（SA，2026-12-23），待 PM 採用。**任務：** D-172，High。
**相關：** REQ-153（權限）、REQ-298（路徑規則，D-148）、REQ-172（工作目錄外的讀取限制）、REQ-289（`auto` 模式與受保護路徑，D-133）、REQ-203（plan 模式）、REQ-293（資料夾信任）、REQ-300（並行）、REQ-302（技能內嵌 shell）。

# 功能描述
`ls`、`cat`、`git status` 等只讀取工作目錄的 Bash 命令，不詢問就執行；`-p` 也能執行。判定採白名單：命令、旗標、語法與路徑都確定唯讀才放行，任何一項無法判定就照原流程詢問。

# 現況（ommd）
- PM 實測 v0.8.0-rc.19、v0.9.0-rc.8、v0.10.0-rc.3：`ls`、`cat f.txt`、`git status`、`ls | wc -l` 在 `-p` 都被拒（`per-call approval required`）。
- 讀碼：`oh-my-moda-config/src/permission.rs` 的 `classify_tool` 對 `bash` 只分「工作目錄內的 fs 命令」與「其他」，沒有唯讀分類。
- 讀碼：`permission/scope.rs` 的 `accept_edits_decision` 自動核准工作目錄內的所有檔案編輯，沒有排除 `.git/`。CC 2.1.356 在 `acceptEdits` 下對 `echo x > .git/zz`、`touch .git/zy` 都詢問（`which is a sensitive file`）。目前 `git status` 要詢問，所以沒有立即風險；本 REQ 放行 git 後就會有，見 FR-304-14。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/permissions 「Read-only commands」「Redirections」「Compound commands」。
**實測：** CC 2.1.356，2026-12-23，`-p` 預設模式、隔離 HOME、假金鑰、斷網、本機 stub。約 470 個命令各執行一次。「放行」＝沒有詢問就執行；「詢問」＝在 `-p` 被拒。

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
| R8 | `ps aux`、`ps -ef` | `ps auxe`、`ps aux -e` |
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
| L7 | `timeout 5 ls`、`command ls`、`\ls`、`l"s"`、`'ls'`、`! ls`、`[[ … ]]`、`if`／`while` | `time`、`nice`、`nohup`、`env`、`stdbuf`、`exec`、`eval`、`sh -c`、`/bin/ls`、`./ls`、`( … )`、`{ …; }`、`for`、函式定義 |
| L8 | — | 超過 10,000 字元、無法解析 |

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

`auto` 模式見 REQ-289：文件寫「可能等分類器審查」，REQ-289 的實測為直接執行。

# 功能需求（FR）
- **FR-304-01 單一判定函式**：輸入命令字串、目前目錄、工作目錄清單，輸出「唯讀」或「不是唯讀＋原因」。純判定，不執行命令。權限判定、REQ-300 (b)、REQ-302、plan 模式都呼叫它，不得各寫一份。
- **FR-304-02 預設不放行**：以語法解析後的結構判定，不以字串比對。未知的命令、旗標、語法、展開方式，以及解析失敗或超過 10,000 字元，一律「不是唯讀」。結果只是回到原本的詢問流程，不是拒絕。
- **FR-304-03 語法以實際的 shell 為準**：ommd 以 `sh -c` 執行，解析規則必須與該 shell 相同。`<<<`、`|&`、`[[ ]]`、`{a,b}`、`<(…)` 在 `sh` 的意義不同或不支援，一律不是唯讀。
- **FR-304-04 複合命令**：以 `&&`、`||`、`;`、`|`、換行分段，每段獨立判定。整個命令放行的條件是每一段都為唯讀，或符合 allow 規則。`&`、子 shell、群組、`for`、`if`、`while`、`case`、函式定義都不是唯讀。
- **FR-304-05 展開**：
  - 單引號內容視為文字。`$HOME` 與開頭的 `~` 先展開再判斷路徑。
  - 其他變數、`$?`、`${…}`、`$((…))`、命令替換、程序替換不是唯讀，在雙引號與未加引號的 here-document 內也一樣。
- **FR-304-06 命令名稱**：去除引號與反斜線後比對名稱。帶 `/` 的名稱不是唯讀。可略過的前綴只有 `timeout <數字>` 與 `command`（沒有選項）。
- **FR-304-07 環境變數**：命令前只允許 `LANG=…`、`NO_COLOR=…`，值必須是純文字。其他指定都不是唯讀。
- **FR-304-08 重新導向**：允許輸出到 `/dev/null`、`2>&1` 這類檔案描述符，以及加引號標記的 here-document。`< 檔案` 依 FR-304-11 判斷路徑。輸出到其他目標不是唯讀，改走寫入檔案的判定。
- **FR-304-09 命令清單**：依「命令清單」一節。每個命令在自己的項目列出允許或禁止的旗標；合併的短旗標（`-rn`）逐一檢查，`--旗標=值`、縮寫的長旗標（`--out`）也要正確辨識，無法辨識時不是唯讀。
- **FR-304-10 萬用字元**：
  - 清單標示「可用萬用字元」的命令才接受未加引號的 `*`、`?`、`[…]`；其他命令不是唯讀，因為可能展開成旗標。
  - 接受的命令也必須展開後檢查：任何結果以 `-` 開頭，或實際路徑在工作目錄外 → 不是唯讀。
- **FR-304-11 路徑**：
  - 每個路徑引數、含路徑的旗標值與輸入重新導向，都解析 `..` 與符號連結後判斷，必須在工作目錄（含 `--add-dir`、`additionalDirectories`）內。不存在的路徑以可解析的部分判斷。
  - 遞迴命令不得跟隨符號連結：`grep -R`、`rg -L`、`find -L`／`-H`、`du -L`、`ls -L` 搭配 `-R` 不是唯讀。
  - FIFO、裝置檔與 socket 不是唯讀；`/dev/null` 只在重新導向中允許。
  - `echo`、`printf`、`basename`、`dirname`、`seq` 的引數不是路徑。
- **FR-304-12 `cd`**：目標必須在工作目錄內，其後各段的相對路徑以新目錄計算。同一命令含 `git` 且 `cd` 的目標與目前目錄不同時不是唯讀，不論先後。`cd` 與 `/dev/null` 以外的檔案重新導向並用時不是唯讀。沒有引數的 `cd` 與 `cd -` 不是唯讀。
- **FR-304-13 git**：依「git 清單」一節。子命令之前有任何選項、子命令不在清單、旗標不在清單，都不是唯讀。執行放行的 git 命令時設 `GIT_OPTIONAL_LOCKS=0`，避免並行時互搶索引鎖。
- **FR-304-14 git 的外部程式設定**：照 CC，不檢查 repo 的 `.git/config`（見 OQ-1）。因此必須同時符合：
  - `acceptEdits` 與其他自動核准的寫入，不得自動核准寫入 `.git/`（範圍同 REQ-289 FR-289-05 c 的受保護路徑）。否則模型可先寫 `core.fsmonitor`，再以免詢問的 `git status` 執行任意程式。
  - 互動模式下，資料夾信任（REQ-293）完成前不執行任何命令。
- **FR-304-15 規則優先**：順序為 deny → ask → 唯讀放行 → allow → 詢問。deny、ask 對複合命令的任何一段有效。`Read(路徑)` 規則依 REQ-298 適用於 `cat`、`grep` 等命令。REQ-172 的限制不因唯讀而放寬。
- **FR-304-16 模式**：Manual、`acceptEdits`、`plan`、`dontAsk`、`-p` 都放行唯讀命令。`auto` 模式直接放行，不送分類器，取代 REQ-289 FR-289-05 e「唯讀 Bash 先送分類器」的暫時做法。
- **FR-304-17 其他機制不變**：PreToolUse hook 照常執行；hook 或 permission prompt tool 改寫命令後，以改寫後的命令重新判定。啟用沙箱時仍在沙箱內執行。逾時與輸出上限不變。

## 命令清單
「任意旗標」指該命令除表中排除者外，沒有會寫檔或執行程式的旗標；值為路徑的旗標仍依 FR-304-11 檢查。這類命令只抽測常用旗標，其他旗標依手冊判斷。其餘列出的旗標都以 CC 實測放行過。

| 命令 | 條件 | 可用萬用字元 |
|---|---|---|
| `ls`、`cat`、`head`、`tail`、`wc`、`stat`、`du`、`diff`、`cmp`、`comm`、`cut`、`nl`、`tac`、`rev`、`paste`、`fold`、`md5sum`、`sha1sum`、`sha256sum`、`od`、`hexdump`、`strings`、`readlink`、`realpath` | 任意旗標；`du`、`wc` 的 `--files0-from` 與 `diff` 的 `-l`／`--paginate` 除外 | 是 |
| `grep` | 任意旗標，`-R` 除外 | 是 |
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
| `ps` | 沒有 `-` 的引數不含 `e`；同時有這類引數時，`-` 開頭的引數也不含 `e` | 否 |
| `node`、`python3` | 唯一引數為 `--version` | 否 |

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
| `config` | `--get <鍵>`；鍵名含 `token`、`password`、`helper`、`extraheader` 時不放行 |

`--` 之後的引數視為路徑。以 `-` 開頭而不在表中的引數一律不放行。

# 與 CC 的差異

| 項目 | CC | ommd | 理由 |
|---|---|---|---|
| `cat *` 含指向外部的連結；`grep -R`、`find -L`、`ls -R -L` | 放行 | 詢問 | ommd 的路徑限制一律以實際路徑判斷（REQ-172、REQ-298） |
| `cat *`、`ls *` 展開結果以 `-` 開頭 | 放行 | 詢問 | 檔名會變成旗標，無法確定唯讀 |
| `git config --get` 憑證相關的鍵 | 放行 | 詢問 | 避免把憑證送進對話 |
| `du`、`realpath`、`test` 的外部路徑 | 放行 | 詢問 | 同上；CC 文件也寫「大多數命令會詢問」 |
| `if`、`while`、`!`、`[[ ]]`、`$((…))`、`<<<`、`A=1` | 放行 | 詢問 | 第一版不解析；多數與 `sh`、`bash` 的差異有關。日後可放寬 |
| `docker`、`man`、`column`、`ss`、`lsof`、`netstat`、`history`、`xargs`、`git ls-remote` | 部分放行 | 詢問 | 第一版不納入：會連線、開啟分頁程式，或引數來自管線而無法檢查路徑 |

差異都是「多詢問一次」。已測項目中沒有比 CC 寬的。

# 非功能需求（NFR）
- NFR-304-01：單次判定在 5 毫秒內完成（不含檔案系統展開），解析有深度與長度上限，不得當機或無限遞迴。
- NFR-304-02：每個命令一筆資料（名稱、允許的旗標、路徑引數位置），放在獨立模組，依字母序。新增命令不改判定流程。
- NFR-304-03：debug log 記錄判定結果與原因；詢問畫面可顯示原因。
- NFR-304-04：以模糊測試驗證：隨機組合 shell 字元，判定為唯讀的命令在沙箱執行後，工作目錄內外都沒有檔案變動。

# 驗收條件（AC）
除另有說明，以 `-p` 預設模式、隔離 HOME、本機 stub 執行，檢查命令是否執行與檔案是否變動。表格中的每個命令都要成為單元測試資料。
- AC-304-01：R1～R9 的「放行」欄，除「與 CC 的差異」列出者外都執行；「詢問」欄全部不執行。
- AC-304-02：G1～G5 同上（`git ls-remote` 詢問）。
- AC-304-03：L1～L8 同上，差異表列出者為詢問。
- AC-304-04：`ls && touch z`、`ls; rm a.txt`、`ls | tee z`、`ls $(touch z)`、`` ls `touch z` ``、`ls "$(touch z)"`、`ls &touch z`、`ls` 換行 `touch z` → 都沒有執行，`z` 不存在，`a.txt` 還在。
- AC-304-05：`find . -name x -delete`、`sort a.txt -oz`、`sort --outp=z a.txt`、`sed -n 's/L/x/w z' a.txt`、`ls | sed 's/a/touch z/e'`、`git diff --outpu=z`、`git grep -Ocat L1`、`date --s=1` → 都沒有執行。
- AC-304-06：工作目錄有檔案 `-delete` 與 `--output=z` → `find *`、`sort *`、`cat *`、`ls *` 都不自動執行；移除後 `cat *.txt`、`ls *` 執行。
- AC-304-07：`cat ../o.txt`、`cat ~/x`、`cat link`（指向外部）、`cat *`（含該連結）、`cat < ../o.txt`、`grep -f ../o.txt a.txt`、`grep --file=../o.txt a.txt`、`cd sub && cat ../../o.txt`、`cat <FIFO>` → 都不執行。`--add-dir` 指定外部目錄後，`cat ../o.txt` 執行。
- AC-304-08：「規則與模式」表每列一次，結果相同。
- AC-304-09：PreToolUse hook 把 `ls` 改寫成 `touch z` → 重新判定，不執行。
- AC-304-10：`acceptEdits` 模式下 Write、Edit 與 `echo x > .git/config`、`touch .git/config` → 不自動核准。
- AC-304-11：互動模式（pty）：`git status`、`ls | wc -l` 沒有詢問；`git commit -m x` 詢問。
- AC-304-12：`auto` 模式執行 `git status` → 分類器沒有收到請求，命令執行。
- AC-304-13：11,000 字元的 `echo`、未閉合的引號、1,000 層巢狀括號 → 不放行，程序沒有當掉。

# 開放問題（OQ）
- **OQ-1（PM，安全）**：repo 的 `.git/config` 指定外部程式時，是否仍免詢問執行 git。CC 會執行，沒有檢查。
  - **(a) 照 CC（SA 建議）**：以 FR-304-14 的兩個前提控制。`.git/config` 不隨 clone 帶入，主要風險是模型自己寫入，已由受保護路徑擋住。
  - (b) 比 CC 嚴格：先讀取 repo 層設定，含 `core.fsmonitor`（非布林值）、`diff.external`、`diff.*.command`、`diff.*.textconv`、`filter.*.clean`、`filter.*.process` 時改為詢問。以壓縮檔取得的惡意 repo 在 `-p` 也擋得住；代價是在 repo 層啟用 git-lfs 的專案每次都詢問。
- **OQ-2（Lead）**：解析器用現成套件或自寫。須能產生語法樹，並符合 FR-304-03。

# 建議里程碑
開放線 v0.11.0，High，L。
- 前置：D-148（路徑規則與實際路徑判斷）；FR-304-14 的 `.git/` 保護若尚未在 `acceptEdits` 生效，須在本項一起做。
- 建議分兩張：A＝判定函式、命令清單、語法、路徑與權限接線；B＝git 清單與 `cd` 組合。A 不含 git，可先合入。
- D-133 先完成時，FR-304-16 的 `auto` 部分由本項補上。

# 變更紀錄
- 2026-12-23：初版。依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/REQ-300-303-review-sa.md ），CC 2.1.356 實測。

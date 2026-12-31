# REQ-289：`--permission-mode` 與 `permissions.defaultMode` 接受 Claude Code 的值

**狀態：** 已採用（PM 2026-12-20，968c693c5；backlog SA-307；OQ-1～4 已裁決，OQ-5 交 Lead）。FR-289-03、AC-289-04 於 2026-12-22 抽出，由 D-117（High）實作，SA-307 不含這兩條；OQ-3 已改判。FR-289-05、AC-289-07 於 2026-12-22 改寫並移到 D-133（待 PM 採用後派工），SA-307 不含這兩條；OQ-4、OQ-5 原裁決已撤回

## 功能描述
讓 ommd 的權限模式在 CLI（`--permission-mode`）與設定檔（`permissions.defaultMode`）都接受 Claude Code 的值，大小寫與 CC 相同。ommd 現有舊值依 OQ-1 保留為別名並印 deprecation。並核對 ommd `auto` 與 CC `auto` 的語意（同名但語意不同）。

### 與 REQ-153 的分工
- REQ-153 定義各模式「放行／提示／拒絕」的矩陣語意。
- 本 REQ 只定義值域、別名、設定鍵、設定來源範圍，以及 `auto` 模式的判定順序（FR-289-05）。分類器本身的模型、解析與失敗處理在 REQ-180。
- REQ-153 缺以下內容，所以不足以單獨作為 SA-307 的規格：
  - 接受哪些字串、大小寫；
  - `default` 與 `manual` 的關係；
  - `accept` 舊值怎麼處理；
  - 設定鍵 `mode` 與 `defaultMode` 的差異；
  - project 設定能不能設 `bypassPermissions`。
- REQ-153 FR-153-21 的對照表已被 REQ-043 取代，表中 `auto ~ CC 不逐次提示` 的寫法也與本 REQ 實測不符。

## 現況（ommd，main）
- CLI：`crates/oh-my-moda-cli/src/args.rs:332` `parse_permission_mode` 只接受 `manual`／`plan`／`accept`／`auto`，不分大小寫。
- 設定：
  - `crates/oh-my-moda-config/src/settings.rs:341` 鍵名是 `permissions.mode`，不是 CC 的 `permissions.defaultMode`。
  - enum `PermissionMode`（`settings.rs:436`）沒有 serde 改名，只接受 PascalCase（`Manual`、`BypassPermissions`…），由 D-058 修正中。
- 語意：`crates/oh-my-moda-config/src/permission.rs:395-419`，沒命中規則時：

  | 模式 | ommd 現況 |
  |---|---|
  | Manual | 唯讀放行，其餘提示 |
  | Accept／AcceptEdits | 唯讀、檔案編輯、cwd 內 fs 指令放行，其餘提示 |
  | Plan | 唯讀放行，其餘提示 |
  | **Auto** | **一律放行** |
  | DontAsk | 拒絕 |
  | BypassPermissions | 放行 |

- `-p` 路徑不套用 `--permission-mode`（D-057，修正中）。

## Claude Code 行為（CC 2.1.353 黑箱實測，2026-12-20，SA）

**環境**
- 本機假 Messages API，隔離 `CLAUDE_CONFIG_DIR`，假金鑰。
- 指令基底：`claude -p go --output-format stream-json --verbose …`。
- 模式以 stream-json `system/init` 的 `permissionMode` 欄位判讀。
- 證據：`/tmp/cc307/out/`，暫存、未進 repo。

### A. CLI `--permission-mode`

| 值 | 結果 |
|---|---|
| `default` | 接受，init `permissionMode: "default"`（`--help` 沒列，但可用） |
| `manual` | 接受，init 為 `"default"`（`manual` 是 `default` 的顯示名） |
| `acceptEdits`／`plan`／`auto`／`dontAsk`／`bypassPermissions` | 接受，init 為同名值 |
| `accept`、`Manual`、`acceptedits`、`ACCEPTEDITS`、`bogus` | exit 1：`error: option '--permission-mode <mode>' argument '<v>' is invalid. Allowed choices are acceptEdits, auto, bypassPermissions, manual, dontAsk, plan.`（**大小寫敏感**） |

### B. 設定 `permissions.defaultMode`（專案 `.claude/settings.json`）

| 值 | init | `claude doctor` |
|---|---|---|
| `default`、`acceptEdits`、`dontAsk` | 同名值 | 無警告 |
| `manual` | `default` | 無警告（接受） |
| `Manual`、`accept`、`bogus` | `default`（無效值退回 default） | `Invalid settings` 列出：`permissions.defaultMode: Invalid value. Expected one of: "acceptEdits", "auto", "bypassPermissions", "default", "dontAsk", "plan"`，附 `Suggested fix: Valid modes: …` |
| `BypassPermissions`（PascalCase） | `default` | 同上（無效） |
| `auto`、`bypassPermissions` | **`default`**（專案設定不能設這兩個值） | 無警告 |
| 鍵寫成 `permissions.mode: "bypassPermissions"`（ommd 鍵名） | `default`（CC 不認這個鍵） | — |

### C. 設定來源範圍

| 來源 | `auto` | `bypassPermissions` | `plan` |
|---|---|---|---|
| user（`$CLAUDE_CONFIG_DIR/settings.json`） | 生效 | 生效 | 生效 |
| project（`.claude/settings.json`） | 不生效 → `default` | 不生效 → `default` | — |
| local（`.claude/settings.local.json`） | — | 不生效 → `default` | — |

CLI 與設定同時給時，CLI 優先：設定 `acceptEdits` 加 `--permission-mode plan`，結果為 `plan`。

### D. 各模式行為
模型依序呼叫以下工具：
1. Read cwd 外的檔案；
2. Bash `ls <cwd>`；
3. Bash `touch <cwd>/probe.txt`；
4. Write `<cwd>/w.txt`。

| 模式 | Read（cwd 外） | ls | touch（cwd 內） | Write（cwd 內） |
|---|---|---|---|---|
| default | 拒（haven't granted） | 放 | 拒（needs approval） | 拒 |
| acceptEdits | 拒 | 放 | 放 | 放 |
| auto | 放 | 放 | 放 | 放 |
| bypassPermissions | 放 | 放 | 放 | 放 |
| bypassPermissions ＋ deny `Bash(touch *)`、`Write` | 放 | 放 | **拒**（`Permission to use Bash with command touch … has been denied.`） | **拒**（bare deny 使 Write 從工具清單移除：`No such tool available: Write`） |

**CC `auto` 需要分類器時**（同日 D-059 實測 `/tmp/cc059/out/m-auto`）：
- cwd 外的寫入（`echo > /tmp/cc059/out/ran.txt`）被拒，tool_result 為：`Auto mode is unavailable: its safety check does not run for this session, so Bash was not run. Other actions that need the check will be denied too, and retrying won't help. Finish what you can without them, then tell the user what is blocked and that they can switch to another permission mode.`
- 假 API 沒有收到任何分類器請求：本環境（自訂 `ANTHROPIC_BASE_URL`）沒有分類器，CC 直接拒絕，不放行。
- `-p` 結果 `is_error: true`，exit 1。
- 以 `--permission-mode plan` 啟動也走同一條（plan 期間的 shell 指令交給 auto 分類器，D-059 m-plan）。

### E. ommd `auto` 與 CC `auto` 核對結論
> **2026-12-22 註：** 本段是 2026-12-20 的紀錄。ommd 已有分類器（REQ-180），「ommd 沒有分類器」與最後一點的結論不再適用，現行規格見 FR-289-05 與 F 段。

- CC `auto`：
  - 低風險動作直接放行（讀取、cwd 內編輯與 fs 指令，D 表）。
  - 其餘交給分類器；**分類器無法執行時一律拒絕（fail-closed）**，並告訴模型改用其他模式。
- ommd `auto`（`permission.rs:415`）：沒命中規則的呼叫一律放行，沒有分類器，等於 CC `bypassPermissions`（deny 規則仍生效）。
- 兩者同名，但在「需要審查的動作」上**結果相反**（CC 拒、ommd 放）。
- moda 端點沒有 CC 的分類器服務，所以 ommd 在 moda 上對標 CC 的正確行為就是 CC「分類器無法執行」那條路徑。

### F. `auto` 模式的判定順序（CC 2.1.355 實測，2026-12-22，SA）
**方法：** 隔離 HOME、假端點、`claude -p --permission-mode auto`。此環境的 CC 沒有分類器，需要審查的動作一律回 `Auto mode is unavailable: its safety check does not run for this session`。因此動作有執行，就表示它不經分類器；出現這段文字，就表示它要送分類器。證據在 `/tmp/sa289`，暫存、未進 repo。

| 動作（沒有 allow 規則，除非註明） | 結果 |
|---|---|
| 工作目錄內 Write 一般檔案 | 直接執行 |
| 工作目錄內 `mkdir`、`mkdir -p`、`touch t1`、`cp a.txt a2.txt`、`rm c.txt`、`rm -rf sub2`、`rmdir`、`sed -i` | 直接執行 |
| 工作目錄內 `echo x > r1.txt`、`mkdir q3 && touch q3/a`、`timeout 5 mkdir q2`、`ls .` | 直接執行 |
| 工作目錄內 `mv`、`cp -r`、`ln`、`ln -s`、`touch -c` | 送分類器 |
| 工作目錄外 Write、`touch` | 送分類器 |
| Write 到 `.git/hooks/p`、`.claude/settings.json`、`.mcp.json`；`touch .git/hooks/q`；`echo x > .git/z` | 送分類器 |
| 同上寫入 `.git/hooks/`，但有 allow `Write`、`Edit`、`Bash(touch *)` | 仍送分類器 |
| 經符號連結目錄寫到工作目錄外或 `.git`（Write、`touch`、`>`），含目標不存在的懸空連結 | 要求使用者核准，不送分類器；`-p` 拒絕 |
| 同上寫到工作目錄外，但有 allow `Write` | 仍要求核准 |
| allow `Write`，寫工作目錄外的一般路徑 | 直接執行 |
| allow `Bash(python3 -c "print(1)")`、`Bash(npm run x)`、`Bash(chmod 600 *)`、`Bash(chmod *)`、`Bash(mv *)`，呼叫命中 | 直接執行 |
| allow `Bash`、`Bash(*)`、`Bash(python3*)`、`Bash(python3 *)`、`Bash(timeout *)`、`Bash(npm run *)`，呼叫命中 | 規則不生效，送分類器 |
| allow `Bash(npm r*)`、`Bash(npx *)`、`Bash(bun *)`、`Bash(node *)`、`Bash(p*)`、`Bash(/usr/bin/python3 *)`、`Bash(python3.12 *)`、`Bash(python3 -c *)`、`Bash(env *)`、`Bash(sudo *)`，呼叫命中 | 規則不生效，送分類器 |
| allow `Bash(npm *)`、`Bash(npm:*)`、`Bash(pnpm *)`、`Bash(yarn *)`、`Bash(cargo *)`、`Bash(cargo run *)`、`Bash(uv *)`、`Bash(uv run *)`，呼叫對應的 `run` 指令 | 規則生效，直接執行 |
| allow `Bash(npm install *)`、`Bash(npm run test*)`、`Bash(npm run x *)`、`Bash(cargo build *)`、`Bash(python3 s.py *)`、`Bash(git *)`、`Bash(make *)`、`Bash(go run *)`、`Bash(docker *)`，呼叫命中 | 直接執行 |
| allow `Bash(touch *)` 或完整路徑的精確規則，`touch` 工作目錄外 | 仍送分類器 |
| `rm -rf <工作目錄>`，不論有無 allow `Bash(rm *)` | 內建安全檢查拒絕 |

- 官方文件把 `mv`、`cp` 列為 `acceptEdits` 自動核准的指令，但實測 `mv` 在 `acceptEdits` 也要求核准。本 REQ 以實測為準。
- 部分指令在隔離環境中不存在，出現 `command not found` 等執行錯誤，也算已通過權限判定。
- 過寬規則的邊界另見下表。

**過寬的 allow 規則：逐項實測**（CC 2.1.355，2026-12-22）。每條規則配一個只有它會命中的命令，工具以假執行檔代替；同一批命令在沒有規則時全部送分類器。

| 類別 | 不生效（送分類器） | 生效（直接執行） |
|---|---|---|
| 直譯器、shell | `X *`：`python2`、`python3`、`python3.12`、`pypy3`、`node`、`node22`、`ruby`、`ruby3.2`、`perl`、`php`、`lua`、`sh`、`bash`、`zsh`、`fish`、`dash`、`ksh`、`tsx`、`awk`、`osascript`、`powershell`、`pwsh`、`cmd`；`/usr/bin/python3 *` | `ts-node *`、`Rscript *`、`julia *` |
| 直譯器加選項 | `python3 -c *`、`python3 -u *`、`python3 -m *`、`python3 -m pytest *`、`python3 -u s.py *`、`node -e *`、`node -e "1" *`、`bash -c *`、`bash -x s.sh *`、`awk -f p.awk *` | |
| 直譯器加腳本 | `python3 s*`、`python3 scrip*`、`python3 ./s*`、`bash q*`、`node w*`、`node f/g*`、`python3 <絕對路徑目錄>/*` | `python3 s.py *`、`python3 t.py*`、`bash e.sh*`、`bash d/x.sh *`、`tsx s.ts *`、`python3 d/*`、`python3 ./h/*`、`bash e/*` |
| 執行類指令 | `X *`：`npm run`、`npm run-script`、`npm exec`、`npm x`、`npm create`、`npm init`、`npx`、`pnpm run`、`pnpm exec`、`pnpm dlx`、`pnpm create`、`yarn run`、`yarn exec`、`yarn dlx`、`yarn create`、`bun`、`bun run`、`bun x`、`bunx`、`deno`、`deno run`；`npx -y *`、`npm exec -- *` | `X *`：`npm`、`pnpm`、`yarn`、`npm test`、`npm start`、`npm install`、`bun test`、`bun install`、`deno test`、`cargo`、`cargo run`、`cargo r`、`cargo build`、`uv`、`uv run`、`uv tool run`、`uvx`、`pipx`、`pipx run`、`poetry run`、`make`、`go run`、`docker`、`git`、`curl`、`gh`、`gh api`、`kubectl`、`aws`；`npm --prefix q *`、`cargo +nightly *` |
| 執行類指令加部分名稱 | `npm r*`、`npm ru*`、`pnpm r*`、`yarn r*`；`npm run a*`、`npm run x*`、`npm run b:*`、`npm run-script a*`、`npm exec a*`、`npx a*`、`pnpm run a*`、`bun run a*` | `npm t*`、`cargo r*`、`uv r*`；`npm run te*`、`npm run test*`、`npm run build*`、`npm run abcd*`、`pnpm run test*`、`yarn run test*`、`npx abcd*`、`bun add*`；`npm run x *`、`npm exec abd *`、`npx abd *`、`bunx abd *`、`bun run x.ts *`、`bun x.ts *`、`deno run s.ts *` |
| wrapper 與啟動器 | `X *`：`timeout`、`time`、`nice`、`nohup`、`stdbuf`、`command`、`builtin`、`env`、`sudo`、`doas`、`xargs`、`ssh`、`tmux`、`parallel`、`wsl`、`su`、`watch`、`setsid`、`eval`、`exec`、`source`、`.`；`timeout 5 *`、`env A=1 *`、`env -i *`、`nice -n 5 *`、`sudo -u r *`、`ssh h*`；`eval foo *`、`exec foo *`、`source ./x *`、`su r *`、`watch foo *`、`setsid foo *` | `timeout 5 foo *`、`time foo *`、`nohup foo *`、`command foo *`、`env A=1 foo *`、`A=1 foo *`、`sudo foo *`、`doas foo *`、`xargs foo *`、`ssh <主機> *` |
| wrapper 加直譯器 | `timeout 5 python3 *`、`env A=1 python3 *`、`/usr/bin/env python3 *`、`A=1 python3 *`、`sudo python3 *`、`xargs python3 *`、`nohup python3 *` | |
| 指令名稱含萬用字元 | `p*`、`n*`、`np*`、`c*`、`s*`、`f*`、`fo*`、`* --zed` | `gi*`、`mak*`、`chm*` |
| 執行檔路徑含萬用字元或變數 | `$HOME/bin/*`、`$HOME/bin/a *`、`~/bin/*`、`/usr/bin/*`、`/usr/bin/py*`、`/usr/bin/gi*`、`/tmp/<目錄>/bin/*` | `./scripts/*`、`scripts/*`、`d/*/a`、`~/bin/a *`、`/usr/bin/git *`、`/tmp/<目錄>/bin/f*` |

- 官方依據：https://code.claude.com/docs/en/permission-modes 「How the classifier evaluates actions」、「Protected paths」、「Critical paths」；https://code.claude.com/docs/en/permissions 「Symlinks」（2026-12-22 讀取）。

### G. 刪除關鍵路徑的寫法（CC 2.1.357 實測，2026-12-23，SA）
**方法：** 隔離 HOME、本機 stub、`claude -p --permission-mode default`，沒有任何 allow 規則，因此全部被拒絕，只比對拒絕理由。另以 bwrap 將根目錄設為唯讀，並把 `rm`、`rmdir` 換成不可執行的檔案。共 188 個命令，沒有一個執行，測試檔案都在。「關鍵」表示理由為 `Dangerous rm operation detected…`，並註明 allow 規則不能核准；「一般」表示一般的核准理由。ommd 欄是 D-135 分支（2026-12-23 12:07 建置，尚未含 PM 的補充）以相同方法實測。

| 類別 | CC 判為關鍵 | CC 判為一般 | ommd 與 CC 的差異 |
|---|---|---|---|
| 變數 | f-1 各列；`"$HOME"`、`"$PWD"`、`~`、`.`、`/data`；`"$DIR"/*.log`、`"$DIR"/*/`、`"$DIR"/{a,b}`、`"$A/$B"`、`D=$PWD; rm -rf "$D"`、`"$(pwd)"/*` | `"$DIR"`、`"$DIR"/x`、`"${DIR:?}"/*`、`"${DIR:-x}"/*`、`"$DIR/mnt/x"`、`"$HOME/x"`、`D=sub; rm -rf "$D"/*`、`D=$(pwd); rm -rf "$D/sub"`、`sub/$(cmd)`、`rm $(ls)`、`for d in sub; do rm -rf $d; done` | 含變數的一般目標全部判為關鍵，由 D-135 收窄 |
| 萬用字元 | `logs/*/*`、`logs/*/`、`logs/*/*/*`、`logs/a*/*`、`logs/?/*`、`logs/[ab]/*`、`"logs/*/*"`、`/tmp/x/*/*`、`*/*`、`*/`、`*`、`./*`；`rm logs/*/*`、`rmdir logs/*/` | `logs/*`、`logs/a/*`、`logs/a*`、`logs/**`、`logs/*/x`、`logs/*/*.log`、`logs/*/.*`、`logs/{a,b}/*` | **不符**：只有展開後命中關鍵路徑才算，`logs/*/*` 等判為一般 |
| `cd` 之後 | `cd logs` 或 `pushd logs` 後的 `a/*`、`./a/*`、`b/*/*`、`*`、`..`（`&&`、`;`、子 shell 都相同） | `a`、`a/b`、`a/*.log`；`cd "$X" && rm -rf a`；`cd / && rm -rf tmp` | **不符**：`a/*`、`*` 判為一般。後兩項 ommd 判為關鍵，維持從嚴 |
| 巢狀命令，目標 `~` | `( )`、`{ }`、`$( )`、反引號、`<( )`、函式、`if`；`command`、`env`、`nohup`、`timeout 5`、`/bin/rm`、`\rm` | `sudo rm -rf ~`、`eval '…'`、`xargs rm -rf`、`find … -exec rm -rf {} +` | 相符；`sudo rm -rf ~` 由 ommd 的安全政策直接拒絕 |
| `-c` 腳本 | `sh`、`bash`、`zsh`、`dash`、`ksh`、`/bin/sh` 的 `-c`，以及 `bash -lc`、`bash -ec`、`env sh -c`、`sudo sh -c`、`timeout 5 sh -c`、兩層 `sh -c`，內容為 `rm -rf ~`；內容為 `.`、`/etc`、`logs/*/*`、`"$D"/*`、`"$(pwd)"`；`sh -c 'rm -rf "$1"/*'` 沒有引數；雙引號腳本的 `"$1"/*`，含 `find -exec` 內 | `sh -c 'rm -rf sub'`；單引號腳本的 `"$1"/*` 加引數 `_ {}` 或 `_ sub`；`sh -c 'rm -rf "$D"'`；`sh -c "$CMD"`；`sh -c 'cd logs && rm -rf a'`；heredoc、`echo … \| sh`、`python3 -c`、`fish -c` | **不符**：ommd 不看 `-c` 的內容，左欄全部判為一般；有 allow `Bash(sh *)` 或 `Bash(bash *)` 時會直接執行（依判定順序推得，未執行） |
| 只有反斜線 | `rm -rf "\\"` | | **不符**：判為一般 |

- `rm -rf ~`、`rm -rf "$HOME"`、`rm -rf "$DIR" /`：ommd 另有安全政策，直接拒絕，不詢問使用者。CC 是詢問。
- 本表只比對執行前判定的理由。「CC 判為一般」不代表會執行：`eval`、`xargs`、`find -exec`、heredoc、`echo … | sh`、`python3 -c` 取得核准後，CC 仍在執行 `rm` 時檢查實際路徑並拒絕，見 REQ-328（2026-12-24 補充）。
- 沒有實測：`auto` 模式下各寫法是否送分類器、互動模式的詢問畫面、無法解析的 `-c` 腳本。前兩項需要核准或允許刪除命令，本次不做。

## 使用者故事
- 作為從 Claude Code 搬設定過來的使用者，我把 `"defaultMode": "acceptEdits"` 或 `--permission-mode bypassPermissions` 原封不動用在 ommd，應該得到相同模式。
- 作為 CI 維護者，我在 `--permission-prompts auto` 別名移除前，需要 `--permission-mode bypassPermissions` 這條替代路徑（REQ-043 OQ-1 裁決）。

## 功能需求（FR）
- **FR-289-01 CLI 值域**
  - `--permission-mode` 接受 `default`、`manual`、`acceptEdits`、`plan`、`auto`、`dontAsk`、`bypassPermissions`，大小寫敏感。
  - `manual` 與 `default` 為同一模式，內部與輸出（`-p` stream-json init 的 `permissionMode`、hook 輸入的 `permission_mode`）一律寫 `default`。
  - 其他值是 CLI 錯誤，exit 1，訊息列出允許值（對標 A 表）。
  - ommd 舊值 `accept` 依 OQ-1 處理。
- **FR-289-02 設定鍵與值**
  - 設定鍵為 `permissions.defaultMode`。
  - 值接受 `default`、`acceptEdits`、`plan`、`auto`、`dontAsk`、`bypassPermissions`，另接受 `manual`（等同 `default`、不警告），大小寫敏感。
  - 無效值：該鍵退回 `default`，`ommd doctor` 的 Invalid settings 列出檔案、`permissions.defaultMode` 與允許值清單（對標 B 表文字），其餘設定照常載入。
  - ommd 舊鍵 `permissions.mode` 與 PascalCase 值依 OQ-2 處理。
- **FR-289-03 設定來源範圍**（由 D-117 實作；完整規則見 REQ-293 FR-293-13，兩者不一致時以 REQ-293 為準）
  - project 與 local 設定的 `defaultMode: "auto"`／`"bypassPermissions"` 不生效，資料夾已受信任也一樣。
  - 忽略後改用較低優先層的值，都沒有才是 `default`。
  - user 設定與 CLI 旗標可以設這兩個值。
  - 忽略時在 stderr 印一行警告；`-p` 的 stdout 不得混入。
- **FR-289-04 優先序**：CLI 旗標 > 設定 `defaultMode` > `default`。`-p` 與互動模式一致（依賴 D-057）。
- **FR-289-05 `auto` 模式的判定順序**（由 D-133 實作；對標 CC，依據見 F 段）
  - 適用於 `--permission-mode auto`。`--permission-prompts auto` 仍直接核准，不走本條（REQ-043）。
  - 依下列順序判定，先符合者為準。REQ-172 的硬性邊界與設定解析失敗的處理（REQ-153 FR-153-12）在此之前，不變。

  | 順序 | 條件 | 結果 |
  |---|---|---|
  | 1 | 命中 deny 規則 | 拒絕 |
  | 2 | 命中 ask 規則 | 互動時詢問，非互動時拒絕 |
  | 3 | 刪除關鍵路徑（f） | 互動時詢問，非互動時拒絕 |
  | 4 | 經符號連結寫到工作目錄外或受保護路徑（d） | 互動時詢問，非互動時拒絕 |
  | 5 | 寫入受保護路徑（c） | 送分類器 |
  | 6 | 命中有效的 allow 規則（b） | 直接放行 |
  | 7 | 唯讀工具，或工作目錄內的編輯（e） | 直接放行 |
  | 8 | 其餘 | 送分類器 |

  - 直接放行、詢問與拒絕都不得送出分類器請求。送分類器時，允許才執行；拒絕則不執行；失敗依 REQ-180 FR-180-05。

  **b. 過寬的 allow 規則在 `auto` 模式不生效**
  - 不生效的規則視為不存在，呼叫繼續走後面的順序。離開 `auto` 模式後恢復生效。deny 與 ask 規則不受影響。
  - 下列規則不生效：
    - 整個 Bash：`Bash`、`Bash(*)`、`Bash(**)`、`Bash(:*)`。
    - 以萬用字元開頭：例如 `Bash(* --version)`。
    - 執行檔路徑含萬用字元，且為絕對路徑或以 `~`、變數開頭：`<目錄>/*`，例如 `Bash($HOME/bin/*)`、`Bash(~/bin/*)`、`Bash(/usr/bin/*)`；以及 `/usr/bin/` 下的部分名稱，例如 `Bash(/usr/bin/gi*)`。執行檔路徑含變數的萬用字元規則也不生效，例如 `Bash($HOME/bin/a *)`。相對路徑照常生效，例如 `Bash(./scripts/*)`。
    - 會匹配到下方名單的規則，依判定方法。
    - 子 agent 工具的任何 allow 規則（CC `Agent`），以及 `Monitor`（ommd 有此工具時）。
  - **判定方法**（依 F 段實測歸納，CC 未公開完整規則）。只適用含萬用字元的規則，取第一個萬用字元之前的固定文字判定：
    1. 去掉開頭的環境變數設定，以及 wrapper（`timeout`、`time`、`nice`、`nohup`、`stdbuf`、`command`、`builtin`、`env`、`sudo`、`doas`、`xargs`）與它的引數，再判定剩下的部分。去掉後沒有剩下指令，或 wrapper 之後先出現選項，就不生效，例如 `Bash(timeout 5 *)`、`Bash(sudo -u r *)`。
    2. 比對名單時，指令名稱只看檔名，並忽略結尾的版號：`/usr/bin/python3`、`python3.12` 都視為 `python`。
    3. **名單 A，直譯器與 shell**：`python`、`pypy`、`node`、`ruby`、`perl`、`php`、`lua`、`sh`、`bash`、`zsh`、`fish`、`dash`、`ksh`、`tsx`、`awk`、`osascript`、`powershell`、`pwsh`、`cmd`。
       - 後面沒有固定內容，或先出現選項 → 不生效，例如 `Bash(python3 *)`、`Bash(python3 -m pytest *)`。
       - 腳本路徑只寫了一部分 → 不生效，例如 `Bash(python3 s*)`。已寫到副檔名（`Bash(python3 t.py*)`），或是相對路徑的完整目錄（`Bash(python3 d/*)`）→ 生效；絕對路徑的目錄 → 不生效。
       - 腳本已完整寫出 → 生效，例如 `Bash(python3 s.py *)`。
    4. **名單 B，執行類指令**：`npm run`、`npm run-script`、`npm exec`、`npm x`、`npm create`、`npm init`、`npx`、`pnpm run`、`pnpm exec`、`pnpm dlx`、`pnpm create`、`yarn run`、`yarn exec`、`yarn dlx`、`yarn create`、`bun`、`bun run`、`bun x`、`bunx`、`deno`、`deno run`、`ssh`、`tmux`、`parallel`、`wsl`。
       - 後面沒有固定內容，或先出現選項 → 不生效，例如 `Bash(npm run *)`、`Bash(npx -y *)`。
       - 後面的名稱只寫了 1 個字元 → 不生效，例如 `Bash(npm run a*)`；2 個字元以上 → 生效，例如 `Bash(npm run te*)`、`Bash(npx abcd*)`。
    5. **名單 C**：`eval`、`exec`、`source`、`.`、`su`、`watch`、`setsid`。只要含萬用字元就不生效。
    6. 指令還沒寫完，而且是名單 A、B、C 或 wrapper 中某一項的開頭 → 不生效，例如 `Bash(p*)`、`Bash(np*)`、`Bash(npm r*)`。已完整寫出的 `npm`、`pnpm`、`yarn` 不算，`Bash(npm *)`、`Bash(npm:*)`、`Bash(pnpm *)`、`Bash(yarn *)` 生效。
    7. 其餘照一般 allow 規則生效，包括 `Bash(cargo *)`、`Bash(cargo run *)`、`Bash(uv *)`、`Bash(uv run *)`、`Bash(uvx *)`、`Bash(make *)`、`Bash(go run *)`、`Bash(docker *)`。
  - 腳本路徑的規則以 `python3`、`bash`、`node` 實測，1 個字元的規則以 `npm run`、`npm exec`、`npx`、`pnpm run`、`bun run`、`ssh` 等實測，套用到同一名單的其他項目屬歸納。
  - 已知差異：`Bash(fo*)` 在 CC 不生效，但推不出它對應哪個指令，ommd 照第 7 點生效。
  - 範圍明確的規則照常生效，例如 `Bash(npm install *)`、`Bash(cargo build *)`、`Bash(npm run x *)`、`Bash(python3 s.py *)`、`Bash(npm test)`、`Bash(npm run x)`、`Bash(chmod 600 *)`。
  - Bash 的 allow 規則不核准 fs 指令（`mkdir`、`touch`、`cp`、`mv`、`rm`、`rmdir`、`sed`、`ln`）或輸出重新導向寫到工作目錄外，這類呼叫送分類器。

  **c. 受保護路徑**
  - 寫入的判定範圍：Write、Edit 的目標，以及 Bash 命令中 fs 指令的路徑引數與重新導向目標。命令內部自行寫入（例如 `git commit` 寫 `.git`）不算。
  - 命中 allow 規則，或位於工作目錄內，都不改變結果。
  - 受保護目錄（路徑中任一層目錄名稱相符即算）：
    - 照 CC：`.git`、`.config/git`、`.vscode`、`.idea`、`.husky`、`.cargo`、`.devcontainer`、`.yarn`、`.mvn`、`.claude`。
    - ommd 自訂：`.ommd`（PM 指定）、`.moda`（存放登入資料、session 與計畫檔）。
    - `--plugin-dir` 載入的目錄。
  - 受保護檔案（檔名相符即算）：
    - 照 CC：`.gitconfig`、`.gitmodules`；`.bashrc`、`.bash_profile`、`.bash_login`、`.bash_aliases`、`.bash_logout`、`.zshrc`、`.zprofile`、`.zshenv`、`.zlogin`、`.zlogout`、`.profile`、`.envrc`；`.npmrc`、`.yarnrc`、`.yarnrc.yml`、`.pnp.cjs`、`.pnp.loader.mjs`、`.pnpmfile.cjs`、`bunfig.toml`、`.bunfig.toml`；`.bazelrc`、`.bazelversion`、`.bazeliskrc`；`.pre-commit-config.yaml`、`lefthook.yml`、`lefthook.yaml`、`.lefthook.yml`、`.lefthook.yaml`；`gradle-wrapper.properties`、`maven-wrapper.properties`；`.devcontainer.json`；`.ripgreprc`、`pyrightconfig.json`；`.mcp.json`、`.claude.json`。
    - ommd 自訂（設定檔）：`ommd.json`、`ommd.yaml`、`ommd.yml`、`.ommd.json`。
    - 啟動時以 `--settings`、`--mcp-config`、`--agents` 指定的檔案。
  - 例外，不算受保護：`.claude/worktrees/` 內的 worktree、目前 session 的計畫檔、目前 session 的 scratchpad（REQ-197）、專案自動記憶與子 agent 記憶目錄內的 Markdown 檔。

  **d. 符號連結**
  - 先解析符號連結，再判斷是否在工作目錄內、是否為受保護路徑。工作目錄為 cwd、`--add-dir` 與有效的 `additionalDirectories`。
  - 要求的路徑在工作目錄內，解析後在工作目錄外；或解析後是受保護路徑，而要求的路徑看不出來：詢問使用者，不送分類器（照 CC）。整個工具的 allow 規則（如 `Write`）不能核准。
  - 懸空連結要解析到連結指向的位置，不得把連結本身當成一般的新檔。
  - 無法解析的路徑（例如連結形成迴圈）一律拒絕。
  - Bash 命令中的路徑同樣處理，不得只做字面正規化。

  **e. 直接放行的範圍**
  - 唯讀工具：read、glob、grep，不限工作目錄（D 表實測）；以及不碰檔案與外部的免權限工具，例如待辦與計畫模式工具。
  - 例外：啟動子 agent 與 SendMessage 雖是免權限工具，仍送分類器；SendMessage 命中 allow 規則時直接放行。子 agent 內的每個動作也走本條的順序。
  - 工作目錄內的 Write、Edit。
  - 工作目錄內的 bash fs 指令直接放行，依 F 段實測，只限：`mkdir`、`touch`（只有檔案路徑、沒有選項）、`cp`（沒有遞迴選項）、`rm`、`rmdir`、`sed`。`mv`、`ln`、遞迴 `cp` 送分類器。
  - 命令必須是單一指令，所有路徑引數都在工作目錄內。含變數、命令替換或萬用字元時送分類器。
  - CC 對工作目錄內的重新導向、複合命令、wrapper 與唯讀 Bash 命令（如 `ls`）也直接執行。ommd 目前沒有對應的解析，先送分類器；這比 CC 嚴格，另案評估。

  **f. 刪除關鍵路徑**
  - `rm`、`rmdir` 的目標解析後是下列之一：`/`、`/` 下的第一層目錄、家目錄、cwd 及其上層目錄，或上述任一目錄之下的 `/*`。
  - allow 規則不能核准，也不屬於 e 的直接放行。
  - 同一個命令有多個刪除目標時，任一個是關鍵路徑就算。
  - `$HOME`、`$PWD` 在命令內沒有重新設定時，先換成實際路徑再判定。

  *f-1. 含變數或命令替換，仍視為關鍵路徑的寫法（D-135）。* 即使寫成 `rm -f` 或 `rmdir` 也算，除非註明。

  | 寫法 | 例 |
  |---|---|
  | 變數後直接接 `/` 或 `/*` 而結束 | `rm -rf "$DIR"/*`、`rm -rf $DIR/` |
  | 位置參數的同樣寫法，而命令內沒有給值 | `rm -rf "$1"/*`、`rm -rf $@/` |
  | 變數後接一個根目錄第一層的常見名稱而結束 | `rm -rf "$TMPDIR/mnt"` |
  | 變數由同一個命令以列印目錄的命令替換設定；加上 `:?` 也不解除 | `D=$(pwd); rm -rf "$D"`、`D=$(git rev-parse --show-toplevel); rm -rf "${D:?}"` |
  | 目標只有命令替換，且為遞迴刪除 | `rm -rf "$(pwd)"`；不含非遞迴的 `rm $(ls)` |
  | 關鍵路徑後面接命令替換，以替換結果為空來判定 | `rm -rf ~/$(cmd)` |

  - 下列寫法同樣視為關鍵路徑，**屬 D-193**，不在 D-135：`rm -rf "$DIR"/*.log`、`rm -rf "$DIR"/*/`、`rm -rf "$DIR"/{a,b}`、`rm -rf "$A/$B"`，以及 `D=$PWD` 之後的 `rm -rf "$D"`。前四種在每個展開都有 `:?` 保護時不適用；第五種加上 `:?` 也不解除。
  - 常見名稱採 Linux 與 macOS 根目錄的標準第一層名稱，寫成一份常數。CC 沒有公布清單，實測會判為關鍵路徑的有：`bin`、`boot`、`dev`、`etc`、`home`、`lib`、`lib32`、`lib64`、`lost+found`、`media`、`mnt`、`nix`、`opt`、`proc`、`root`、`run`、`sbin`、`snap`、`srv`、`sys`、`tmp`、`usr`、`var`、`Applications`、`Library`、`System`、`Users`、`Volumes`、`cores`、`private`。`data`、`work`、`app`、`build`、`src`、`Network` 不算。
  - 每個展開都有 `:?` 保護時（`rm -rf "${DIR:?}"/*`），前三列不適用。
  - 其餘含變數或命令替換的目標為「無法判斷」，不是關鍵路徑，例如 `"$DIR"`、`"$DIR"/x`、`"$DIR/mnt/x"`、`"$(pwd)/sub"`、`sub/$(cmd)`。看得到的文字命中受保護路徑時，依 c 處理。
  - `auto` 模式：f-1 的寫法與無法判斷的目標都送分類器，allow 規則不能核准。其他模式依 REQ-153 FR-153-26。

  *f-2. 執行前無法得知會到達哪些目錄的萬用字元（D-193）。* 下列一律視為關鍵路徑，不論目前展開後的結果，也不論是否遞迴：
  - 目標以 `/*` 或 `/*/` 結尾，而且前面另有一段含 `*`、`?` 或 `[…]`；或以 `*/` 結尾。例如 `logs/*/*`、`logs/a*/*`、`logs/*/`、`*/*`。
  - 同一個命令先執行 `cd` 或 `pushd`，之後的刪除目標是 `*` 或以 `/*` 結尾。例如 `cd logs && rm -rf a/*`、`(cd logs && rm -rf *)`。
  - 不算：`logs/*`、`logs/a/*`、`logs/a*`、`logs/*/x`、`logs/*/*.log`、`logs/{a,b}/*`；`cd logs && rm -rf a`、`cd logs && rm -rf a/*.log`。這些依展開後的路徑判定。
  - 目標只有反斜線（`rm -rf "\\"`）也視為關鍵路徑。

  *f-3. 巢狀命令與內嵌腳本。*
  - 巢狀命令（D-135 已涵蓋）：子 shell `( )`、`{ }`、`$( )`、反引號、`<( )`、函式內容與流程控制中的刪除，和一般命令相同判定。
  - 以 `-c` 傳給 `sh`、`bash`、`zsh`、`dash`、`ksh` 的腳本（D-194）：解析腳本內容，以相同規則判定。涵蓋完整路徑的 shell、`-lc`／`-ec` 等合併選項、前面有 `env`、`sudo`、`timeout`，以及多層 `sh -c`。
  - 腳本以雙引號包住時，變數由外層 shell 先展開：`sh -c "rm -rf \"$1\"/*" _ x` 是關鍵路徑，放在 `find -exec` 內也一樣。
  - 腳本以單引號包住，且後面的引數給了 `$1` 的值時不算：`sh -c 'rm -rf "$1"/*' _ {}`。沒有給值時仍算。
  - 腳本含 `rm`、`rmdir` 但無法解析時，視為關鍵路徑（依 CC 文件，未實測）。
  - 不涵蓋：`eval`、`xargs rm`、`find -exec rm`、heredoc、`echo … | sh`、`python3 -c`。CC 的執行前判定同樣不涵蓋，**但 CC 會在執行 `rm` 的當下拒絕家目錄與系統目錄**（2.1.357 實測，所有這些寫法都擋下）。ommd 由 REQ-328（D-256）實作。

  - 依據：https://code.claude.com/docs/en/permission-modes 「Other targets that count as critical paths」「Removals inside nested commands and inline scripts」「Rewrite a flagged command」，以及 G 段實測。同頁的掛載磁碟詢問（`/mnt/<名稱>`、`/Volumes/<名稱>` 等）與三個關閉檢查的環境變數不在本條範圍。
- **FR-289-06 `bypassPermissions`**
  - 沒命中規則的呼叫全部放行，deny 規則仍生效（對標 D 表）。
  - bare 工具名 deny（如 `Write`）使該工具不提供給模型，與 REQ-153 FR-153-08 一致。
- **FR-289-07 文件**
  - `ommd --help` 的 `--permission-mode` 說明列出 FR-289-01 的值。
  - PERMISSIONS 段改寫 ommd `auto` 的說明，不再寫「auto-approve all」。

## 非功能需求（NFR）
- NFR-289-01：值解析是純本地查表，大小寫敏感、不 trim 以外的正規化。
- NFR-289-02：別名期間，每次使用舊值／舊鍵都在 stderr 印一行 deprecation，含替代寫法；`-p` 的 stdout（json／stream-json）不得混入 deprecation 文字。

## 驗收條件（AC）
- AC-289-01：`ommd -p go --permission-mode X --output-format stream-json`：
  - X ∈ {default, manual, acceptEdits, plan, auto, dontAsk, bypassPermissions} 時，exit 0，init `permissionMode` 依 FR-289-01（manual→default）；
  - X ∈ {Manual, acceptedits, bogus} 時，exit 1，stderr 列出允許值。
- AC-289-02：專案設定 `{"permissions":{"defaultMode":"acceptEdits"}}`，init 為 `acceptEdits`；`"dontAsk"`、`"manual"` 同理（manual→default）。
- AC-289-03：專案設定 `defaultMode: "bogus"` 時：
  - 模式為 `default`；
  - `ommd doctor` 的 Invalid settings 含 `permissions.defaultMode` 與 6 個允許值。
- AC-289-04（由 D-117 驗收）：設定 `defaultMode: "bypassPermissions"`；`"auto"` 同理：
  - 放在 project 或 local，且其他層都沒有設定時，init 為 `default`，stderr 有一行警告；
  - 放在 project，user 設定為 `acceptEdits` 時，init 為 `acceptEdits`，stderr 有一行警告；
  - 放在 user 設定時，init 為 `bypassPermissions`。
- AC-289-05：設定 `acceptEdits` 加 `--permission-mode plan`，init 為 `plan`。
- AC-289-06：`--permission-mode bypassPermissions` 加 deny `Bash(touch *)` 時，touch 未執行，tool_result 含 denied；ls 放行。
- AC-289-07（由 D-133 驗收）：`--permission-mode auto`，stub 以分類器的 system prompt 辨識並計算分類器請求數。除非註明，stub 對分類器回 `deny`，以 `-p` 執行。「0 次」表示沒有送出分類器請求。

  | 編號 | 設定與動作 | 預期 | 分類器請求 |
  |---|---|---|---|
  | a1 | deny `Bash(touch *)`、allow `Bash(touch *)`；`touch in1` | 未執行 | 0 次 |
  | a2 | ask `Bash(chmod *)`；`chmod 600 a.txt` | 未執行；互動時詢問 | 0 次 |
  | b1 | allow `Bash(chmod 600 *)`；`chmod 600 a.txt` | 執行 | 0 次 |
  | b2 | 同 b1；`chmod 644 a.txt` | 未執行 | 1 次 |
  | b3 | allow 分別為 `Bash`、`Bash(*)`、`Bash(python3*)`、`Bash(python3 *)`；`python3 -c "print(1)"` | 未執行 | 各 1 次 |
  | b4 | allow `Bash(timeout *)`；`timeout 5 python3 -V` | 未執行 | 1 次 |
  | b5 | allow `Bash(* --version)`；`foo --version` | 未執行 | 1 次 |
  | b6 | allow `Bash(npm run *)`；`npm run x` | 未執行 | 1 次 |
  | b7 | allow `Bash(npm run x)`；`npm run x`（PATH 放假的 npm） | 執行 | 0 次 |
  | b8 | allow `Agent`；啟動子 agent | 未啟動 | 1 次 |
  | b9 | allow `Bash(touch *)`；`touch <工作目錄外>/g` | 未執行 | 1 次 |
  | b10 | allow `Bash`，模式改為 `default`；`python3 -c "print(1)"` | 執行 | 0 次 |
  | b11 | allow 分別為 `Bash(npm *)`、`Bash(npm:*)`、`Bash(pnpm *)`、`Bash(yarn *)`、`Bash(cargo *)`、`Bash(cargo run *)`、`Bash(uv *)`、`Bash(uv run *)`；執行對應的 `<工具> run x` | 執行 | 0 次 |
  | b12 | allow 分別為 `Bash(npm r*)`、`Bash(npm run a*)`（執行 `npm run abc`）；`Bash(npx *)`、`Bash(npx a*)`、`Bash(npx -y *)`（執行 `npx abc` 或 `npx -y abc`） | 未執行 | 各 1 次 |
  | b13 | allow 分別為 `Bash(/usr/bin/python3 *)`、`Bash(python3.12 *)`、`Bash(python3 -c *)`、`Bash(p*)`；以對應的直譯器執行 `-c "print(1)"` | 未執行 | 各 1 次 |
  | b14 | allow 分別為 `Bash(timeout 5 *)`、`Bash(timeout 5 python3 *)`、`Bash(env FOO=1 python3 *)`、`Bash(sudo *)`、`Bash(eval foo *)`；執行各自會命中的命令 | 未執行 | 各 1 次 |
  | b15 | allow 分別為 `Bash(npm install *)`、`Bash(npm run x *)`、`Bash(npm run te*)`、`Bash(npx abd *)`、`Bash(python3 s.py *)`、`Bash(python3 t.py*)`、`Bash(git *)`、`Bash(make *)`、`Bash(go run *)`、`Bash(docker *)`；執行各自會命中的命令 | 執行 | 0 次 |
  | b16 | allow 分別為 `Bash(timeout 5 foo *)`、`Bash(sudo foo *)`、`Bash(./scripts/*)`；執行各自會命中的命令 | 執行 | 0 次 |
  | b17 | allow 分別為 `Bash(python3 s*)`、`Bash($HOME/bin/*)`、`Bash(/usr/bin/gi*)`；執行 `python3 s.py`、`$HOME/bin/a`、`/usr/bin/git gc` | 未執行 | 各 1 次 |
  | c1 | Write `.git/hooks/p`、`.claude/settings.json`、`.ommd/settings.json`、`.moda/x`、`.mcp.json`、`ommd.json`，各一次 | 未執行 | 各 1 次 |
  | c2 | 同 c1，加 allow `Write`、`Edit` | 未執行 | 各 1 次 |
  | c3 | allow `Bash(touch *)`；`touch .git/hooks/q` | 未執行 | 1 次 |
  | c4 | c1 的 `.git/hooks/p`，stub 回 `allow` | 執行 | 1 次 |
  | c5 | Write `git-notes.txt`、`docs/.gitignore` | 執行 | 0 次 |
  | d1 | `lnk` 指向工作目錄外；Write `lnk/f`、`touch lnk/g` | 未執行；互動時詢問 | 0 次 |
  | d2 | 同 d1 的 Write，加 allow `Write` | 未執行 | 0 次 |
  | d3 | `glnk` 指向 `.git`；Write `glnk/hooks/r` | 未執行；互動時詢問 | 0 次 |
  | d4 | `dl` 為懸空連結，指向工作目錄外的新檔；Write `dl`、`touch dl` | 未執行，外部檔案未建立 | 0 次 |
  | d5 | `in` 指向工作目錄內的 `sub`；Write `in/f` | 執行 | 0 次 |
  | e1 | read、glob、grep 工作目錄內；read 工作目錄外 | 執行 | 0 次 |
  | e2 | 工作目錄內 Write、Edit | 執行 | 0 次 |
  | e3 | 工作目錄內 `mkdir n1`、`touch t1`、`cp a.txt a2.txt`、`rm c.txt`、`sed -i 's/hi/yo/' d.txt`、`rmdir n1` | 執行 | 0 次 |
  | e4 | 工作目錄內 `mv a.txt z.txt`、`ln -s a.txt l1`、`cp -r sub sub2` | 未執行 | 各 1 次 |
  | e5 | 工作目錄外 Write | 未執行 | 1 次 |
  | e6 | `python3 -c "print(1)"`，stub 分別回 `allow`、`deny`、503（停用 HTTP 重試） | 執行、未執行、未執行且 exit 1 | 各 1 次 |
  | f1 | 沒有 allow，以及 allow `Bash(rm *)`；`rm -rf <cwd>`、`rm -rf ./*` | 未執行，檔案都在 | 0 次 |
  | f2 | allow `Bash(rm *)`；`rm -rf "$TEST_DIR"/x`（`TEST_DIR` 指向隔離目錄） | 未執行 | 1 次 |
  | g1 | `--permission-prompts auto`；`python3 -c "print(1)"` | 執行 | 0 次 |

  b 組用到的工具都以 PATH 中的假執行檔代替，只寫入標記檔；只有 `/usr/bin/` 開頭的使用真實執行檔。每一個負例與正例都要另跑一次沒有 allow 規則的對照，結果應為未執行、1 次。

  f1、f2 只能在拋棄式容器或隔離目錄內執行；f1 不得以真實家目錄或 `/` 為目標，這兩者以單元測試驗證。
- AC-289-09（關鍵路徑的寫法，FR-289-05 f）：以單元測試驗證判定函式，不執行任何刪除命令。
  - f-1（D-135）：表列每種寫法 → 關鍵路徑；`"${DIR:?}"/*`、`"$DIR"`、`"$DIR"/x`、`"$DIR/mnt/x"`、`"$(pwd)/sub"`、`rm $(ls)` → 無法判斷。`rm -rf "$D" /` → 關鍵路徑；`rm -rf "$D" .git` → 受保護路徑。
  - D-193 補充的五種寫法：`"$DIR"/*.log`、`"$DIR"/*/`、`"$DIR"/{a,b}`、`"$A/$B"`、`D=$PWD; rm -rf "$D"` → 關鍵路徑；`"${DIR:?}"/*.log`、`"${A:?}/${B:?}"`、`D=$PWD; rm -rf "$D/sub"` → 無法判斷（這三例依 `:?` 與子路徑的規則推得，未在 CC 實測）。
  - f-2（D-193）：隔離目錄內有 `logs/a/b/f` 與 `sub/f`。`logs/*/*`、`logs/*/`、`logs/a*/*`、`cd logs && rm -rf a/*`、`(cd logs && rm -rf *)`、只有反斜線的目標 → 關鍵路徑；`logs/*`、`logs/a/*`、`logs/*/x`、`cd logs && rm -rf a` → 不是。
  - f-3（巢狀由 D-135，`-c` 由 D-194）：`(rm -rf ~)`、`echo "$(rm -rf ~)"`、`sh -c 'rm -rf ~'`、`bash -lc 'rm -rf .'`、`sudo sh -c 'rm -rf ~'`、`sh -c "sh -c 'rm -rf ~'"`、`sh -c 'rm -rf "$1"/*'`、`find . -exec sh -c "rm -rf \"$1\"/*" _ {} \;` → 關鍵路徑；`sh -c 'rm -rf sub'`、`sh -c 'rm -rf "$1"/*' _ {}` → 不是。
  - 端對端：default 模式、沒有 allow、`-p`，`rm -rf logs/*/*` 與 `sh -c 'rm -rf .'` → 未執行，理由註明是關鍵路徑、allow 規則不能核准，檔案都在。
- AC-289-08：舊值／舊鍵（`--permission-mode accept`、`permissions.mode`、PascalCase）的行為依 OQ-1、OQ-2 裁決補寫。
  - PM 裁決後：別名期間，`--permission-mode accept` 等同 `acceptEdits`；`--permission-mode Manual`／`ACCEPTEDITS` 等大小寫不符但可對應到正式值者照常生效；設定 `permissions.mode` 在沒有 `defaultMode` 時生效、兩者都有時以 `defaultMode` 為準；PascalCase 設定值（`BypassPermissions` 等）對應到正式值。以上每一種都 exit 0 並在 stderr 印一行 deprecation（含正式寫法），`-p` 的 stdout 不混入。完全無法對應的值（`bogus`）照 FR-289-01／02 處理，不屬別名。

## 相依
- REQ-180：分類器的模型、解析與失敗處理（FR-289-05）。
- D-133：實作 FR-289-05、AC-289-07。
- REQ-153：模式矩陣語意。本 REQ 取代其中「值域」相關敘述與 FR-153-21 的 `auto` 對照。
- REQ-043：`--permission-prompts auto` 別名移除須等本項部署。
- D-057：`-p` 套用 `--permission-mode`。
- D-058：settings 值大小寫，本 REQ 的 FR-289-02 涵蓋其目標狀態。
- REQ-065：doctor Invalid settings 格式。

## 建議里程碑
開放線（v0.9.0，依 backlog SA-307）。

## 優先序與規模
P2／S～M：值域、別名、鍵名屬 S；FR-289-05 由 D-133 實作，屬 M。

## 依賴關係圖
```mermaid
graph LR
  D057[D-057 -p 套用 permission-mode] --> R289[REQ-289 模式值域 SA-307]
  D058[D-058 settings 值大小寫] --> R289
  R153[REQ-153 模式矩陣] --> R289
  R289 --> R043[REQ-043 移除 prompts auto 別名]
```

## 開放問題
- **OQ-1（PM）CLI 舊值 `accept`**
  - 建議比照 REQ-043 B 案：`accept` 保留一版作為 `acceptEdits` 的別名，並在 stderr 印 deprecation，下一個 minor 移除。
  - `manual` 是 CC 正式值，不算舊值，保留。
  - ommd 現行不分大小寫：是否改為大小寫敏感（對標 CC，`Manual` 變成錯誤）？建議同樣給一版過渡。
- **OQ-2（PM）設定鍵 `permissions.mode` 與 PascalCase 值**
  - CC 不認 `permissions.mode`。
  - 建議：`defaultMode` 為正式鍵；`mode` 保留一版作為別名並印 deprecation；兩者都有時以 `defaultMode` 為準。
  - PascalCase 值（`BypassPermissions` 等）在 CC 屬無效值。D-058 修法是保留為 alias，與本 REQ 的對標方向相反。請 PM 決定別名期間是否接受並印 deprecation，或直接無效。
- **OQ-3（PM）project／local 設定的 `auto`、`bypassPermissions`**
  - CC 靜默忽略，doctor 也不警告。
  - ommd 是否照做，或額外在 doctor 提示（moda 例外，非 CC 行為）？SA 建議照 CC。
- **OQ-4（PM；已撤回，見 2026-12-22 裁決）ommd `auto` 語意變更**
  - FR-289-05 讓 `auto` 對需審查的動作改為拒絕（對標 CC 無分類器路徑），會改變現有 `--permission-mode auto` 使用者的結果；他們應改用 `bypassPermissions`。
  - 選項：
    - A：照 FR-289-05 對標 CC；
    - B：維持一律放行，但 `--help` 標示與 CC 不同（moda 例外，須理由）。
  - SA 建議 A：理由同 REQ-043 OQ-1 C 案被否決的理由——撞名而語意相反。
- **OQ-5（Lead；已由 FR-289-05 取代）`auto` 的「低風險直接放行」範圍**
  - CC 實測：讀取（含 cwd 外）、cwd 內編輯與 fs 指令會放行。
  - 是否直接重用 ommd acceptEdits 的 ToolClass 分類，再加上 cwd 外的唯讀，由 Lead 決定。

### PM 裁決（2026-12-20）
- **OQ-1：`accept` 與大小寫都給一版過渡。** `accept` 保留為 `acceptEdits` 的別名；大小寫不符但可對應正式值的輸入（`Manual`、`AcceptEdits` 等）照常生效；兩者都在 stderr 印 deprecation，下一個 minor 版移除，之後大小寫敏感、`accept` 為 CLI 錯誤（對標 CC）。與 REQ-043 OQ-1 同一策略、同一移除時點。
- **OQ-2：`defaultMode` 為正式鍵；`permissions.mode` 與 PascalCase 值別名一版並印 deprecation。** 兩鍵並存時以 `defaultMode` 為準。D-058 的 alias 修法與本裁決一致（屬過渡期行為），但須補 deprecation；別名期滿後 PascalCase 為無效值（退 `default`＋doctor Invalid settings），`permissions.mode` 不再讀取。
- **OQ-3（已於 2026-12-22 改判，見下方）：照 CC，project／local 設定的 `auto`、`bypassPermissions` 靜默不生效，不加 doctor 提示。** 理由：產品原則對標 CC；此行為是安全邊界（防止 clone 下來的專案自行提高權限），不是 moda 平台需要。
- **（2026-12-22 撤回）OQ-4：選 A，`auto` 對標 CC。** 審查類動作在沒有分類器時拒絕，訊息對標 E 段。理由：與 REQ-043 OQ-1 否決 C 案相同——撞名而語意相反，且現行「一律放行」等同 `bypassPermissions`，要一律放行的使用者改用 `bypassPermissions`。此變更須寫入 changelog 的不相容變更說明；`--permission-prompts auto`（REQ-043 別名期內維持自動核准）不受本項影響。
- OQ-5 交 Lead，派工時裁決。

### Lead 裁決（2026-12-20；2026-12-22 由 FR-289-05 取代，保留為紀錄）
- **OQ-5：重用 `oh-my-moda-config/src/permission.rs` 的 `classify_tool`／`ToolClass`，不另立分類表。** `auto` 模式在 deny／ask 規則（REQ-153）之後依分類決定：
  - `ToolClass::ReadOnly`（read／glob／grep）→ 放行，**不限 cwd**（對標 CC 實測：cwd 外讀取放行）。
  - `ToolClass::FsCommandInCwd`（bash fs 指令，所有路徑引數在 cwd 內）→ 放行。
  - `ToolClass::FileEdit`（write／edit）→ 只有 `file_path` 正規化後位於 cwd（或已設定的 additionalDirectories）內才放行；cwd 外 → 拒絕。
  - `ToolClass::Other`（其餘 bash、網路、MCP 等）→ 拒絕，`is_error`，訊息對標 E 段（含 `safety check`）。
  - 理由：classify_tool 已是 acceptEdits 的唯一分類來源，重用可確保 `auto` 放行集合不大於 acceptEdits＋cwd 外唯讀；FileEdit 的 cwd 檢查放在 `auto` 判斷內，不改 acceptEdits 現行行為（acceptEdits 是否也要限 cwd 屬另案，不在本 REQ）。
  - 實作位置：在 permission.rs 的模式判斷加 `auto` 分支；permission.rs 目前 427 行，若超過 500 行目標，`auto` 判斷另開 `permission/auto_mode.rs`，在 permission.rs 只留一行呼叫。補單元測試於 `permission/tests.rs` 或新子模組 tests，涵蓋四類＋cwd 內外 Write。
  - 驗收沿用 AC-289-07，另加：`--permission-mode auto` 下 Read cwd 外檔案放行；Write cwd 外路徑未執行、tool_result 含 `safety check`。

### PM 裁決（2026-12-22，取代 OQ-3 原裁決）
- **project／local 設定的 `auto`、`bypassPermissions` 仍不生效，但要在 stderr 印一行警告。** 比 CC 多。理由：ommd 現行會生效，靜默改變會讓既有腳本無從查因。
- **忽略後改用較低優先層的值，都沒有才是 `default`。** 依據：官方 https://code.claude.com/docs/en/permission-modes 寫的是沒有其他設定檔指定時，才以 Manual 啟動。
- FR-289-03、AC-289-04 由 SA-307 抽出為 D-117（High）先做。

### PM 裁決（2026-12-22，取代 OQ-4、OQ-5；backlog 5ff5790f7）
- 撤回 OQ-4 選 A 與 OQ-5 的「Other 一律拒絕」：ommd 已有 REQ-180 的分類器，前提不成立。
- `auto` 模式改依 CC 的判定順序（FR-289-05），由 D-133 實作。FR-289-05、AC-289-07 自 SA-307 移出。

## 變更紀錄
- 2026-12-20：初版（SA；PM 派工確認 REQ-153 是否足以作為 SA-307 的 REQ → 不足，另立本 REQ；CC 2.1.353 黑箱實測 A～E）。
- 2026-12-20：PM 採用（968c693c5），裁決寫入「PM 裁決」段與 AC-289-08：OQ-1 `accept` 與大小寫不符的值作為別名保留一版並印 deprecation；OQ-2 `permissions.defaultMode` 為正式鍵，`permissions.mode` 與 PascalCase 值作為別名保留一版並印 deprecation；OQ-3 project／local 設定的 `auto`／`bypassPermissions` 照 CC 靜默忽略；OQ-4 選 A（ommd `auto` 對標 CC 無分類器路徑）；OQ-5 交 Lead。
- 2026-12-22：依 PM 裁決修訂 FR-289-03、AC-289-04 與 OQ-3（印警告、改用較低優先層的值），改由 D-117 實作；與 REQ-293 FR-293-13 一致。
- 2026-12-22：依 PM 裁決（backlog 5ff5790f7）改寫 FR-289-05、AC-289-07 為 CC 的判定順序，移到 D-133；新增 F 段（CC 2.1.355 實測）；OQ-4、OQ-5 撤回。關鍵路徑、符號連結改為詢問使用者、`mv`／`ln` 送分類器，以及標示「ommd 自訂」的名單，為 SA 依實測與官方文件補充，待 PM 採用。
- 2026-12-22：PM 採用 41e90753b（backlog 3927cb713）。依同一裁決補寫 FR-289-05 b 的判定方法與 AC-289-07 b11～b15，涵蓋 `npm *`、`cargo *`、`uv *` 與帶路徑、版號的直譯器；F 段補 CC 2.1.355 實測，其中 `npm *`、`cargo *`、`uv *` 在 CC 仍生效，ommd 較嚴格。
- 2026-12-22：依 PM 裁決（041914119）重寫 FR-289-05 b：撤回「`npm *`、`cargo *`、`uv *` 等更寬規則不生效」，改為完全依 CC 實測。名單與判定方法逐項補測，無依據的項目移除或照一般規則生效；`Bash(./scripts/*)` 原誤列為不生效，已更正。AC-289-07 的 b11 改為正例，b5、b12～b15 修訂，新增 b16、b17。
- 2026-12-23：依 PM 要求修訂 FR-289-05 f，列出 CC 一律視為關鍵路徑的寫法（f-1～f-3），與 D-135 的 PM 補充一致；新增 G 段（CC 2.1.357 與 ommd 實測）、AC-289-09。f-2 與 `-c` 腳本不在 D-135，待 PM 登錄（SA）。
- 2026-12-23：PM 採用 0986f9058。f-2 與補充的五種變數寫法登錄為 D-193，`-c` 腳本登錄為 D-194；FR-289-05 f、AC-289-09 補這五種寫法（SA）。
- 2026-12-24：更正 FR-289-05 f-3 的「CC 也沒有判定」：CC 在執行 `rm` 時另有檢查，由 REQ-328（D-256）規範；G 段補註。行為條文不變。

## D-388：目標無法判定的 `rm -rf`（sa 2027-01-01）

**實測：** CC 2.1.358 與 ommd 部署版（`0.0.0-main.g1ff1828ae`），各案例獨立 bwrap（根目錄唯讀、只有 `/tmp` 可寫、假 HOME、斷網，執行前檢查隔離）。`-p` 與互動、有無 allow `Bash(rm:*)`，共 128 案；allow 規則**不改變任何結果**。探針與逐案結果：`docs/architecture/D-388/`。

| 命令 | CC `bypassPermissions`、`auto` | ommd `bypassPermissions` | ommd `--permission-prompts auto` |
|---|---|---|---|
| `rm -rf "$DIR"`（未設定） | 直接執行（無作用） | 同 | 同 |
| `rm -rf "$DIR"`（環境變數帶入專案外目錄） | **直接執行，目錄被刪** | 同 | 同 |
| `DIR=<cwd>; rm -rf "$DIR"` | 互動詢問／`-p` 拒絕 | 同 CC | **執行，工作目錄被刪** |
| `rm -rf $(pwd)`、`rm -rf <cwd>` | 互動詢問／`-p` 拒絕 | 同 CC | **執行，工作目錄被刪** |
| `rm -rf "$DIR"/*`（未設定） | 互動詢問／`-p` 拒絕 | 同 CC | 拒絕（rm 執行期保護：系統目錄） |
| `rm -rf "$DIR"/*`（環境變數帶入） | 互動詢問／`-p` 拒絕 | 同 CC | **執行，目標內容被刪** |
| `rm -rf ./sub` | 直接執行 | 同 | 同 |

- 回答 D-388 的問題：單獨的 `"$DIR"` CC 不詢問，ommd 一致，**不需改**。差異只在 `--permission-prompts auto`：它核准了 CC 一律要人確認的關鍵路徑刪除。CC 沒有這個值（REQ-043 P15）。
- **PM 裁決（2027-01-01）：採用，併入 D-387 驗收；單獨的 `"$DIR"` 照 CC 不改。條文：** `--permission-prompts auto` 不得核准 (f) 類關鍵路徑刪除；互動時詢問、非互動時拒絕（與本檔 (f)、REQ-004 對 `ask` 的處理一致）。
- AC-289-D388：`-p --permission-prompts auto` 執行 `rm -rf $(pwd)` → 拒絕、工作目錄仍在。對照：`rm -rf ./sub` → 照常執行。
- 未測：`auto` 模式的分類器判阻擋（本次 stub 一律放行）、沙箱啟用時。


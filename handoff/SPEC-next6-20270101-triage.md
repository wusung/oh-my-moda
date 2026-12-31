**From:** triage　**To:** lead　**Date:** 2027-01-01

# SA-437 規格：`blockReadsOutsideWorkingDirectories` 下的 Bash 讀檔命令

## Reply

**結論：可派，不必等 SA-050 第 3 批，且應排在它之前。** 新增獨立的讀取目標分析器，在 `gate_sync` 尾端套用與 ask 規則相同的語意。一張 PR、三個 commit，約實作 350 行、測試 450 行。

依據：e105a3a7d（REQ-172 末節、AC-437-01）、`docs/architecture/SA-019/design.md` §2 G7。CC 實測原始輸出在 `ommd-sandbox/sa-tmp/blockreads-cat/out/cc-2.1.358.txt`（沙盒內，**派工前請 sa 存檔**）。backlog SA-437 列寫「`sandbox` `blockReads`」，實際鍵是 `permissions.blockReadsOutsideWorkingDirectories`，請 pm 更正。

路徑簡寫：`config/`＝`oh-my-moda/crates/oh-my-moda-config/src/`；`agent/`＝`…-agent/src/`。

### 現況與根因

部署版 `1ff1828ae` 實測（bypass、`-p`、stub；`ommd-sandbox/triage-d153/{s437.py,s437.out}`）：鍵開啟時 `read` 外部檔被擋，**同一檔 `bash cat` 讀得到**。
- `config/block.rs` `access_of` 不含 `bash`，`agent/loop_/file_gate.rs:57` 對 bash 無作用。
- bypass 下 `config/permission.rs` `decide_unmatched` 直接放行；allow 與唯讀判定亦然。
- `reads_blocked()` 對 Bash 只影響 git 唯讀判定（`permission/readonly/git/reads.rs:305`）。
- 現有 `permission/bash_files.rs` `files()` 靜默略過不明路徑，只能用來多拒絕，不能證明「全在範圍內」。

### 可判定的目標（重用 `protected::later::visit` 與 `bash_files/commands.rs`）

| 類別 | 範圍 |
|---|---|
| 讀檔命令（現有表） | `awk` 系、`base64`、`cat`、`cut`、`diff`、`grep` 系、`head`、`less`、`ls`、`more`、`nl`、`od`、`rg`、`sort`、`strings`、`tac`、`tail`、`uniq`、`wc`、`xxd`、`sed`；`cp`／`mv`／`ln` 的來源 |
| 需新增 | `b2sum`、`cksum`、`cmp`、`column`、`comm`、`expand`、`file`、`find`、`fold`、`hexdump`、`jq`、`md5sum`、`paste`、`rev`、`sha*sum`、`zcat`、`dd if=`、`source`／`.` |
| 讀檔選項 | `grep -f`、`rg -f`、`awk -f`、`sed -f`、`diff --from-file／--to-file`；需補 `grep --exclude-from`、`diff -X`、`--files0-from` |
| git | `-C`、`--git-dir`、`--work-tree`、`--no-index` 運算元 |
| 重新導向與替換 | `<`、`<>`、`$(<f)`、`done < f`、`read x < f`、`$(…)`、反引號、`<(…)`（後者未確認） |
| 包裝／內嵌 | `command`、`env`、`exec`、`nice`、`nohup`、`sudo`、`time`、`timeout`；需補 `builtin`、`setsid`、`stdbuf`、`busybox`；`sh -c`／`bash -c`／`eval` 固定文字 |

- `find`：查起點、`-newer`、`-files0-from`；`-exec` 接讀檔命令視為無法判定。
- `xargs` 接讀檔命令：無法判定；`xargs -a f` 查 `f`。
- `source`：只查腳本路徑。
- **直譯器與自訂程式（`python`、`node`、`bash x.sh`、`awk` 的 `getline`、`sed r`）不分析、照常放行**，寫進 `usage.md`；要擋只能用 `sandbox.filesystem.denyRead`。
- 比對用 `Fence::for_reads`＋`resolve_path`，例外與檔案工具相同；`HOME` 用行程值與 `command_home()` 各判一次。

### 判定不了時

**CC 實測：** `(cat in.txt)`（檔在內部）互動詢問、`-p` 拒絕；多次 `cd` 為文件所述。其他構造未實測。
**預設（比照外部讀取：互動詢問、`-p` 拒絕）：** 頂層子 shell；`cd`／`pushd` 兩次以上；解析失敗、opaque、超過走訪深度；命令名或讀檔運算元含未知變數／`$(…)`；`~user`（現有 `tilde` 會誤判為內部）；`cd` 到未知目錄後的相對路徑；萬用字元展開失敗；同一命令有 `ln` 又有讀檔。
`if`／`for`／`{ }` 不因結構本身詢問（未實測，請 sa 補測 CC，不阻擋派工）。
訊息照 CC 兩型（外部讀取／無法檢查），全文取自實測輸出。

### 各路徑

| 路徑 | 同一判定？ |
|---|---|
| 主會話、串流、`run_in_background` | 是（`tool_call.rs` → `gate_target` → `gate_sync`） |
| 子代理 | 是（讀碼推定，須端到端測） |
| Skill 內嵌 shell | 是（`skill_shell.rs:108-109` 呼叫 `gate_sync`，`NeedsPrompt` 中止整個技能） |
| `excludedCommands`、`dangerouslyDisableSandbox`、沙盒啟用 | 是（判定在包裝之前；ommd 無 sandbox auto-allow） |
| 遠端控制、本機核准者 | 是 |
| `PermissionRequest` 的 `updatedInput` | 重跑閘門；`hook_may_approve` 時放行（同受保護路徑） |
| hooks 命令 | 否（使用者設定，harness 直接執行，不改） |
| `!` 命令 | 執行路徑未找到，swe 開工時確認 |
| agent 型 hook、`Monitor` | 未查證／未找到實作 |

### 改法與 commit

1. **分析器（未接線）：** 新 `config/permission/read_block.rs`（`judge(...) -> Option<Why>`，`Outside`／`Unanalyzable`）、`read_block/{commands,tests}.rs`；`bash_files` 僅開放 `pub(super)`，**不改現有表**（否則 `Read()` 規則跟著變）；`permission.rs`（500 行）只加一行；`config/block.rs` 加 `shell_reads_blocked()`。
2. **接線：** `agent/loop_/block_gate.rs` 加 `shell_read_block`；`tool_permission.rs` 的 `gate_sync` 末尾呼叫。`Deny`／`HookAsk`／`AutoAsk` 不變；其他（含 `Allow`、`Classify`）：可問則 `NeedsPrompt`（不提供「不再詢問」），`dontAsk`、`-p`、`none`／`auto` prompts 一律 `Deny`。
3. **端到端與文件：** `cli/tests/it/sa437_read_block.rs`；`usage.md`；changelog 註明不相容（`-p` 原可執行的命令會被拒）。

### 必過測試（每列對照只差一項；拒絕時斷言外部內容未出現在任何請求）

| 要詢問／拒絕 | 對照（放行） |
|---|---|
| bypass `-p` `cat 外部`（另加 allow `Bash(cat:*)` 仍拒） | 鍵 `false`／內部檔 |
| `(cat in.txt)` | `cat in.txt` |
| PTY 答 No 不執行 | 答 Yes |
| 外部目錄 | 加 `--add-dir` |
| `< 外部`、`$(<外部)`、`done < 外部`、`grep -f 外部`、`source 外部` | 同構造指內部 |
| `find 外部`、`find . -exec cat {} +`、`… \| xargs cat` | `find .`、`-print`、`xargs echo` |
| `cat "$UNSET"`、`cat ~nobody/x` | `cat in.txt`、`cat ./x` |
| 內部連結指向外部；`cat ./*` 含該連結 | 指向內部；無該連結 |
| `cd a && cd .. && cat in.txt` | 單次 `cd` |
| `bash -c`、`setsid` 包外部讀取 | 內部 |
| `ln -s 外部 l && cat l` | 改 `echo ok` |
| PreToolUse hook `allow`、`--permission-prompts auto`、auto 分類器放行、子代理、Skill 內嵌、背景 | 同條件指內部檔 |
| deny 規則仍回 deny 訊息 | 移除後回 read block 訊息 |
| `--permission-prompt-tool` 回 deny | 回 allow 時執行 |

### 先後與衝突

- **SA-050 第 3 批：SA-437 先做。** 第 3 批會把 `reads_blocked()` 改為 `block_reads || restricted`，而設計明定受限模式不管 Bash；故本單另用只看設定鍵的 `shell_reads_blocked()`，第 3 批不得改它。
- SA-050 第 2 批：`block.rs` 3 行文字衝突。存在 `-20262787`、`-20262795` 兩分支，backlog 與 design.md 寫法不一，**請 lead 確認有效者**。
- SA-432：相對路徑應以 shell 目錄解析、圍欄根仍是工作目錄；後合者補測「前一呼叫 `cd` 出界，下一呼叫 `cat rel` 詢問」。
- D-383（`skill_shell.rs`，本單不改只加測試）、SA-434（授權本來就被蓋過，SA-434 補一條測試）、D-275／D-375（僅 `tests/it/main.rs`，與 D-275 的分析器不共用）、SA-415、D-387 不重疊；D-384、SA-346 避開即可。
- SA-019 PR B：旗標生效後 bypass 使用者變多，建議本單先或同版出版。
- 模組：`module-baseline.json` 無相關項；函式 ≤100（`gate_sync` 約 75）。

### 裁決

| 項目 | 預設 | 決定者 |
|---|---|---|
| 直譯器與不認得的命令放行 | 放行、寫明限制 | pm（安全相關） |
| `PermissionRequest` hook、`--permission-prompt-tool` 可核准 | 可以，同 ask 規則（CC 未實測） | pm |
| `if`／`for`／`$(…)` 不因結構詢問 | 是 | lead |
| 受限模式不套到 Bash；沙盒啟用仍詢問 | 是 | lead |
| 套用所有權限模式 | 是（REQ-172 已定） | 已定 |

**不需修：** 本單是規格交付，triage 不改程式。

### Lead（2027-01-01）：SA-437 規格採用；下一項 D-384、D-390

- **SA-050 第 2 批有效的分支是 `SA-050-swe-20262795`**，它已包含 `-20262787` 的兩個 commit。`-20262787` 不再使用。
- lead 裁決：表中屬 lead 的兩項都照預設。直譯器放行、hook 與核准工具可核准，兩項由 pm 裁決。
- 順序：SA-437 先於 SA-050 第 3 批，也先於 SA-019 PR B。
- **下一項，兩份規格，寫在本單：**
  1. D-384：互動 plan 模式的一般寫檔改為詢問，含 `Edit` 與子代理；受保護路徑不交分類器，互動詢問、`-p` 拒絕。它排在 SA-203 之後，請以分支 `SA-203-swe-20262788` 的現況為準，並註明 commit。
  2. D-390：API 錯誤那一筆 `result` 的 `subtype` 照 Claude Code 改為 `success` 加 `is_error: true`。請列出所有讀取舊值的地方（程式、測試、遠端控制、使用說明），並與 SA-420 §3.6 對照，避免兩邊改同一處。

### Lead（2027-01-01）：再下一項 D-391、D-392、D-393（排在 D-384、D-390 之後）

三項都是工具參數與 Claude Code 不一致。Claude Code 的參數清單由 sa 實測後寫進 REQ-250；開工時先看有沒有，沒有就先寫其他部分。路徑簡寫同上。

1. **D-392（`Glob` 的 `path`）：有安全面，單獨一張 PR。** 下列各處目前只看 `pattern`，只改工具本身會讓 `path` 繞過限制：
   - `config/permission/scope.rs:54`、`config/block.rs:260` 與 `:311`、`agent/scratchpad.rs:251`、`agent/tool/glob.rs` 的 `file_use`（`FileUse::Glob { key: "pattern" }`）。
   - hook 輸入與改寫（`post_tool_hook/rewrite.rs`、`response.rs`）、畫面標題（`tool_render/header.rs`）、權限規則的正規化也要逐一核對。
   - 請先定一個共用函式算出「實際搜尋的根目錄與樣式」，各處都用它。寫明 `pattern` 是絕對路徑或含 `..`、而 `path` 又有值時怎麼處理。
   - 必過測試：deny 規則、外部讀取限制、沙箱讀取限制、`HiddenPaths`、受限模式，各測「用 `path` 指向外部」與「用 `pattern` 指向外部」結果相同；對照：指向內部可列出。
2. **D-393（`Grep` 的 `head_limit`、`-i`）：** FR-250-06-01 還列了 `-A`、`-B`、`-C`、`glob`、`type`、`output_mode`、`offset`、`multiline`，請列出全部缺口與建議分批。`path` 在 Claude Code 是選填，ommd 是必填，一併處理。注意會改變模型看到的輸出，要寫不相容事項。
3. **D-391（`Bash` 的前景 `timeout`、`description`）：** 前景逾時自 v0.12.0 起是移入背景，不是終止。請寫明參數、`OMMD_BASH_TIMEOUT_SECS`、`BASH_DEFAULT_TIMEOUT_MS`、`BASH_MAX_TIMEOUT_MS` 的優先順序與上限，以及 `-p`、子代理、裸模式的差異。

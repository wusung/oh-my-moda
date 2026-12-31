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

## 第二批規格（triage；依完成先後）

### D-390：API 錯誤的 `result.subtype` 改 `success`（可派；一張小 PR；產品約 70、測試約 200 行）

讀碼。`cmd/`＝`oh-my-moda/crates/oh-my-moda-cli/src/commands/default/`。CC 2.1.358 實測（HTTP 500／401、斷線、逾時、SSE `error`、部分輸出後中斷）全為 `success`＋`is_error:true`、rc=1（`ommd-sandbox/sa-tmp/sa-413-sf/out/cc-2.1.358.txt:3-23`，沙盒會被刪，請存檔）。

**唯一要改的產生點：** `cmd/print_failure.rs:17-24`。其他（`unchecked_action.rs:18`、`print_stream.rs:150,215`、`print_code_review.rs:96`）、`error_max_turns`、無進展、使用者中斷、用戶端拒絕、`Prompt is too long`／壓縮失敗**不變**。
**算 API 錯誤：** `HttpStatusError`、`StreamApiError`、`TransportError`（含截斷）、`FallbackExhausted`、`InterruptedOutput`、`MaxTokensError`、空回應、回應無法解析／缺 `finish_reason`／輸出上限（後兩類目前是純字串，需加型別）。

**讀舊值、必改：** `tests/it/sa012_output_format.rs:602`、`tests/it/d216_mode_row_api_error.rs:317`、`tests/acceptance/D-107.sh:104`、`D-048.sh:91`（斷言 `!= success`，**搜舊字串找不到**）。遠端控制、hooks、背景、子代理、`scripts/`、CI **沒有讀取端**。

**Commit：** ① 型別（行為不變：`model/src/error.rs` 加 `ResponseError`，`client_timeouts.rs:119`、`chat_completions/client.rs:338,370`、`agent/loop_/empty_response.rs`）→ ② 新 `agent/src/api_error/result_kind.rs::is_api_error`（只 `downcast_ref`、不比文字）；`print_failure.rs` **先**判 API 錯誤再判 `maximum iterations`；測試 `cli/tests/it/d390_result_subtype.rs`；`usage.md:860` 後（註明看 `is_error`）→ ③ 兩支驗收腳本（對舊部署版會 FAIL，lead 排順序或知會 qa）。changelog 由 PM 寫。

**測試**（`json`、`stream-json` 都跑第一列）

| 情境 → 期望 | 對照（只改一項） |
|---|---|
| 500／401 → `success`、`is_error`、rc=1 | 200 → `is_error:false` |
| SSE `error`、部分輸出後斷線、備援全失敗、空回應、壞 JSON | 正常結束／備援成功 |
| `--max-turns 2` 收尾請求 500 → `error_max_turns` | `--max-turns 3` → `success` |
| 無進展 → `error_during_execution` | 第 3 請求改 500 → `success` |
| 錯誤訊息含 `maximum iterations` → `success` | 實際超限 → `error_max_turns` |
| `--json-schema`＋500 → `success`、`structured_output:null` | 連 5 次不符 → `error_max_structured_output_retries` |
| stream-json 兩回合先敗後成：首筆 `success`＋true、rc=0 | 順序對調 rc=1 |

另加 `is_api_error` 單元（含 `.context()` 包裝；純 `anyhow!` 為 false）。

**與 SA-420 §3.6：** 其 PR 3 改同一段 max-turns 判斷；**本單先做**，PR 3 只改第二分支；§8 第 11 點「維持現況」由本單取代（architect 註記）。SA-427（未 commit）同改 `api_error.rs`，兩邊保留、不合併函式。SA-346、D-387、SA-415 僅輕微。
**裁決（預設）：** pm：`/code-review` 與 prompt-too-long 不改（另開 defect／列已知差異）；`api_error_status` 欄位不加（CC 未查）；REQ-012 FR-012-09 補例外。lead：空回應、解析失敗、輸出上限算 API 錯誤。

### D-384：互動 plan 模式寫檔改為詢問（實作約 30～50、測試約 300 行；三 commit）

**硬前置：SA-203 第 3 個 commit（D-378／379）合入後派。** 讀碼基準：分支 `SA-203-swe-20262788` @ `5901e6d67`。`agent/loop_/`、`config/` 同前。

**根因：** `loop_/tool_permission.rs:163-170` 對 plan 寫檔直接 `Deny`（`plan_gate.rs:12-27`），不分互動或 `-p`，早於 allow 與詢問。

**只拿掉拒絕會多出的漏洞：**
1. allow 規則直接放行（`config/permission.rs:450`）→ 放行結果改 `Prompt`。
2. **子代理可免詢問寫主會話計畫檔**（`tool_permission.rs:174` 的 `own_file` 沒擋子代理）→ 加 `!is_subagent`。
3. 遠端核准者可核准寫檔（`remote_control/host_tools.rs:17`）→ 有 `local_approver` 時維持拒絕。
另一現有缺口（讀碼推定）：遠端 plan 寫受保護路徑時 `plan_guarded` 已跳過拒絕，可被遠端放行，本單一併修。

**改法：** `plan_gate.rs` 加純函式 `can_ask`＝非 headless、stdin 是 TTY、無 local_approver、prompts 非 deny。**`headless` 獨立判斷，不可用 `answerable`**（`-p`＋`--permission-prompt-tool` 時它為真）。`gate_sync`（約 79 行）僅 `write`／`edit` 可改詢問；`Deny`、`HookAsk` 不動；主會話計畫檔與 scratchpad 照舊。`offers.rs`、`prompt_answer.rs` 不改。另改 `cli/src/args/help.rs:95-96`、`usage.md:605-606`、REQ-203 FR-203-01／AC-203-01-c／e／f（sa）。
**Commit：** 測試（舊碼紅燈）→ 修正 → help＋usage。

**必過測試（以檔案副作用判定）**

| 不寫入 | 對照（寫入，只改一項） |
|---|---|
| 互動 `write`／`edit`（有無 allow）答 No | 答 Yes |
| allow 下仍出現詢問 | `default` 模式不詢問即寫 |
| deny 規則：不詢問不寫 | 拿掉 deny |
| 子代理 `write` 答 No；子代理寫主會話計畫檔出現詢問 | Yes；主會話直接寫 |
| PTY 內 `-p`；`-p`＋回 allow 的 prompt tool；`--permission-prompts none`；`-p`＋hook allow | 不加 `-p`／非 plan／拿掉旗標／互動 |
| `--permission-prompts auto`、PreToolUse `allow`：仍詢問 | `default` 直接寫 |
| PermissionRequest `deny` | `allow` |
| `.git/hooks/x` 互動 No、`-p` 拒 | 互動 Yes |
| `auto` 啟動後 `/plan` 寫受保護路徑：分類器 0 請求 | 不下 `/plan` 有分類器請求 |
| 遠端 plan（一般與受保護）：核准者未被呼叫 | 遠端非 plan 核准後寫 |
| `NotebookEdit` 維持拒絕 | `default` 詢問後寫 |

另：第一次 Yes 後第二次仍詢問。既有測試 `d314_plan_mode_tui.rs` `d314_write_is_refused_without_a_prompt` 反轉；`protected_paths/tests.rs:120-132` 要設 `headless=true`（否則有 TTY 時失敗）。Bash 寫檔不變（`allow Bash(touch:*)` 在 plan 仍執行，符合 D-314 CC 實測）。
**衝突：** SA-415、D-383、D-387、SA-437 無同檔；SA-434 補一條測試；開放 PR 僅 `usage.md`（#1122 另改 `loop_.rs`）。
**裁決（預設）：** pm：`-p` 受保護路徑目前 hook／prompt tool 可核准，不改（請確認是否符合「`-p` 拒絕」）；互動 PermissionRequest 可核准；`NotebookEdit` 維持拒絕（sa 補測 CC）；不 backport。lead：子代理寫計畫檔互動詢問、`-p` 拒絕；訊息沿用 plan。

**順帶回報 SA-203（交 lead）：** `5901e6d67` 上 `loop_/protected_paths.rs` 的受保護路徑豁免仍直接用 `plan_files()`、未套 `writable_in`，硬連結計畫檔在 `acceptEdits` 等模式可能仍免詢問寫入（未實測）。應在第 3 個 commit 處理。

### Lead（2027-01-01）：D-384、D-390 規格採用；D-391～D-393 的條文已備齊

- D-390 已派 swe-20262788。D-384 等 SA-203 合入後派；遠端 plan 寫受保護路徑的缺口併入 D-384 一併修。
- 硬連結計畫檔的豁免已列入 SA-203 第 3 個 commit。
- REQ-250 已依 Claude Code 2.1.358 實測修訂（67b82347a，證據在 `oh-my-moda/docs/architecture/REQ-250/`），規格以它為準。D-392 加上依 mtime 排序與 100 筆上限；`-p` 預設保留 `Glob`、`Grep`（pm 裁決，與 Claude Code 不同）。
- D-391 請特別寫清楚：前景預設由 30 秒改為 120 秒時，`OMMD_BASH_TIMEOUT_SECS` 是否保留、與 `BASH_DEFAULT_TIMEOUT_MS` 同時設定時誰優先，以及它對現有 `-p` 腳本的影響。

## 第三批規格（triage）

依 REQ-250（`67b82347a`）與 `docs/architecture/REQ-250/` 實測；讀碼 HEAD `3b8530520`，未執行。`A/`、`C/`＝`oh-my-moda/crates/oh-my-moda-{agent,config}/src/`。兩項都排在 **SA-415 合入後**（其 `field_tables_cover_every_tool_schema` 要求每個新參數登記）。

### D-391：`Bash` 前景 `timeout`、`description`（一張 PR；約 220＋350 行）

**lead 三問：**
1. `OMMD_BASH_TIMEOUT_SECS` **保留**，不警告。
2. 與 `BASH_DEFAULT_TIMEOUT_MS` 同設時 **OMMD 勝**。順序：`OMMD`（含 `OMD_`）→ `BASH_DEFAULT` → 120000。上限 `BASH_MAX_TIMEOUT_MS`（預設 600000）；環境值大於上限時上限跟著提高，內建 120000 大於上限則壓到上限。`timeout` 參數為正數時取 `min(參數, 上限)`，否則用預設（`0`、負數、字串視為未給）。
3. **對 `-p` 腳本：** 30～120 秒的命令原本移入背景（`-p` 結束可能被停），現在前景跑完；整體時間可能拉長、模型可要到 600 秒而觸發 CI 逾時；比對 `after 30s`／`limit set by OMMD_…` 的腳本失效；stream-json 超過 30 秒出現 `tool_progress`；裸模式與停用背景者由 30 秒被殺改 120 秒。要維持舊行為：`OMMD_BASH_TIMEOUT_SECS=30`；硬限另設 `BASH_MAX_TIMEOUT_MS=30000`。

**repo 不能設定**這些變數（`C/settings_env/merge.rs` 只採 managed、`--settings`、使用者層）。
**到時：** 互動、`-p`、子代理移入背景；裸模式、停用背景、`sleep` 開頭、Skill 內嵌終止。背景時限不動（前景、背景兩個解析函式）。裸模式也要提供兩個 schema 欄位（`A/tool/bash.rs:236-252` 目前擋掉）。訊息改 `Command timed out after <n>s|ms`（`proc_group.rs:156`、`migrate.rs`）。
**`description`：** 標頭同列接 ` · …` 並截斷、詢問畫面加一列；**不得取代命令**（內容由模型控制），控制字元照現有處理；不寫入拒絕訊息與 debug log。
**Commit：** 解析（未接線，新 `bash/time_limit/foreground.rs`）→ 接線與訊息（新 `bash/foreground.rs`；`invoke` 89 行須抽出）→ 顯示 → 端到端與文件。
**測試**（`cli/tests/it/d391_bash_timeout.rs`，命令用 `echo a; sleep 3`）

| 斷言 | 對照 |
|---|---|
| 停用背景、`timeout=1000` 終止 | 未停用：移背景 |
| `timeout=5` 顯示 `5ms` | 5000 跑完 |
| `MAX=1000` 壓住 20000 | 不設 MAX |
| `DEFAULT=1000` 到時；project 層設無效 | 不設；使用者層生效 |
| `OMMD=60`＋`DEFAULT=1000` 跑完；`OMMD=60`＋參數 1000 到時 | 拿掉 OMMD；不帶參數 |
| 裸模式終止且 schema 有兩欄 | 非裸模式 |
| 子代理帶參數生效 | 不帶 |
| 詢問與標頭有 description；含換行／ESC 仍看得到原命令 | 不帶時畫面同現況 |

### D-393：`Grep`（三張 PR；第一張即滿足 AC-250-06-01／02）

| 批 | 缺口 | 約（實作＋測試） |
|---|---|---|
| 1 | `-i`、`head_limit`（預設 250，0 不限，附提示）、`offset`、`-A/-B/-C/context`、`-n`、`-o`、`multiline` | 250＋300 |
| 2（**排 D-392 後**） | `output_mode`（CC 預設 `files_with_matches`）、`path` 選填、單檔輸出不帶路徑 | 250＋350 |
| 3 | `glob`、`type`、遵照 `.gitignore`／略過 `.git`、mtime 排序（需加 `ignore`、`globset`） | 200＋250 |

**安全（第 2 批）：只把 `path` 改選填會讓 deny `Read()` 失效**——缺 `path` 時 `file_use` 回 `None`（`A/tool/file_access.rs:30-32`），不帶 `HiddenPaths`；`C/block.rs:259`、`C/permission/scope.rs:54`、`A/scratchpad.rs:251`、`A/tool/output_limit/mod.rs:75` 也只看 `path` 鍵。做法：沿用 D-392 的「實際搜尋根」函式，缺 `path` 時閘門一律視為 cwd；`glob`／`type` 只能過濾、不得擴大根；計數、檔名、上下文行都在 `HiddenPaths` 過濾後產生。hook 回應（`A/loop_/post_tool_hook/response.rs:83`、`rewrite.rs:135`）支援三模式。
**測試：** 每個參數一例、對照為不帶；省略 `path`＋deny `Read(secret/**)`：三模式與上下文行都無秘密內容與檔名（移除規則出現）；省略與 `path="."` 在 ask、blockReads、受限模式下判定相同；`glob="../**"` 讀不到外部；`-p` 預設仍含 Grep。
**不相容：** 超過 250 截斷；第 2 批起預設只回檔名、PostToolUse 欄位改變；第 3 批起忽略檔搜不到。
**裁決（預設）：** lead：分三張、加兩個相依、description 同列。pm／sa：Grep 預設照 CC 只回檔名，**AC-250-06-01 要先補 `output_mode:"content"`**（否則與「每筆含行號」衝突）。
**另交 sa：** FR-250-04-01 背景預設 600000 與 REQ-191 衝突（ommd 互動目前忽略背景 `timeout`，不併本單）；REQ-250 §2 第 6 列仍寫 `include`／`exclude`。
**衝突：** SA-432（`bash.rs` `invoke`）、SA-430（子程序環境）與 D-391 依序做；開放 PR 僅文字衝突。

### D-392：`Glob` 的 `path`、mtime 排序、100 筆上限（單獨一張 PR；產品約 240、測試約 420 行）

排在 D-384、D-390 後，**C3 等 SA-415**。AC-250-05-02（不遵照 `.gitignore`）與 `-p` 保留 `Glob`／`Grep` 現行已符合，只補回歸；05-03（`limit`／`sort` 回 `InputValidationError`）納入。

**共用函式（lead 2027-01-01：Grep 省略 `path` 也要能直接用；取代原 `glob_query` 介面）：** 新 `oh-my-moda-config/src/search_root.rs`：

```rust
pub enum SearchKind { Glob, Grep }          // 決定哪個欄位是樣式
pub struct SearchRoot { pub dir: String /* 字面固定目錄；空＝cwd */, pub tail: Option<String> }
pub fn parse(kind: SearchKind, args: &Value) -> Result<SearchRoot, SearchRootError>;
impl SearchRoot { pub fn written(&self) -> String; pub fn root(&self, cwd, home) -> PathBuf; }
```

- **成功一律回一個根，不回 `Option`**：呼叫端不能因缺 `path` 而略過檢查（`file_use` 現在缺 `path` 回 `None`，即 D-393 的繞過點）。
- Glob：`dir`＝`path`＋`pattern` 固定段；Grep：`dir`＝`path`、`tail`＝`None`，**不解析 `pattern`**（它是正規表示式，不可當路徑）；`glob`／`type` 只過濾、不參與算根。
- `path` 缺、`""`、null：`dir` 為空，`root()` 回 `cwd`（Grep 即此情況）；`cwd` 由呼叫端傳 `exec_cwd`。
- 閘門（`scope.rs`、`block.rs`、`scratchpad.rs`、`output_limit/mod.rs:75`）一律走 `root()`，不再直接讀 `path`／`pattern` 鍵。
- C1 就讓兩個工具的閘門都改走它（Grep 仍必填 `path`，行為不變）；D-393 第 2 批只需放寬 schema。
- 測試加：Grep 省略 `path` 與 `path="."` 的 `root()` 相同；Grep 的 `pattern="../x"` 不影響根。

以下 Glob 規則照舊：`path` 一律字面值（含 `*?[` 時跳脫）；`""`／null 同未給。錯誤（工具拒執行、`file_use` 回 `None`，不會沒檢查就執行）：`path` 非字串；有 `path` 且 `pattern` 為絕對或 `~`；**第一個 wildcard 之後含 `..`**。固定段的 `..` 與 `path` 合併做詞法正規化。指向外部的連結 `path` 視同外部。

**`**/../x/*`：** 讀碼上閘門判為目錄內而 `glob` crate 照字面走 `..`。**我以部署版 `1ff1828ae` 實測五種 `**/../…` 寫法，皆回空清單、未列出外部檔名**（閘門確實沒詢問；`ommd-sandbox/triage-d153/{s392.py,s392b.out,s392c.out}`）。故為**加固**，非現行漏洞；拒絕規則仍建議做。

**要改：** `permission/scope.rs:53-62`、`block.rs:260,311,21`＋`block/fence.rs:69`（刪 `glob_root`）、`scratchpad.rs:247-260`、`tool/file_access.rs`（`split_glob` 移入共用；原無 `path` 行為不變）、`tool/glob.rs`、`post_tool_hook/response.rs:79`、`tool_render/header.rs:79`、`permission_rules/param.rs`（`Glob(pattern:)` 同比 `written()`）、usage。

**順序固定（防洩漏）：** 列舉 → 濾 `HiddenPaths`／`read_fence` → 只留檔 → 計總數 n → mtime 排序（舊在前，同時間依路徑）→ 取 100。**過濾前計數或截斷，可用 `secret/a*`、`secret/ab*` 逐字試出被擋檔名。** 提示放 `notice` 欄、不混入 `files`，文字照 `cc-2.1.358-schema.txt:163`。
**Commit：** C1 共用函式＋閘門＋工具（**不可拆**）→ C2 排序、上限、拒多餘參數（`additionalProperties:false`＋`validate_args`）→ C3 `param`／`header` → C4 端到端與 usage。
**不相容：** 順序改變、上限 100、不列目錄、多餘參數被拒、wildcard 後 `..` 被拒。

**必過測試**（`cli/tests/it/d392_glob_path.rs`；每列比 `{path:外部,pattern:"*"}` 與 `{pattern:"外部/*"}` 結果相同、外部檔名不出現在請求；對照：指向內部可列）：deny 目錄與單檔、blockReads（含 bypass，子行程）、Manual `-p`、`denyRead`、`--restricted`、`Glob(pattern:)` deny、內部連結指外部、scratchpad 豁免、「不再詢問」規則。
排序上限（`set_modified`，名稱序與時間序相反）：100 無提示；101、150 取最舊 100 附提示；150 可見＋20 deny（最舊）提示仍 150／50；**90 可見＋20 deny：無提示**；`secret/a*` 與 `z*` 輸出相同；`limit`／`sort` 回錯。單元：各錯誤情況、`path` 含 `[1]`、`path="a/b"`＋`../*` 時 deny `a` 生效。
**衝突：** SA-437（`block.rs`、usage，不同段）、SA-050 第 2 批輕微、**第 3 批須用 `search_root`**；SA-432 後 `Glob` 預設根要跟 `exec_cwd`。
**裁決（預設）：** lead：三條錯誤情況、比 `written()`、不列目錄（sa 補測 CC）。pm：不套 sandbox `denyRead`（sa 實測）、輸出沿用相對路徑。
**另登（不納入本單）：** CC 的 `*.txt` 會遞迴、ommd 不會（FR-250-05-04，sa 補條文立缺陷）；`ask Read()` 命中的檔名從 cwd `**/*` 會列出而不詢問（CC 未查證）；`REQ-016-tools.md:92` 與 `:174-175` 矛盾。

### Lead（2027-01-01）：D-392 規格採用，第二批全部收下；下一項 SA-438、D-381

- D-392 的 lead 裁決都照預設，派工單為 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-392-lead.md`。
- **下一項（規格見本節末的「第四批規格」）：**
  1. SA-438：略過權限模式首次啟用的責任確認，以及 `--bg` 時的行為（`docs/architecture/SA-019/design.md` 的 G8）。請寫明確認紀錄存放位置、專案層設定不得代為確認、非互動與背景會話如何處理，並與 SA-019 PR B 的先後。
  2. D-381：`--plugin-dir` 可重複給定。小單，列出目前只取一個值的所有位置，以及同名外掛時誰優先。

## 第四批規格（triage）

### D-381：`--plugin-dir` 可重複給定（小單，可派；產品約 30～40、測試約 150 行）

讀碼 main `a97af6fc9`；部署版實測給兩次 → `cannot be used multiple times`、rc=2。`cli/`、`agent/`＝`oh-my-moda/crates/oh-my-moda-*`。

**只取一個值的位置：** `cli/src/args.rs:65-67`（改 `Vec`＋`ArgAction::Append`，**不加 `num_args=1..`**，會吃掉 prompt）、`commands/default.rs:112,116-123`（**全部預檢完才載入**）、`:333-341`、`interactive/plugins.rs:17-25`、**`setup.rs:505-517`（受保護路徑要全部登記，否則模型可改第二個目錄的 hook）**、`args/launch_paths.rs:82-84`（`--bg`／`--worktree`／respawn 逐一檢查，訊息格式不變，`d268_settings_path.rs:211` 逐字比對）、`:160`（逐一絕對化）、`agent/src/plugin.rs:21` 註解。背景 worker 原樣轉 argv、respawn 重新解析，型別改完即生效；無 env／settings 可加目錄，本單不得新增。
**範圍更正：** main 上外掛只載 skills 與 hooks；MCP（SA-384 進行中）、agents、commands 只警告。

**同名優先（沿用現行）：** 命令列依序 → `--plugin-url` → 已安裝。同名外掛：**先給者**跑 hook，後者 hook 略過並警告，其不同名 skill 仍載入；不同外掛同名 skill：後者整個略過（連 `b:foo` 都沒有，疑不合 AC-291-16，建議另登缺陷）。CC 同名時跑哪一個未驗。

**Commit：** 型別＋全部使用端＋測試（`cli/tests/it/d381_plugin_dirs.rs`）→ 註解與 usage。`default.rs::run` 在基準 215 行，不得增長。

| 測試 | 對照（只改一項） |
|---|---|
| `-p` 給目錄＋zip，skill 與 hook 皆生效 | 拿掉第二個旗標 |
| 第二個不存在：exit 1、訊息含它、0 請求 | 改為有效 |
| 同名外掛只跑先者、警告一次；同名 skill 先者勝 | 只改第二個名稱 |
| `acceptEdits` 寫第二個目錄被拒 | 不帶該旗標則放行 |
| `--bg --worktree` 兩個相對路徑都載入，respawn 後仍在 | 第二個不存在不啟動 |
| `--safe-mode` 兩個不存在路徑可執行 | 無 safe-mode exit 1 |
| 互動（PTY）載入兩個 | 只給一個 |

**衝突：** **排在 SA-384 後**（`default.rs`、`interactive.rs`、`plugin.rs`）；#1122、#1097 文字衝突；**SA-421 的重啟 argv 絕對化要處理每一個 `--plugin-dir`（含 `=` 寫法）**。
**裁決（預設）：** pm：命令列先者勝、不支援 `--plugin-dir A B`、`--plugin-url` 重複另登。lead：同一路徑給兩次不去重。

### Lead（2027-01-01）：D-381 規格採用

- 排在 SA-384 之後派。同一路徑給兩次不去重，由同名外掛的規則處理並警告。
- 受保護路徑登記與型別修改必須在同一個 commit。
- SA-421 派工時，重啟參數要逐一處理每個 `--plugin-dir`，含 `=` 寫法；lead 會寫進它的派工單。
- 「不同外掛有同名技能時，後者整個略過」疑不符 AC-291-16，請 pm 登錄後由 sa 核對。

### SA-438：bypass 首次責任確認與 `--bg`（REQ-411 定稿後已改；可派時點：SA-019 PR B 之後、同版出；約 850～950 行含測試）

**定稿差異（以 REQ-411 ebd87e7b4 為準；下文與本段衝突時本段優先）：**
- `--bg`：**三個旗標**任一且無同意 → exit 1、不建紀錄與 worktree（FR-411-06）。**僅使用者層 `defaultMode`** 要求 bypass → **照常啟動、忽略 bypass**、工作階段顯示提示（FR-411-07，取代下文「拒絕」）。
- managed 的字串 `"true"` **接受**（OQ-3，取代下文「仍問」）。
- `--setting-sources` 不含 `user`：只顯示同一個框，**不另印第二則訊息**（OQ-4）。
- `respawn`：停舊行程**之前**檢查，不通過保留舊行程（OQ-2，同下文）。
- 解除條件「sa 寫 REQ＋PTY 實測」已滿足；全文、預設與結束碼照 REQ-411。
- 測試改列：`--bg` 僅 `defaultMode`、無同意 → 有紀錄、非 bypass（bypass 才放行的寫入未發生）、有提示／對照：使用者層加同意鍵後為 bypass；managed `"true"` → 不問／對照：值改 `"yes"`（REQ 未列，預設仍問）；刪掉 `--setting-sources` 第二則訊息那列。
- D-397（attach 沿用模式）讀紀錄中的 bypass 時走同一檢查；兩單同改 `respawn.rs`，後合者 rebase。

讀碼，未執行。**解除條件：** sa 寫 REQ（含下列實測），pm 裁決末表。**排在 SA-019 PR B 之後、同版出**（PR B 前置 D-387、SA-050 第 2 批）。`cli/`、`config/`＝`oh-my-moda/crates/oh-my-moda-*`。

**現況：** 無任何同意紀錄或對話框；旗標或使用者層 `defaultMode` 直接生效。會話中切不到 bypass；子代理沿用父模式；遠端工具降為 Manual。
**CC（2.1.358 執行檔靜態字串與 changelog，版面／結束碼未實測）：** 有責任對話框；`--bg` 未接受即拒（`--bg with bypassPermissions requires accepting the disclaimer first…`）；背景會話不認只存在 local 或 `--settings` 的同意。**sa 要以未預置任何同意鍵的 PTY 實測**全文、預設、No／Esc 結束碼、各層是否採信、與信任框順序、非 TTY、`--bg`／`respawn`（既有探針預置了鍵，不能當依據）。

**紀錄：** 使用者設定鍵 `skipDangerousModePermissionPrompt`（布林 `true`）。寫固定 `$HOME/.ommd/settings.json`（**不可用 `writable_settings_path()`，會寫進專案檔**）；鎖＋未變更才覆蓋、保留他鍵、新檔 0600、連結寫到目標、壞 JSON／懸空連結不覆蓋只本次有效。直接讀檔，不經設定合併。

| 可否代為確認 | 通道 |
|---|---|
| 可 | 使用者層 `~/.ommd`、`~/.claude` 的 settings；managed（`OMMD_MANAGED_SETTINGS_FILE` 僅系統檔不存在時） |
| 否 | project 各檔、`settings.local.json`（repo 可提交）、`--settings`／`OMMD_SETTINGS_FILE`、任何設定檔 `env`、環境變數、`~/.claude.json` 舊鍵、背景紀錄與 argv |

殘留風險：受信任專案的 `env.HOME` 或 hooks 可影響巢狀 ommd／寫檔；bypass 下模型可寫使用者設定（Manual／acceptEdits 下為受保護目錄）。

| 情境 | 行為 |
|---|---|
| 互動 TTY | 未接受顯示，預設 No；No→1、Esc→0；位置：信任判定後、worktree／hooks／MCP／請求前 |
| `-p`、stream-json、非 TTY、遠端控制、子代理、一般子命令 | 不要求 |
| `--bg` 啟動端 | 未接受印訊息、exit 1，不建紀錄與 worktree |
| worker／`respawn` | 再查一次；respawn **在終止舊行程前**查 |
| 停用 bypass、受限、root 拒絕 | 不顯示，走既有拒絕 |
| 未來會話中切換（含 `--allow-…`） | 切換點必須查同意（寫進該任務 AC） |

**改法：** 新 `config/src/bypass_consent.rs`、`cli/src/setup/bypass_consent{.rs,/dialog.rs}`；`workspace_trust` 對話框改可共用；`main.rs:150` 同行接（197／200，不淨增）；`background/respawn.rs:93-99`。用 PR B 的 `requested`＋`apply_gate`，**不可呼叫 `apply`／`gate_notice`**（會吃掉後續閘門警告）。不動 `interactive.rs`。
**Commit（一 PR）：** config 讀寫 → 對話框共用（行為不變，`d114_dialog` 證明）→ 接線＋既有測試預置＋端到端 → 文件。

**必過測試**（`cli/tests/it/sa438_bypass_consent.rs`，隔離 HOME）

| 斷言 | 對照 |
|---|---|
| 首次出現、Enter→1、0 請求、不寫檔 | 使用者層預置 `true` |
| Yes 寫入、第二次不問 | No 第二次仍問 |
| 八個專案／local 檔與 `--settings` 放 `true` 仍問 | 同內容放使用者層 |
| 專案 `env` 改 `HOME` 等指向含 `true` 的檔仍問 | 啟動環境 `HOME` 指向該處 |
| managed `true` 免問 | 字串 `"true"` 仍問 |
| `-p` 免同意 | PTY 互動出現 |
| `--bg`（旗標或使用者 `defaultMode`）拒絕、無紀錄與 worktree | 預置 `true`；`defaultMode` 放專案層不為 bypass |
| `--setting-sources project` 印第二則訊息 | 含 `user` |
| 移除鍵後 `respawn` 失敗、舊 pid 在 | 不移除 |
| 停用鍵不出現；對話框停住時無 hook／MCP／請求 | 移除停用鍵；選 Yes 後出現 |

**衝突：** SA-019 PR B 先；SA-050 第 2 批（`setup.rs`、`respawn.rs`、`daemon.rs`、`trust.rs`）先；D-358 rebase；SA-220（`main.rs`）。`tests/acceptance/SA-051.sh:298` 需 qa 預置；本機 `swe-ommd` 以 bypass 啟動，**部署前確認使用者層該鍵為 `true`**（只查到鍵名存在，未看值）。
**行為影響（changelog）：** bypass 使用者首次互動會被詢問；`--bg`＋bypass 未接受即拒，容器與腳本要預置。
**裁決（預設）：** pm：`--settings`、local 不算（比 CC 嚴，須記理由）；非 TTY 視同 `-p`；`--permission-prompts auto`、沙箱環境變數不另處理；不讀舊鍵。lead：寫 `~/.ommd/settings.json`。另發現 `attach` 不沿用背景會話權限模式（另登，先請 sa 實測 CC）。

### Lead（2027-01-01）：SA-438 草案採用（維持 Blocked）；第三批

- SA-438：等 sa 寫 REQ 與 PTY 實測，排在 SA-019 PR B 之後、同版出。寫入 `~/.ommd/settings.json` 採用。部署前確認使用者層同意鍵一事，由 lead 列入 SA-019 PR B 的部署檢查，不讀取設定的其他內容。
- **第三批規格，依序：**
  1. D-396（PM 已改 Pending Medium，建議接在 D-381 後）：不同外掛有同名技能時，兩個「外掛:名稱」都要可用；裸名在 `Skill` 工具回錯並要求全名，使用者輸入 `/名稱` 時取第一個。依據 REQ-291 AC-291-16b（e4e10b97c）。注意技能清單、deny 規則與 hook matcher 以哪個名稱比對，以及與 SA-384、D-381 的先後。
  2. SA-122：`PreSkillShellCommand` hook。D-383 正在改同一段（`skill_shell.rs`），請以分支 `D-383-swe-20262775` 為準。
  3. SA-138：hook 長時間執行時的進度訊息（`-p`／SDK，每 30 秒）。
  4. SA-170：結束時印出接續會話的提示。
- 條文不足或沒有 Claude Code 實測依據的，先列出要 sa 補的項目，不要自行推定。

## 第五批規格（triage；依完成先後）

### D-396：不同外掛的同名技能都可用（單一 PR 兩 commit；產品約 70～90、測試約 220 行）

讀碼 main `ff3e0fb3c`。`agent/`、`cli/`、`config/`、`hooks/`＝`oh-my-moda/crates/oh-my-moda-*/`。**順序：SA-384 → D-381 → D-396。**

**派工前要裁（pm）：** `REQ-311-plugin-hooks.md:102` FR-311-03「技能同名只略過衝突的技能」與 AC-291-16b 衝突。預設：FR-311-03 只適用**同名外掛**（因此推翻 D-092「已安裝的同名技能略過」，裸名 `/名稱` 命令列者優先）。

**根因：** `agent/src/plugin/loading.rs:129-142` 以裸名去重；`slash_commands.rs:118-132` 重名 `bail`；`skill_catalog/mod.rs:123-133` 裸名歧義只回 `None`；`/dup` 查不到時落到舊執行路徑（`slash_commands/top_level_skill.rs:42-47`，跳過代換與內嵌命令），**只改 `loading.rs` 就會踩到**。

**名稱比對（都不改）：** 清單與權限提示用全名 `外掛:技能`；deny／ask 比全名、呼叫名、別名、裸名（`config/src/skill_rules.rs:30-40`）；allow 只認全名與呼叫名；hook matcher 只比工具名 `Skill`。
**安全：** deny `Skill(dup)` 兩個都擋；裸名歧義直接回錯、不載入。**原本被丟掉的技能現在可呼叫，其 `allowed-tools`／內嵌命令會生效**（changelog）。既有缺口（不在本單）：使用者輸入 `/名稱` 完全不套 `Skill` deny／ask。

**改法：** `skill_catalog/{mod,sources}.rs` 加 `plugin_order`、`ambiguous()`、`resolve_typed()`（`resolve()` 不改）；`tool/skill/{messages.rs,skill.rs:93-99}` 訊息照 AC（`Unknown skill: dup. Several skills match that name: alpha:dup, beta:dup — invoke one by its full name.`）；`top_level_skill.rs:44`；`subagent/preload.rs:84-89`；`loading.rs` 只略過同名外掛（抽 helper，`load_plugin_inner` 上限 100）；`slash_commands.rs:128`（776／800）；`plugin.rs:23-24` 註解。
**Commit：** 目錄、訊息、`/名稱`、preload（行為幾乎不變）→ 解除跨外掛略過＋整合與舊測試。

| 測試（`cli/tests/it/d396_plugin_same_skill.rs`） | 對照（只改一項） |
|---|---|
| 清單有 `alpha:dup`、`beta:dup`，各載自己內容 | 第二個外掛改名 `alpha`：一筆＋警告 |
| `Skill("dup")` 回完整訊息、內文未送出 | 第二個技能改名 `other` |
| `/dup` 載第一個；`/beta:dup` 載 beta | 對調 `--plugin-dir`；改打 alpha |
| deny `Skill(dup)` 擋兩個 | 規則改 `alpha:dup`：beta 可 |
| allow `Skill(dup)` 不放行 `beta:dup` | 改 `Skill(beta:dup)` |
| 使用者技能 `dup` 勝出 | 移除後歧義 |
| subagent `skills:[dup]` 警告不預載 | 改全名 |

舊測試要改：`cli/src/session_plugins/tests.rs` `already_loaded_skill_wins_over_registry`、`tests/it/sa348_load_hooks.rs:194-213`；qa 更新 `tests/acceptance/D-101-collision.sh`、`D-092.sh:148-164`。
**衝突：** SA-384 改同一函式（+38 行）；#1097 改 `slash_commands.rs`；D-383 無重疊。
**要 sa 補 CC 實測（括號為暫行預設，非推定事實）：** 順序反轉時訊息名稱序（依載入序）；`disable-model-invocation` 是否算歧義（算）；subagent 歧義行為（不預載並警告，屬行為改變）；已安裝混合時 `/dup` 取誰；第一個 `user-invocable:false`（拒絕）；`/名稱` 是否受 `Skill` deny；hook 的 `tool_input.skill` 是原字串或全名（原字串）；`--bare` 下 `/beta:dup`。

### SA-170：結束時印接續提示（可派；小單，單一 PR；產品約 40～50、測試約 180 行）

讀碼 main `9d59f99ba`。**依賴已解除**（SA-010 2027-01-01 驗收 Done）。**排在 PR #1122（SA-346 SessionEnd）後。** REQ-170 的現況描述過期（離開路徑在 `cli/src/interactive.rs:206-209,364-365,419-431`）。

**改法：** 新 `cli/src/resume_hint.rs`（`line(env, id)`／`print`，`let _ = writeln!`）＋`resume_hint/tests.rs`、`lib.rs`；`interactive_loop` 回 `Option<Uuid>`＝`current.id.filter(!no_session_persistence && !background)`（**用 `current.id`**，`/clear`、`/resume`、fork 後會變）；`commands/default.rs:306-307` 在 SessionEnd 與 `tasks::stop_all()` 之後印（hint 須為最後一行）；usage。**`interactive_loop` 197 行＝基準，不可增行**（合併 `:69-70` 抵銷）。
**安全：** 只印通過白名單的名稱與 UUID，不印 session name；設定檔 `env` 同名鍵已擋（`config/src/settings_env/blocked.rs:44`）。
**Commit：** 模組＋單元 → 接線＋整合（`cli/tests/it/sa170_resume_hint.rs`）→ 文件。

| 測試 | 對照（只改一項） |
|---|---|
| `/exit`、`/quit`、EOF 印 | `--no-session-persistence`；`-p` 不印 |
| env=`mytool` | 未設為 `ommd`；`my tool`、`my;rm`、`-tool`、`a/b`、空、含 ESC、尾端換行皆回預設且結束碼同 |
| user／project／managed `env` 無效 | 行程環境有效 |
| `/clear` 後印新 id | 不 `/clear` |
| 不持久化下 `/resume` 後不印 | 拿掉旗標 |
| stdout 關閉不 panic、結束碼同 | 不關 |

另驗 id 對應到存在的會話檔、無額外模型請求。
**要 sa 補證據（暫行預設，不代表 CC 行為）：** `\w` 是否含非 ASCII（只收 ASCII）；裸 `exit`／`quit`、連按 Ctrl+C／D、空會話、管線 stdin（都印）；`--bg`（不印）；teleport 印哪個 id（目前值）；非 TTY stdout（照印，OQ-1）。
**衝突：** #1122 先；#1097、#1108、SA-384 文字衝突（後者重量函式行數）。

### SA-138：hook 長時間執行送 `tool_progress` 心跳（可派；產品約 100＋刪約 150、測試約 250 行）

讀碼 `e03dc6176`。`agent/`＝`oh-my-moda/crates/oh-my-moda-agent/src/`。

**現況：** 只寫 debug log 且帶 hook 命令（`oh-my-moda-hooks/src/hook.rs:472-476`）；每個 hook 各自計時（`hook.rs:431-447`、`http.rs:65,77-83`，違反 FR-129-02）；啟用看 `OMMD_NONINTERACTIVE` 而非輸出格式。
**設計：** 做在 agent 層，泛化 `loop_/tool_progress.rs` 的 `Heartbeat`，新增 `hook(event, parent, session_id, is_subagent, work)`，**每次事件派送一個計時器**包整個 `run_*`；僅 stream-json 啟用（`retry_event::ENABLED`）；子代理不送。`tool_use_id`＝`hook-<事件>-<parent>-heartbeat-<n>`；事件建構拿不到命令／stdin／stdout（FR-129-04）；`writeln!` 忽略錯誤、不用 `println!`；`tokio::time::Instant`＋`MissedTickBehavior::Delay`。
**派送點（`agent/loop_/`）：** 送：`pre_tool_hook.rs:136-147`、`post_tool_hook.rs:128`、`permission_request.rs:161`、`stop_hook.rs:77`、`prompt_hook.rs:124`、`pre_compact_hook.rs:16`。不送：`SessionStart`、`Interrupt`、`SessionEnd`、`SubagentStop`。`UserPromptSubmit` 已在 `init` 後，FR-129-09 只補測試。
**Commit：** ① 心跳（含 `agent/Cargo.toml` dev tokio `test-util`、`cli/tests/it/sa138_hook_heartbeat.rs`、usage）→ ② 純刪除舊逐 hook 心跳（`hook.rs`、`http.rs` 與呼叫端；**等 PR #1122 合入**，否則另開 PR）。

| 測試（間隔用 `OMMD_TOOL_HEARTBEAT_MS`；單元用 paused time） | 對照（只改一項） |
|---|---|
| 75 秒：30、60 各一 | 2 秒：0 |
| timeout 40：1 則 | 無 timeout 80：2 則 |
| 寫入失敗 work 照回 | 正常收到 |
| `PreToolUse` e2e 有 `hook-…` | 間隔大於 hook 時間：無 |
| 兩個 1.3 秒 hook、間隔 2000：恰 1 | 逐 hook 計時會 0 |
| `Stop` 在 `init` 與 `result` 間 | 無 hook |
| canary 不在心跳行 | hook 紀錄有 canary |
| `text`／`json` 無 | stream-json 有 |
| 子代理 hook 無 `hook-` | 主對話有 |

過濾一律用 `hook-` 前綴。AC-129-03（45 秒）、04 由 qa 用真實間隔驗。
**衝突：** SA-122（新派送點後合者補包）、SA-413 同；SA-420、D-390 僅 `tests/it/main.rs`、usage。
**裁決（預設，lead）：** agent 層；沿用環境變數；舊 debug 心跳刪除。
**要 sa 補（不推定）：** `PermissionRequest`／`PostToolUseFailure` 是否送與 parent；`SubagentStop`（暫不送）；`PreCompact`（暫送）；`async:true`（FR-129-10 寫不送，但 ommd 同步執行，暫送）；SA-413 新事件與 `PreSkillShellCommand`；SA-420 背景通知回合在 `result` 後觸發 `UserPromptSubmit` 的事件順序（可能違反 FR-129-09）。

### SA-122：`PreSkillShellCommand` hook（**建議 sa 先補 CC 實測再派實作**；M：產品約 300、測試約 400 行；一 PR 三 commit）

讀碼 `D-383-swe-20262775` @ `0bb435dab`（**D-383 合入為前置**）。`agent/`、`hooks/`、`config/`＝`oh-my-moda/crates/oh-my-moda-*/src/`。

**事實：** CC 有此事件（`cc-changelog.md:2241`，2.1.332），**CC 實測沒有找到**（`D-196-spec-sa.md:62`）。PR #389 是別的功能（`/mcp` 列），與本 hook 無關。現況在 `config/settings/hook_events.rs:41` 的 `UNSUPPORTED`，只警告不執行。
**為何要先測：** 使用者會直接搬 CC 的 hook；欄位名不一致時讀到空值而放行，等於把關失效。
**要 sa 補：** stdin 欄位名與型別；決策協定（exit 2、`permissionDecision`、`decision`、`updatedInput`、`continue`）；matcher 與 `if`；exit 1／逾時／壞 JSON 的預設；拒絕是跳過單一命令或整個中止、代入文字、`-p` 結束碼；與權限判定先後、多命令是否交錯；觸發範圍（斜線、`Skill`、`-p`、命令、外掛、子代理、內建、managed）；未信任專案層是否執行；與 `UserPromptExpansion`／`Submit` 先後。**REQ-113：** FR-113-07、AC-113-05 不適用建議刪；NFR-113-02 與 `transcript_path` 可能衝突。

**暫定（原則：只能拒絕；實測後覆寫）：** hook `allow` 只等於不反對；exit 2／`deny`／`block` 拒絕；`ask`、`defer`、`updatedInput`、`continue:false` 拒絕該命令；其他非零、逾時、無法啟動、非 JSON 拒絕（明寫 `onFailure:"continue"` 才放行）；`prompt`／`agent` 型一律拒絕。拒絕代入固定標記，技能照送。
**順序：** 停用／未信任走現有 `shell_not_run`（不觸發）→ `judge_shell` 判全部（不准即中止、不觸發）→ **所有 hook 跑完** → 才執行放行的命令（避免前一命令改掉 hook 腳本）。
**接點：** 內嵌命令全匯到 `agent/loop_/skill_shell.rs` `skill_content`（`Skill`、互動 `/名`、`-p`、預載、外掛皆然）；`skills::execute_skill` 不做展開、不觸發。

**Commit（不可分開合入）：** C1 hooks crate `hook/pre_skill_shell.rs`＋測試 → C2 接線（`loop_/skill_shell/hook.rs`）、移到 `SUPPORTED`、**載入端 fail-closed**（本事件 hook 格式錯誤被移除，或 `disableAllHooks` 非布林時，內嵌命令一律不執行；`hook_on_failure.rs` 加 `Unset`）→ C3 `file_path`／`line_number`、usage、changelog。外掛壞 hook 是否同樣丟棄未查（`agent/plugin/hooks/`）。

| 測試（`cli/tests/it/sa122_preskill_hook.rs`，`touch ran`／hook 寫 `fired`） | 對照（只改一項） |
|---|---|
| 拒絕：`ran` 無、`fired` 有 | hook 放行 |
| 無 `allowed-tools`、hook `allow`：仍不執行 | 加 `allowed-tools` |
| 權限拒絕：`fired` 無 | 准許 |
| exit 1、逾時、純文字、`ask`、`updatedInput` 拒 | `onFailure:"continue"`／空輸出 |
| `type:"prompt"`、壞格式項目：拒 | command 放行／修正欄位 |
| 壞項目＋`disableAllHooks:true` 照跑 | 移除該鍵 |
| 兩命令只拒第二 | 全放行 |
| 第一命令改寫 hook 腳本，第二仍被原 hook 拒 | 一開始放行 |
| 六條路徑各拒絕 | 各改放行 |
| 停用／未信任不觸發 | 解除該條件 |

**衝突：** SA-434 同改 `judge_shell`（本項先行衝突小）；SA-424 需定各技能 hook 是否全部先跑完；SA-437 不重疊（其詢問不得被本 hook 核准）；SA-413、PR #1122（`hook_events.rs`）後 rebase。
**裁決（預設）：** lead：等實測才派實作（sa 可立即開測）、壞 hook 停用內嵌命令、C3 做。pm：只拒該命令、內建技能觸發、理由不給模型、刪兩條 REQ 條文。**知悉：** 專案層 `disableAllHooks:true` 會關掉使用者的把關 hook（REQ-167 AC-167-13 既定）。

### Lead（2027-01-01）：第三批全部採用；第四批

- D-396、SA-138、SA-170 已寫成派工單。SA-122 採用你的建議，等 sa 實測後才派；三項的補測清單已彙整給 sa（`/home/ubuntu/Workspace/oh-my-moda/handoff/CC-PROBE-20270101-sa.md`）。
- **第四批規格，依序：**
  1. SA-363 第一批（圖片與 PDF 的 `Read`，REQ-321）：無前置。OQ-1 的端點能力只寫實測步驟，不要自己對 moda 送請求。注意檔案大小上限、`Read` 的 deny 規則與外部讀取限制都要適用。
  2. SA-352（MCP 提供的 prompt 命令）：注意伺服器提供的文字要視為不可信內容。
  3. SA-140、SA-144、SA-145（外掛版本範圍、選用相依、`validate` 清單）：先說明能否合成一張 PR，以及與 SA-384、D-381 的先後。
  4. D-376（`ommd purge` 處理自動記憶）：purge 屬刪除操作，只讀碼，不執行任何 purge；測試規格要求刪除目標與 HOME 都在暫存目錄內。

### Lead（2027-01-01）：第四批補一項

- SA-440 的條文已備齊（REQ-250 5.3.1，FR-250-03-10～12，d66473482）。排在第四批的 SA-363 之後。注意與 D-338（未讀先改）、D-346 的先後，以及「詢問期間路徑被換成連結要拒絕」必須在實際寫入前重查。

## 第六批規格（triage；依完成先後）

### SA-440：詢問停留期間目標被換（兩張 PR；PR1 約 300＋400、PR2 約 100＋200 行）

讀碼 main `895c85d36`（行號請複核）。`agent/`、`config/`＝`oh-my-moda/crates/oh-my-moda-*/src/`。
**順序：D-375（硬相依）→ PR1 → D-338 → PR2。**

**缺口：** `agent/tool/write.rs:59,63` 跟隨連結；`edit.rs:69,72` 讀寫各開一次；`notebook_edit.rs:67,87` 寫前重新 `canonicalize`；`loop_/file_gate.rs:83-101` 只重驗 deny／worktree。`replace_if_unchanged` 與 D-375 的 `in_place::overwrite` 都跟隨連結，**不可當防線**。
**設計（不在核准點加檢查）：** 判定時記 pin `{literal, resolved, (dev,ino)}`（`AgenticLoop` 表，**同路徑以第一次為準**，hook 改寫後第二次詢問也涵蓋；`tool_call.rs:53` 原行替換，`process_tool_call` 已滿 100 行）；寫入時新檔 `config/file_update/pinned.rs`：重解析比對 → 逐層 `openat(O_DIRECTORY|O_NOFOLLOW)` → 末層 `O_NOFOLLOW|O_NONBLOCK`、不帶 `O_TRUNC`、新檔 `O_EXCL` → `fstat`（`nlink>1` 且非 pin 者拒、FIFO／socket／block 拒、char device 直接寫）→ **同一 fd** 讀算寫。解析與詢問時相同的連結照常寫。
**涵蓋：** `write`、`edit`、`NotebookEdit`；所有核准管道（TUI、hook、prompt tool、遠端、子代理）因匯合於工具寫入而自動涵蓋。不涵蓋計畫檔（寫在詢問前）、memory、Bash、MCP。
**Commit：** PR1：`pinned.rs`＋單元 → 接線＋三工具＋整合＋usage。PR2：與 D-338 讀取紀錄 hash 在同一 fd 比對（**請 D-338 把驗證寫成吃 bytes 的函式**）→ AC-250-03-10 測試。

**注入（無產品開關）：** `-p` 用 `PermissionRequest` hook 先換檔再回 allow；TUI 用 PTY 等選單出現後換檔；prompt tool 用 stub MCP。
**測試**（`cli/tests/it/sa440_target_swap.rs`，以檔案判定；每列對照＝不換或詢問前就是該狀態 → 寫入）：目標換成外部連結（三工具）、父目錄換連結、新檔位置出現懸空連結、換成專案內另一檔的連結、換成外部 hard link → 全拒且外部不變、輸出不含外部內容；刪檔（`write` 重建、`edit` 錯）；改名換一般檔與詢問中新建同名檔 → 寫入；管道矩陣；`updatedInput` 改到 `b` 後在第二次詢問換 `b`。PR2：內容改 → `Write` 拒；`Edit` 改別行兩處都在附 `note`、`old_string` 消失不寫；`write` 後 `edit` 不誤報。
**衝突：** D-375 先；D-338 同改三工具與 `file_gate`；D-346、SA-203、D-384 不同檔（後合者加跑一例）；SA-437 未查。
**裁決（預設）：** pm：hard link 拒絕納入（REQ 未列、CC 未測）；`NotebookEdit` 內容變更比照 `Write` 拒絕；`replace_all` 套到新內容附 `note`。lead：拒絕算一般工具錯誤；詢問時無法解析則寫入拒絕；計畫檔小空窗另記。
**殘留（寫 usage）：** 開檔後父目錄被搬走會跟著寫；換成另一真實目錄照寫；外部行程原地改內容 PR2 也擋不完。

### D-400：`webfetch` 詢問缺 `Fetch from <主機>`（可派；小單，產品約 10～20 行、測試約 80 行，一 PR 一 commit）

讀碼 main `2be7ed23c`。`agent/`＝`oh-my-moda/crates/oh-my-moda-agent/src/`。
**根因：** `agent/approval_prompt/dialog.rs:125-153` `render` 不用 `summary`；只有文字詢問 `approval_prompt.rs:67-72` 有。本機與遠端核准（`loop_/local_approval.rs:39`）走同一 `render`，一併缺。
**改法：** `render` 在標題列下一列，`webfetch` 時 `body.push(fold_rows(INDENT, &super::summary(..), CONTINUATION, width))`。
- 主機沿用既有 `summary`（`approval_prompt.rs:85-90`，`reqwest::Url` 的 `host_str`，與實際送出同一解析器）：`https://trusted.example@evil.example/` → `evil.example`；解析失敗或無主機 → `Fetch from (invalid URL)`，`url:` 仍印原文。
- **不可截：** 用 `push`＋`fold_rows`（超寬折行）。**不要用** `field`／`push_limited`（會省略中段，`trusted.example.….evil.example` 尾段會消失）。
- **長內容會把標題捲出畫面：** 網址近 2,000 字元時，第二列可能看不到。建議總列數超過畫面高度時，在底部原因列前**再印一次**主機行（超出 REQ-307 字面，需 pm；未裁就只做標題下一列，靠既有捲動提示）。

**其他詢問有無同樣缺漏（讀碼）：** ommd 沒有 `websearch` 工具（只有 `tool_names.rs:55` 名稱對照）。MCP 內容區有 `tool: mcp__…`（`dialog.rs` `TOOL_USE` 分支），不缺。bash 保留命令與 `· unsandboxed`；`write`／`edit` 有路徑。**只有 webfetch 缺。** 另：同主機轉址會跟隨、跨主機回給模型（`tool/webfetch.rs:86-95`），畫面主機即實際主機。

| 測試 | 對照（只改一項） |
|---|---|
| `approval_prompt/dialog/tests.rs`：`http://trusted.example@127.0.0.1:9/` 第二列＝`Fetch from 127.0.0.1` | 拿掉 `trusted.example@`：同一主機；工具換 `read`：無此行 |
| `not a url` → `(invalid URL)`，`url:` 原文在 | 合法網址 |
| 寬 20、80 字元主機：折行後串回等於完整主機、無 `not shown` | 寬 200：單列 |
| PTY（`cli/tests/it/d400_fetch_host.rs`，新選單路徑）：畫面含主機行，拒絕後 stub 0 請求 | `y`：stub 收到 1 次 |

既有 `d184_approval_prompt.rs` 的 `ac02` 走文字路徑所以一直是綠的，**不能當本單驗收**。REQ-307 AC-307-21 列數 +1。`dialog.rs` 182 行，遠低於上限。衝突：其他分支是否改 `dialog.rs` 未查。
**裁決（預設）：** pm：底部重複主機行（建議做，只在超高時）。sa：CC 是否有對應寫法（未實測，有則照 CC 位置與文字）。

### D-376：`ommd purge` 處理自動記憶（**尚不可派**；M：產品約 200、測試約 250 行，一 PR 三 commit）

讀碼 main `958308a61`。`purge.rs`＝`oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`。
**前置：** ① sa 把記憶條文補進 REQ-069（目前沒有 FR，CC 實測表無記憶項）② SA-069 先合入（同改 `purge.rs`）。
**現況：** purge 只處理 `transcripts`／`tasks`／`file-history`（`:100`、`:145-152`）；記憶目錄由 **git 根**推導，worktree 與子目錄共用（`agent/src/tool/memory.rs:34-80`）；路徑編碼有損，非 ASCII 全轉 `-`，`~/專案` 與 `~/筆記` 會撞。
**核心規則：** 刪除目標只由 `HOME`＋指定路徑的編碼組成，**不讀 `OMMD_MEMORY_DIR` 或任何 settings**；不用 git 根的 key 當目標。
**保留並說明：** 子目錄／worktree（共用記憶在別的 key）、worktree 與主目錄同 key、其他已知專案撞 key、非 UTF-8、`<key>` 是連結。`memory` 本身是連結只刪連結；內部連結不跟隨。`HOME` 非絕對路徑或列目錄失敗 → 什麼都不刪、exit 1。
**改法：** 新檔 `purge/memory.rs`（≤150 行）；`PurgeItem::delete` 先依 category 分派（否則落到 `sessions::delete`）；`memory::find` 要在切換目錄前呼叫；`purge/notes.rs` 加保留說明；`memory_root` 改 `pub`，不要再寫一份編碼。`purge.rs` 637 行，增量 ≤50。
**Commit：** 非絕對 `HOME` 拒絕＋測試守門 → 刪除路徑（單一路徑與 `--all`）→ usage（寫明記憶與 CC 共用）。
**測試安全（硬性）：** 只用 `sa344_support.rs` `Sandbox::command`；每次執行前守門（`HOME` 絕對且在暫存 root 內、所有連結目標在 root 內），不符 panic；禁止 `HOME` 空字串或移除（會退回真實家目錄）；`snapshot()` 現在**沒收 `.claude/projects`**，要加，否則「未變」斷言是空的。本機不跑 purge／cargo test。
**測試**（`cli/tests/it/d376_purge_memory.rs`，每例與對照放同一測試）：app 刪、app-2 不動；`--all` 含孤兒／`<key>` 換連結保留；子目錄保留／根目錄刪；worktree 保留／獨立 repo 刪；撞 key 保留／移除條目後刪；`memory` 連結只刪連結／真目錄全刪；內部外指連結目標不動；`OMMD_MEMORY_DIR` 指處不動；相對 `HOME` exit 1；`-i` `n` 留 `y` 刪。
**要 sa 補：** CC 對子目錄／worktree 與主目錄根怎麼處理共用記憶；刪整個目錄或只刪記憶檔；連結；`autoMemoryDirectory`；撞 key 與超長路徑；措辭。
**裁決（預設）：** pm：刪除並加「CC 共用」警告、`--all` 含 `--project` 命名記憶、共用記憶保留並提示。lead：刪整個目錄（先逐檔列出）、撞 key 只查已知專案、SA-178 的自訂記憶位置不刪只印。
**範圍外（讀碼推定，未實測，建議登錄）：** `purge.rs:145-150`、`:402` 會穿過連結的 `<key>` 刪三個子目錄；`HOME` 空時退回系統帳號家目錄照常執行。

### SA-140／144／145（**不可合成一張 PR**）

讀碼 main `7a51f3b07`。順序：SA-384 → D-381 → D-396 → SA-140a → SA-145 → SA-083 → SA-140b／SA-144（SA-145 可提前到 SA-384 後）。

| 項 | 狀態 | 前置 |
|---|---|---|
| SA-145 `validate` 的 `Runs`（約 250＋300 行） | 可派 | SA-384 PR-A、PR-B |
| SA-140a 版本閘控：安裝／更新／載入（約 180＋300 行） | pm 定比較對象前不可派 | SA-384、D-381、D-396 |
| SA-140b 挑最新相容版、SA-144 `optionalDependencies` | Blocked | SA-083（ommd 尚無 marketplace 安裝，`install.rs:102-116`） |

**SA-140 必須先裁：`engines` 拿什麼版本比。** ommd 版本是 `0.x`／`0.0.0-main.g…`（`cli/main.rs:61-70`），CC 外掛慣用 `>=2.1.0`，照 REQ-131 字面比**全部裝不了也載不了**。預設：比固定的「CC 相容版本」常數 `2.1.358`（lead 維護），訊息同時列兩個版本。
**現有缺陷：** `agent/plugin/manifest.rs` `FIELDS` 沒有 `engines`、`optionalDependencies`，帶這兩欄的 CC 外掛 `validate --strict` 會失敗。
**SA-140a 要點：** 新檔 `plugin/engines.rs`；安裝閘控在換版與 `install` 命令**之前**，載入閘控在 hook／MCP／skill 解析之前（`loading.rs:41`），**不要放 `discover()`**（validate 要能檢查）；`plugin.json` 語法壞掉現在靜默跳過＝無限制，須當錯誤；`install::run` 已 98 行。commit：欄位＋`engines.rs` → 安裝／更新 → 載入＋usage。測試每列只改一項：超範圍拒裝且 `install` 未執行、壞範圍拒、已裝超範圍 hook 不觸發、`--plugin-dir` exit 1 零請求、更新到不相容保留舊版 exit 0。
**SA-145 要點：** 暫定掃 hook command／http 網址、MCP、LSP、monitors；不執行、不連線、不印 env／headers、輸出經 `printable`；指向外部的連結與 `../` 不讀；空清單明寫；不改退出碼。
**SA-144 安全要求：** 相依的 `install` 命令不自動執行；只接受同一已登錄 marketplace（拒 git 位址、網址、路徑）；同名保留原筆不改啟用；第一版不遞移；相依解除安裝等 PR #1117 合入。
**要 sa 補（不推定）：** engines 範圍語法與 prerelease、壞值拒或忽略（可能與 FR-131-06 衝突）、`--plugin-dir`、超範圍的 `list`／`details`；相依的元素型別、失敗行為、遞移、預設啟用、`prune`、跨 marketplace、與 `dependencies` 關係；`Runs` 版面、涵蓋範圍、遮蔽、分組。
**裁決（預設）：** pm：版本常數、壞欄位照 REQ 拒、相依失敗保留主外掛逐項列出 exit 0。lead：用 `node-semver`（`cargo deny` 授權未查）、`Runs` 印命令。**另請 pm 核對** CC changelog 較新條目把 `bin/` 警告改為 note，已完成的 SA-142 可能落後。

### SA-363 第一批：`Read` 讀圖片與 PDF（REQ-321 FR-01～04、09；可派，兩張 PR：A 圖片約 800＋700 行，B PDF 約 250＋300 行）

讀碼 main `7a51f3b07`。`agent/`、`model/`、`config/`＝`oh-my-moda/crates/oh-my-moda-*/src/`。OQ-1 未測不擋開發（閘門預設關閉）。
**三個前提：** 主模型走 `/v1/messages`（`cli/setup.rs:364-377`），另有 chat completions 與 Responses，三種線格式都要做；工具結果全程是字串（`loop_/events.rs:10-18`），沒有圖片通道；`providers.moda` 只保留 `apiKey`，需新 opt-in 鍵。
**設計：** 工具結果只放描述 JSON（不含 base64）；base64 存 session 私有目錄 `media-<uuid>.txt`；組請求時只對「`read` 的呼叫＋格式正確＋檔在本 session 目錄」載入；Anthropic 放 `tool_result` 陣列，chat／Responses 在整組 tool 訊息後插一則 user 訊息並標明「不可信內容」；`moda/messages.rs` 要移除附件欄位。
**閘門 fail-closed：** 端點能力欄位（實測沒有就不實作，**不猜欄位名**）→ opt-in（自訂供應商 `capabilities.input`；moda 新鍵 `imageInput`，只讀 user／flag／managed）→ 否則拒絕並給可行動訊息。fallback／safeguard 切換每個候選重判；400／413 剝圖重送一次並停用本 session。
**上限（ommd 預設，非 CC 證據）：** 輸入 128 MiB；解碼前單邊 ≤16384、≤40M 像素、配置 ≤256 MiB、30 秒；送出長邊 ≤1568、≤5 MB；PDF 不帶 `pages` 超過 10 頁回前 10 頁，每次 ≤20；單次請求 ≤20 張／20 MiB。
**PDF：** `pdftoppm` 只找 PATH 絕對項且排除工作目錄；用清過金鑰的子行程；輸入先有界讀入私有暫存檔（不傳原路徑）；60 秒、process group、`RLIMIT_AS/CPU/FSIZE`。
**相依：** `image` 0.25（只開 png／jpeg／gif／webp，lock 目前沒有，授權與 advisory 未驗）、`base64`（已在）。
**安全與紀錄：** deny、外部讀取限制在嗅探之前，拒絕時不開檔、不啟子行程；transcript、stream-json、hook stdin、debug log 一律無 base64，端點 400 回吐本體要遮。
**Commit：** A1 `model/media.rs`＋三協定（`anthropic.rs` 的 tool 分支須抽函式，基準只能降）→ A2 `agent/media/` 嗅探縮放存取 → A3 閘門、設定、`tool/read/media.rs`、loop 接線 → A4 hook 形狀、畫面、整合測試、usage；B1 `media/pdf.rs` → B2 `pages` → B3 測試。`agent.rs` 已 800 行不可改。
**測試（stub、假金鑰、假 `pdftoppm`；每組只差一個條件）：** opt-in 有區塊／無則 0 區塊且 exit 0；超大檔、30000² 標頭拒／小檔過；長邊 4000 縮、1000 不動；deny 與外部限制擋且請求無 base64；transcript 等五處無 base64（stub 請求有，證明比對字串正確）；400 重送一次；fallback 無能力剝除；摘要請求無圖；媒體檔刪除變佔位；文字檔結果逐位元不變；PDF 15 頁回 10、`1-25`／`5-1` 拒且未啟子行程、缺 `pdftoppm`、逾時殺掉、子行程 env 無金鑰、工作目錄內的 `pdftoppm` 不執行。
**OQ-1 實測（lead 指定人執行；本單未送請求）：** 金鑰只用既有環境變數、`curl -K -` 從 stdin、不用 `-v`。每個在用模型測：`/v1/models` 能力欄位、`/v1/messages` 的 user 圖與 **`tool_result` 內圖**、chat 的 `image_url`（含放在 tool 群組後）、尺寸／張數上限。**以紅、藍兩張都答對為準**（HTTP 200 不算），附無圖對照。
**衝突：** SA-437 無共檔；SA-415、D-338、D-390、PR #1097 僅小衝突（開啟中 PR 只抽查部分）。
**裁決（預設）：** `pages` 超限拒絕不截斷；非 PDF 帶 `pages`、圖片帶 `offset` 忽略；閘門關閉讀 PDF 拒絕不退回抽字。
**要 sa 補：** CC 送出上限與重壓；128 MB 單位；超 10 頁與超界行為；動態 GIF；hook／stream-json 是否含 base64（與 NFR-321-02）；**AC-321-03 要求 OS 沙箱擋 `Read`，但 `Read` 在行程內執行，做不到，須改條文**；`pdftoppm` 是否進沙箱；憑證檔有無額外限制；讀圖算不算「讀過」（D-338）。

### SA-352：`/mcp__<server>__<prompt>`（REQ-314 批次 2；**SA-416 合入後可派**；約產品 600＋測試 700 行，四 commit）

根 `oh-my-moda/crates/`。未執行程式。
**最重要：只靠「不展開 `@`」不夠。** 伺服器內容若當一般 `HistoryEntry::User`，auto 分類器與 sandbox judge 會視為使用者授權（`agent/src/loop_.rs:254`、`loop_/block_gate.rs:101`）。**內容必須走 `HistoryEntry::Injected`**；使用者打的命令另以 User 標記存，且 `expand_mentions=false`。
**展開器：** `@`、技能 `!`、`/命令` 只看輸入字串，MCP 分支放在技能展開之前、內容不得回灌 `handle_input_line`；goal 重試固定 `typed=true`（`interactive/goal_loop.rs`），須傳 false；**伺服器可用 `Base directory for this skill: ` 開頭偽造技能**（`compact/carry.rs:165`），保留前綴者前面補換行。
**安全：** 內容、描述、參數名、錯誤一律 `strip_terminal_controls`（`tool/mcp/catalog.rs` `report()` 目前原樣印）；名稱含空白／控制字元不提供；完整命令名撞名者全不提供並警告；image 等非文字換成一行「未支援」；未核准 `.mcp.json`、被拒伺服器不啟行程；子代理、背景、通知來源不可觸發；remote control 維持拒絕。
**行為：** 錯誤／逾時不呼叫模型、不寫紀錄、`-p` exit 1、互動可 Esc；`-p` 現只等 2 秒（`tool/mcp/startup.rs:22`），`/mcp__` 須等目標伺服器完成；`--disable-slash-commands` 現會擋掉（`interactive.rs:223`），需放行。
**改法：** mcp crate 加 `get_prompt`、`prompts_changed`；新 `agent/tool/mcp/prompts.rs`＋`prompts/{args,content,tests}.rs`、`cli/commands/default/print_mcp_prompt.rs`、`cli/interactive/mcp_prompt.rs`；`agent.rs` 已 800 行不可增、`commands/default.rs::run` 不可增。
**Commit（各停下送審）：** mcp 協定 → agent 清單／參數／內容／回放 → `-p`／stream-json＋e2e → 互動＋PTY＋usage。
**測試**（新 fixture `sa352_mcp_prompts.py`，不改 SA-416 在改的 `sa305`；以 stub 請求 log 判定；每組只差一個條件）：內容中 `@a.txt` 不附檔（使用者打會附）；`` !`touch x` `` 不產生檔；`/compact` 為原文；分類器請求不含內容（使用者打同字串含）；偽技能前綴不被保留；控制序列移除；無 `prompts` 能力／不存在名稱 0 次 `prompts/get`；缺必填 exit 1 零模型請求；error／hang／exit；超限；撞名；未核准零行程；延遲 >2 秒仍可；`--disable-slash-commands`、`--bare`；`list_changed`、分頁；goal 重試。
**衝突：** SA-416（前置）；SA-384 同改 `tool/mcp/mod.rs`、`interactive.rs`、`default.rs`；PR #1097、#1108、SA-350 小衝突；SA-356 用本批清單 API 做選單。
**裁決（預設）：** pm：AC-314-12 與選單移 SA-356；內容上限 25,000 token 超過報錯、描述 4,096 字元；內建 > 使用者 > MCP；參數中 `@` 不展開。lead：走 `Injected`；不可見／bidi 名稱不提供。
**要 sa 補（暫採保守值並標未驗證）：** 命令標記格式；內容中 `<system-reminder>`、`<command-*>` 是否跳脫；控制字元；deny `mcp__s` 是否擋 prompt；restricted／safe mode；`UserPromptSubmit` 收到命令或內容；各上限；引號未閉合、空 `messages`；連線中行為；`--agent` `initialPrompt`；外掛伺服器命令名；錯誤字樣；不存在的 `/mcp__` 是否送模型。
**另案建議：** stdio 單行無大小上限（`mcp/src/reader.rs:51`），HTTP 有 16 MB。

### D-401、D-402：`ommd purge` 資料遺失（High，可派；建議一張 PR 兩 commit，D-402 先；產品約 40、測試約 150 行）

讀碼 main `de98024ab`，未執行 purge。`purge.rs`＝`oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`。

**D-402 根因：** `purge.rs:104` `dirs::home_dir()`；`dirs-sys 0.4.1` 把空字串 `HOME` 當未設，退回 `getpwuid_r` 的真實家目錄。相對 `HOME` 則照字面使用，之後 `set_current_dir`（`:231-232`）換目錄，指向專案內。
**改法：** `run` 一開始讀 `var_os("HOME")`，不是絕對路徑（含空、**未設**）→ `Error: HOME is not an absolute path; nothing was deleted`、exit 1（未設也拒，依 FR-069-22「只由 `HOME` 與指定路徑組成」）。抽成純函式 `purge_home(Option<OsString>)`。通過後其餘 `dirs::home_dir()`（會話、背景、plans 目錄）即同一值。
**已查：** `purge` 分派前不載入 settings，啟動的保留期清除**不會**先跑（`commands/dispatch.rs:93`）。

**D-401 根因：** `purge.rs:145-150`、`:421-439` 以 `base.join(subdir)` 組路徑，`p.exists()`／`delete_path` 的 `is_dir` 穿過連結的 `<key>`，`remove_dir_all` 刪到目標內容。`--all` 的孤兒掃描 `:402` 同樣跟隨。末層 `<subdir>` 本身是連結時，`remove_dir_all` 只刪連結，安全。
**改法：** 單一收口在 `PurgeItem::delete`（`:68`，互動、`-y`、`--all` 都經過）：category 屬 `DATA_SUBDIRS` 且 `parent().symlink_metadata()` 是連結（或 NotFound 以外錯誤）→ `Err("<key> is a symbolic link; nothing under it was deleted")`。刪除當下查，不在列舉時查。該項列失敗、其他照做、exit 1（FR-069-21；單一路徑與 `--all` 都已有失敗即 exit 1：`:196`、`:372`）。`--dry-run` 與確認清單要標「不會刪除」（`:210`、`:448`、`confirm_all_purge`）。`~/.claude`、`projects` 是連結照常跟隨（使用者 dotfiles 佈局）。
**D-376 沿用同一檢查**（`memory/` 也在 `<key>` 下）。

**Commit：** ① 測試守門＋`purge_home`＋D-402 → ② D-401＋usage。
**測試安全（硬性）：** 只用 `tests/it/sa344_support.rs` `Sandbox`；**無效 `HOME` 的案例一律只帶 `--dry-run`，絕不帶 `-y`**（改前紅燈時它會指向真實家目錄）；有效案例先守門（`HOME` 為暫存 root 內絕對路徑、連結目標都在 root 內）。`snapshot()` 目前沒收 `.claude/projects`，要加。

| 測試 | 對照（只改一項） |
|---|---|
| 單元 `purge_home`：`None`、`""`、`"rel"` → 錯 | `"/x"` → 通過 |
| `HOME=""` `--dry-run`：exit 1、無任何 `Would delete` | 正常 `HOME`：exit 0 且列出 |
| 相對 `HOME` `--dry-run`（cwd＝sandbox root）：exit 1 | 同上 |
| `<key>` 連到 root 內他處，`-y`：目標檔全在、exit 1、輸出指明連結 | `<key>` 真目錄：刪除、exit 0 |
| 同上 `--all -y`，另一專案照刪 | 兩者都真目錄 |
| `<subdir>` 本身是連結：只刪連結、目標在 | 真目錄：刪 |
| `-i` 答 `y` 仍不穿過 | 真目錄答 `y`：刪 |
| `--dry-run` 標示不會刪、檔案不變 | 真目錄無標示 |

本機不跑 `ommd purge`／`cargo test`。**衝突：** SA-069、D-376 同改 `purge.rs`（本單先合）。`purge.rs` 637 行，增量 ≤30；`purge_home` 放新檔或 `purge/target.rs`。
**範圍外（讀碼，未實測，建議登錄）：** `OMMD_SESSIONS_DIR`、`OMMD_BACKGROUND_SESSIONS_DIR` 不在 `settings_env/blocked.rs`，且 purge 前會套用 settings 的 `env`（`main.rs:125`），專案設定可能把 purge 的會話刪除目錄指到別處（只刪 ommd 格式的會話檔）。

### SA-122 定案（**取代前面的 SA-122 節**；可派，前置 D-383 合入；M：產品約 300、測試約 400 行，一 PR 三 commit）

依 REQ-113（3867f7229）與 `oh-my-moda/docs/architecture/SA-122/`（CC 2.1.358）。讀碼 `D-383-swe-20262775` @ `1ce362730`。`agent/`、`hooks/`、`config/`＝`oh-my-moda/crates/oh-my-moda-*/src/`。

**stdin：** 共同欄位（含 `transcript_path`、`permission_mode`）＋`hook_event_name`、`tool_name:"Bash"`、`tool_input.command`、`tool_use_id`（`<id>:preamble-<序>`，使用者打 `/名` 為 `<id>:inner:preamble-<序>`）、`command_name`（外掛 `外掛:技能`）、`command_source`（`projectSettings`／`plugin`；使用者層值**未測**）、`invoked_by`（`user`／`claude`／子代理預載 `other`）、子代理 `agent_id`／`agent_type`。**沒有**檔案與行號（前版 C3 刪除）。
**matcher：** 比工具名 `Bash`（`hook/matcher.rs` 加分支；現在落到 `_ => true`）。
**結果：**

| hook | 行為 |
|---|---|
| 無輸出、`allow`、`approve` | 照原行為（不能放行權限未准者） |
| exit 2；`deny`／`ask`／`defer`；`decision:"block"`；`updatedInput` | 只跳過該命令；**非 0、非 2 結束碼但 JSON 為 deny 仍擋** |
| JSON `hookEventName` 不符 | 擋，無理由 |
| exit 1、逾時、純文字、壞 JSON、啟動失敗 | **照常執行**；該 hook `onFailure:"block"` 才擋（沿用 `hook/failure.rs`） |
| `prompt`／`agent` 型 | 擋：`prompt and agent hooks don't run on PreSkillShellCommand` |
| `continue:false` | 停整個回合；打 `/名`：`Operation stopped by hook: <stopReason>`、exit 1、零請求 |

代入 `[not run: blocked by hook: <理由>]`（無理由 `[not run: blocked by hook]`）。`ask`／`defer` 無理由：`the hook asked for approval, which a skill can't wait for`；`updatedInput`：`the hook changed the command, which isn't supported here`。stderr 另印命令與 hook 名（AC-113-03）。
**順序：** `shell_not_run`（停用／未信任，不觸發）→ `judge_shell`（任一不准即中止，不觸發）→ 全部 hook 跑完 → 執行未被擋者。`disableAllHooks`：不觸發、照跑。`-p` 未信任資料夾的專案 hook 照執行。
**格式錯誤的 hook：** 沿用現有剔除，**必須印警告**（lead 裁決；撤回前版載入端 fail-closed、`Unset`）。
**Commit：** ① `hooks/hook/pre_skill_shell.rs`＋測試 → ② `loop_/skill_shell/hook.rs` 接線、`hook_events.rs` 移到 `SUPPORTED`、matcher → ③ `continue:false`（`skill_content` 現回 `Result<String,String>`，需能區分「停回合」）、debug log（FR-113-06）、usage。
**測試**（`cli/tests/it/sa122_preskill_hook.rs`，以檔案副作用判定，每列只改一項）：exit 2 擋／空輸出跑；無 `allowed-tools`＋`allow` 仍中止；權限拒絕 hook 未觸發；exit 1、逾時、壞 JSON、啟動失敗**照跑**／加 `onFailure:"block"` 不跑；exit 3＋deny 擋；`updatedInput`、`ask` 擋；matcher `Bash` 觸發／技能名不觸發；兩命令只擋第二；第一命令改寫 hook 腳本不影響第二；`/名`、`Skill`、`-p`、`.claude/commands`、外掛、子代理預載各驗 `invoked_by`、`command_source`；`continue:false`；`disableAllHooks`；壞項目有警告。
**衝突：** D-383 前置；SA-434 同改 `judge_shell`；PR #1122（`hook_events.rs`）後 rebase；SA-138 新派送點後合者補包心跳。
**送 pm／sa（不擋派工）：**
- NFR-113-01「逾時視為拒絕」與 FR-113-05 矛盾，依 FR 與 pm 裁決放行，請改條文。
- **ommd 任何事件都沒有 hook `if`**（`hook_command.rs` 無欄位），CC 支援。本單不做，建議另登；帶 `if` 的 deny hook 會對所有命令生效（偏嚴）。
- `Skill` 工具路徑的 `continue:false`：實測仍有第 2 個請求（`cc2` `tool-continue-false`），「停整個回合」的確切時點請 sa 補。
- 未測：內建技能、使用者層與 managed、MCP 來源、互動未信任（暫照現行 `shell_not_run`，內建技能照觸發）。

### D-405：hook `if` 被忽略（High，安全；一 PR 兩 commit，**C1 可立即派，建議單獨先出 PR**）

讀碼 main `fe8bb5a39`。`hooks/`、`config/`、`agent/`＝`oh-my-moda/crates/oh-my-moda-*/src/`。
**根因：** `config/settings/hook_command.rs:19` `HookCommand` 無 `if`，值被丟掉。外掛有警告（`agent/plugin/hooks/load.rs:19,236`），設定檔沒有。`docs/usage.md:693` 寫明忽略。
**能「核准」的輸出只有兩處：** `PreToolUse`（`permissionDecision:"allow"`、`decision:"approve"`、`updatedInput`；`hooks/hook/decision.rs:228-272`、`hook.rs:260`）、`PermissionRequest`（`behavior:"allow"`＋`updatedInput`；`hook/permission_request.rs:169`）。
**三種來源與 HTTP：** 設定檔走 serde `HookCommand`；外掛走 `load.rs:313`；代理 frontmatter 走 `subagent/agent_hooks.rs` → `load_table`；HTTP 與 command 進同一判定。**一個欄位＋兩個判定點即全涵蓋。** 技能 frontmatter hooks 讀碼未見支援。

**C1 止血（產品約 40、測試約 200 行）**
- `HookCommand` 加 `#[serde(rename = "if")] condition: Option<serde_json::Value>`。**型別必須是 `Value`**：用 `String` 時 `"if": 5` 會讓整個 hook 解析失敗被剔除，deny hook 變放行。
- `hook.rs` PreToolUse 迴圈在 `judge` 後：有 `condition` 且決定為 `Allow` → `Unset`；`updatedInput` 清掉（不論決定）。`permission_request.rs` `judge`：有 `condition` 的 `Allow` → 無回答。deny、ask、defer、`onFailure:"block"`、context、`continue:false` 照舊。
- 警告：設定檔新增（事件與檔案，**不含條件值與命令**）；外掛文案改「欄位 if 尚未支援：此 hook 不能核准或改寫」。每個行程各一次。
- 去重（`hook.rs:353`、`load.rs:274`）因欄位納入比較，只差 `if` 的兩個 hook 不再被併掉。
- usage、changelog 寫明。**副作用：** 帶 `if` 的改寫型 hook（如加 `--dry-run`）改寫失效，原命令照原權限流程；若 allow 規則本來就放行，會未改寫即執行（寫進 changelog）。

| 測試（`cli/tests/it/d405_hook_if.rs`，`-p`、stub、`touch ran` 判定） | 對照（只改一項） |
|---|---|
| `if:"Bash(npm test)"`＋allow：`touch ran` 被拒 | 拿掉 `if`：執行 |
| 同上 `decision:"approve"`、`PermissionRequest` allow、HTTP、外掛、代理 frontmatter 各一 | 各拿掉 `if` |
| `if`＋`updatedInput`：執行的是原命令 | 拿掉 `if`：改寫後命令 |
| `if`＋deny、exit 2、ask：仍生效 | hook 放行 |
| `"if": 5`＋deny 仍擋、＋allow 不放行 | 無 `if` |
| 只差 `if` 的 deny／allow 兩 hook 都執行 | — |
| 警告一次且不含條件值 | 無 `if` 無警告 |

**C2 實作 `if`（產品約 120 行，測試約 300 行；等 sa）**
用既有權限規則比對器（`config/permission_rules.rs:680 evaluate_rules`），三態：
- **可核准**：條件以 **allow 語意**符合（複合命令每一段都符合），比對對象是**實際要執行的輸入**（被別的 hook 改寫過就重比，不符即丟棄其 allow）。`npm test; rm x` 不得被 `Bash(npm test *)` 核准。
- **執行但不可核准**：以 deny 語意（任一段）符合、或寫法不認得／比對不了／非字串。
- **不執行**：確定不符合（如 `Bash(zzz *)`、事件工具與規則工具不同）。實測已知：`Bash(/tmp/w/cmd.sh *)` 命中、`Bash(zzz *)` 與 `Skill(s1)` 不命中（`docs/architecture/SA-122/`）。

**要 sa 補：** `PreToolUse`／`PermissionRequest`／`PostToolUse` 上的複合命令、wrapper、`$()` 如何比；無效寫法與非字串；非工具事件帶 `if` 是否執行；`Edit`／`Read` 路徑相對基準、`WebFetch(domain:)`、`mcp__`；`updatedInput` 後比哪個輸入。
**衝突：** SA-122（新事件要套同一三態）、PR #1122（`hook.rs`）、SA-138。**裁決（預設）：** lead：C1 單獨成 PR 先出；`PostToolUse` 的 `updatedToolOutput` 改的是輸出不是核准，C1 不動。

### D-397：`attach`／`respawn` 不沿用權限模式（可派；產品約 80、測試約 200 行，一 PR 兩 commit）

依 FR-036-26、AC-036-29／30。讀碼 main `c17e8e450`。`bg/`＝`oh-my-moda/crates/oh-my-moda-cli/src/commands/background/`。
**根因：** 紀錄（`bg/store.rs:9-50`）沒有模式欄位。`bg/attach.rs:38-48` 起 `--resume` 子行程只帶 safe mode 與信任旗標，模式回到 settings `defaultMode`。`bg/respawn.rs:106-118` 重用啟動時 `argv`，丟掉會話中切換的結果。
**改法（不改 argv）：**
1. 紀錄加 `#[serde(default)] permission_mode: Option<String>`（舊紀錄＝現行行為）。
2. **寫入：** 有背景連結（Worker／Attach／Respawn，`bg/trust.rs:76-89`）的行程，啟動時寫有效模式，之後每次變更寫入。所有切換都經 `PlanModeState::set`（`agent/plan_mode.rs:24`：`/permission-mode`、`/plan`、Enter／ExitPlanMode），在此掛一個 observer，只掛主代理（子代理不寫）。寫法比照 `note_worker_conversation`（`bg/store.rs:294`，先重讀再存）。
3. **讀取：** 有連結且紀錄有值時覆蓋旗標與 `defaultMode`，單一點在 `cli/setup.rs:351`／`interactive.rs:86` 的 `apply_mode_with_notice` 傳入值。**仍經 `apply_gate`**（disable bypass／auto 閘門照擋，`setup.rs:262-273`）。
**安全：** 紀錄中的 `bypassPermissions` 不得略過 REQ-411 同意檢查（互動 attach 無同意就顯示確認框；與 SA-438 同一段）。紀錄目錄在 `.moda` 受保護名單（`permission/protected/names.rs:10`）。無法辨識的值 → 忽略並警告，不得落到較寬模式。
**Commit：** ① 欄位＋寫入 → ② 讀取套用＋整合測試＋usage。
**測試**（`cli/tests/it/d397_attach_mode.rs`，以寫檔與否判定；`attach` 用 PTY）：`--bg --permission-mode plan` 後 attach 不寫檔／`acceptEdits` 直接寫；附加中切 `manual` 離開再 attach 為 manual／不切則原模式；`respawn` 沿用切換後模式；attach 端 `defaultMode: bypassPermissions` 或 `--permission-mode` 不覆蓋／紀錄無欄位時照舊生效；行程已結束後續接亦沿用；managed 停用 bypass 時紀錄的 bypass 被擋；紀錄值 `"zzz"` 警告且為詢問模式；子代理進 plan 不改紀錄。
**衝突：** SA-438（respawn 先檢查再停舊行程，同檔）、SA-420、D-376 無。`store.rs` 312 行。
**要 sa 補：** 以 `--dangerously-skip-permissions` 啟動、切到別的模式後 attach 能否再切回 bypass（預設不能）；`ommd --resume`（非 attach）是否也沿用（預設不在本單）。
**未驗證：** `store.save` 是否原子寫入；worker 與 attach 同時寫紀錄的競態（現有讀改寫無鎖）。

### SA-140／144／145 改寫版（依 CC 實測與 PM 裁決，**取代前面的同名節**；仍分開出 PR）

依 REQ-131／135／136、`oh-my-moda/docs/architecture/SA-140/`。讀碼 main `815b183c3`。`agent/`、`cli/`＝`oh-my-moda/crates/oh-my-moda-{agent,cli}/src/`。
順序：SA-384 → D-381 → D-396 → SA-140 → SA-145（可提前到 SA-384 後）；SA-144 仍 **Blocked 等 SA-083**。

**SA-140（可派，前置 SA-384、D-381、D-396；約產品 200、測試 320 行）**
- 比對常數 `2.1.358`（新檔 `agent/plugin/engines.rs`）。npm 語意：精確、比較子、`^`、`~`、`x`、`*`、交集、`||`、`-`；空字串＝不限；`>=2.1.358-beta` 通過、`>=2.1.359-0` 不通過。workspace 無 semver 相依，用 `node-semver`（授權與 `cargo deny` 未驗）。
- 壞值（含數字、陣列、null、`engines` 非物件）：安裝與載入**忽略**，`plugin list` 附 `Note: Its Claude Code range "…" isn't a version range, so it's ignored`；`validate`：`claude-code` 壞值 error、exit 1，`engines` 非物件只 warning。
- **只擋 git 來源的快取外掛。** `InstalledPlugin`（`cli/commands/plugin/state.rs:8`）沒有來源種類：加 `#[serde(default)]` 欄位，git 安裝寫入；舊紀錄用 `git_source::classify(source)` 推。本地資料夾與 `--plugin-dir` 照載附 Note（`…loads anyway, because it's read from a local folder`）。
- 超範圍：安裝 exit 1（`"p" was not installed: it needs Claude Code <範圍>, this is <版本>.`＋升級 ommd 的說法，並列 ommd 版本）；更新 exit 0 `Skipped — p stays at …`；已安裝變超範圍：不載入、回合照跑、`list` `⚠ not loaded`＋`Error:`、`details` 仍列元件。
- 閘控不放 `discover()`；安裝閘控在換版與 `install` 命令之前。**「壞值忽略」只限 `engines`**：`plugin.json` 整份壞掉仍照現行處理。
- commit：`engines.rs`＋manifest `FIELDS` → 安裝／更新 → 載入、list、usage。
- 測試（每列只改一項）：git 超範圍拒裝且 `install` 命令未跑／範圍改相容；同外掛改本地資料夾照載附 Note；壞值照裝附 Note／`validate` exit 1；更新不相容舊版與紀錄不變；已裝後超範圍 hook 不觸發；prerelease 兩例；舊紀錄（無欄位）git 來源仍受擋；範圍含 ESC 無控制字元。

**SA-145（可派，前置 SA-384；約產品 300、測試 350 行）**
- 版面：errors／warnings → `Provides:` → `Runs:` → `Hosts:`。**ommd 目前三段都沒有**（`validate.rs` 59 行）。
- `Provides`：`hooks: <事件> <matcher> command "<c>"`／`http <url>`、`mcpServers: <名> stdio <cmd> <args JSON>`／`http <url>`、`skills:`、`commands:`。`Runs`：`mcpServerEnv: <名> ["鍵"]`（只列鍵名）、`inlineShell: <外掛:命令> "…"`。env 與 header **值**不印；疑似明文憑證出 warning。一律經 `printable`；網址經 `display_url`（去帳密，ommd 自訂加嚴）。
- 不執行、不連線、不讀外指連結與 `../`；不改退出碼。marketplace 目錄：**不出這三段**，只彙整警告。
- commit：收集與 `Provides` → `Runs` → `Hosts`＋usage。
- 測試：hook／MCP 在 `Provides`、env 鍵與 inlineShell 在 `Runs`（移除即無）；值不出現／鍵出現；`touch ran` 不產生；本機監聽 0 連線；marketplace 無三段。

**SA-144（等 SA-083；約產品 380、測試 480 行）**
元素為字串或 `{"name":…}`（整欄是字串 → 忽略）；**遞移安裝**（加已訪集合防循環與深度上限）；找不到、跨 marketplace、git 來源版本不相容：主外掛照裝、exit 0、逐項 `left out: …`；必要相依 `dependencies` 不相容則整個失敗 exit 1（ommd 未實作 `dependencies`，請 pm 決定另登）；解除主外掛後相依保留並提示 `claude prune` 對應命令。安全要求沿用前版（相依的 `install` 命令不自動執行、同名保留原筆、名稱限合法字元、`source` 不得出 marketplace 目錄；解除安裝等 PR #1117）。

**要 sa／pm 補（不推定）：** `Hosts` 三行的推導規則（實測只有樣本，未定哪些元件「not read」；預設本批只列從 http hook 與 MCP 網址取得的主機）；多版本挑最新相容版（未測，需 marketplace 版本清單）；archive／`--plugin-url` 來源算不算快取（預設算本地、不擋）；AC-136-03（marketplace 分組列出）與實測「不出三段」衝突、FR-131-06 原文未刪、REQ-136 的 AC-136-01／05 要跟著改。

### D-403：MCP stdio 單行無大小上限（可派；小單，產品約 60、測試約 120 行，一 PR 一 commit）

讀碼 main `815b183c3`，未實測。`mcp/`＝`oh-my-moda/crates/oh-my-moda-mcp/src/`。
**缺口只在 stdio 兩處：** `mcp/reader.rs:66-75`（stdout `lines().next_line()`，無界）、`mcp/stderr_tail.rs:30-37`（stderr 同樣無界，且保留 20 行原長，**backlog 未列，併入本單**）。
**已有上限：** HTTP 16 MiB（`http.rs:48`）、SSE 行與事件 16 MiB（`http/sse.rs:5`）、WebSocket 用 tungstenite 0.30 預設（訊息 64 MiB、frame 16 MiB）。
**改法：** 新檔 `mcp/bounded_lines.rs`（`fill_buf`／`consume`，回 `Line`／`TooLong`／`Eof`，不累積超限內容）。
- stdout：上限 16 MiB（不含換行）。超限 → `Pending` 記失敗原因、清 waiters 與 streams、`stdin` `take()` 讓伺服器結束；錯誤訊息 `MCP server '<名>': message exceeds 16777216 bytes`（現在 `waiters.clear()` 不帶原因，要傳到 `connection.rs:189-230`）。不含伺服器內容。
- stderr：**截斷不中止**（排水不可停），每行留前 4 KiB，餘者丟到換行。
- 非 UTF-8 維持現行（結束讀取）。
**測試**（`mcp/tests/it/d403_stdio_line_cap.rs`，stub 伺服器）：16 MiB+1 無換行 → 限時內回該錯誤（改前會卡到逾時）／恰 16 MiB 合法回應成功；初始化階段超限 → 連線失敗且其他伺服器照常；超限後再呼叫回同原因；stderr 1 MiB 單行 → 回應正常、尾段 ≤4 KiB／短行原樣。
**衝突：** SA-352、SA-416 同改 `connection.rs`。**裁決（預設，lead）：** 上限 16 MiB，不開設定；不自動重啟。**未查：** 子行程在關 stdin 後不結束時是否另外 kill。

### SA-169：PreToolUse `defer`（**完整實作暫不可派**，等 sa 補測；可先出 C0 止血，需 pm 同意；約產品 600＋測試 800 行）

讀碼 main `6bbf157d5`，未執行。路徑省略 `oh-my-moda/crates/oh-my-moda-`。
**現況缺口：** `defer` 已解析合併，但 `agent/src/loop_/pre_tool_hook.rs:162` 當作沒有決定：`-p` 下 allow 規則或 bypass 放行時，**hook 要求暫停的工具直接執行**。這是已記載現況（REQ-004:131「實作前維持現況」、`docs/usage.md:3799`）。
**C0（小）：** `-p` 單一呼叫遇 `defer` → 拒絕該工具。預設建議 pm 另登 High 並先出。
**完整版設計要點：** 恢復時**只有本次 hook 明確 `allow` 才執行**；重走全部權限檢查與 deny；marker 綁 `tool_use_id`＋`sha256(name,args)`（雜湊只防損毀，不防同使用者竄改）；執行前追加 `claimed` 並 `sync_all`（當掉不重跑，至多一次）；transcript 獨占鎖；不能用忽略錯誤的 `record_raw`（`history.rs:388`）；開檔時補假結果（`:311`）要排除 pending；`ask` 與 `defer` 合併順序對調時 `Merged` 須保留 `ask`；`updatedInput` 不得併入 defer（`merge.rs:35`）。
**Commit：** C0 → C1 合併 → C2 `history/deferred.rs` → C3 暫停＋`stop_reason`／`deferred_tool_use` → C4 恢復 → C5 環境變數與文件。**C3、C4 同版出**。`agent.rs` 800 行不可增、`default.rs::run` 與 `app.rs::async_main` 不可增。
**測試**（`cli/tests/it/sa169_defer.rs`，`touch ran`，每例只改一項）：defer 不執行／allow 執行；恢復 allow 執行／無輸出不執行；恢復前加 deny；竄改 args；兩次恢復只執行一次；兩行程併發；只有 `claimed` 不重跑；轉錄檔唯讀；settings `env` 的 DISABLE 無效／真實環境變數有效；改寫不併入；canary 不進 debug log。
**要 sa 補：** 恢復時的 `tool_use_id` 與 payload；pending 時帶 prompt 的格式（**決定持久化格式**）；AC-169-08（`defer`+`ask` 走詢問）與 FR-169-11（`defer` 優先）矛盾；恢復時回 `ask`；DISABLE 後 pending 是否清除；`Stop`、`continue:false`、`num_turns`；子代理、無持久化、換 cwd、互動 `/resume`；工具被整個移除算「不可用」或「拒絕」。
**衝突：** PR #1131、D-405、SA-171、SA-138。**裁決（預設，lead）：** 子代理或無法持久化 → 拒絕；cwd 不同 → 拒絕執行、保留 pending。

### SA-150：`PreModelSwitch`／`PostModelSwitch` 與 resume 成本（**暫不可派**，缺 CC 實測；約產品 450＋測試 600 行）

讀碼 `e393635ef`。正本是 `REQ-141`（REQ-149 已併入它；`sa/README.md:251` 過期）。REQ-141 只寫 resume 未含 fork，欄位與回傳格式全是開放問題。
**2.1.358 靜態字串（未實測行為）：** 輸入 `from_model`、`to_model`、`requested_model`、`source`、`context_tokens`、re-cache 估計；Pre：JSON `permissionDecision` allow／deny／ask，exit 2 擋下；Post：任何原因改模型後觸發。
**要 sa 補：** `source` 值與 matcher 欄位；哪些路徑觸發（fallback、safeguard、agent 定義模型、resume 還原、選同一模型、別名）；`ask` 對話框與預設；`systemMessage`／`additionalContext`／`decision`／`continue:false`；多 hook 合併與 Ctrl-C；resume／fork 欄位名、TTL、缺值；`if`。
**草案（sa 回報後定稿）：** 順序：模型政策 → route → 可用性 → Pre → 確認 → **重查政策與目前模型** → 套用 → Post。hook 在 agent 鎖外；`allow` 不得略過 `model_allowed` 或供應商停用；忽略 `updatedInput`；deny > ask > allow；失敗放行，`onFailure:"block"` 只對 Pre；帶 `if` 的 allow 不採用。
**接點：** `cli/interactive/model_command.rs` 兩條 `apply` 路徑（`:145-170`）；fallback／safeguard（`loop_/generate.rs:185-258`）待 sa。新檔 `hooks/hook/model_switch.rs`、`agent/loop_/model_switch.rs`、`agent/history/last_response.rs`。
**Commit：** Pre／Post＋`/model`（登記與接線同一個）→ resume／fork 欄位（可獨立 PR）→ 其他路徑。
**衝突：** D-405 C1 必須先合；SA-122 同改 `hook_events.rs`，排其後；基底須含已合入的 PR #1122。
**裁決（預設）：** lead：Ctrl-C 取消切換、無 TTY 遇 `ask` 不切換、子代理不觸發。pm：resume 欄位拆獨立 PR；**Anthropic 路徑未見送 `cache_control`**，re-cache 估計照欄位輸出並標「估計」。

### SA-150 定稿（REQ-141 實測 `7a1332653`；**取代上文草案**；可派，排 D-257 後；約產品 500、測試 650 行）

| 項目 | 行為 |
|---|---|
| 觸發 | `/model <名>`：Pre＋Post（`source: command`）。resume 還原模型：**只有 Post**（`resume`）。啟動 `--model`、fallback、切到同一模型（含別名解析後相同）、子代理：不觸發 |
| payload | `from_model`、`to_model`、`requested_model`（原字串）、`source`、`context_tokens`、`prompt_cache_warm`、`cache_ttl`、`estimated_cache_write_usd`、`pricing` |
| matcher | 比對 `to_model`（全名或 regex）；空字串、`*` 命中；帶非空 `if` 的 hook **永不執行** |
| Pre 阻擋 | exit 2、`deny`、`decision:"block"`、**逾時（不論 onFailure）**；訊息 `Model switch to X was blocked by a PreModelSwitch hook: <理由>` |
| `ask` | TUI 對話框（`Yes, switch to X` 預設／`No, go back`；Esc 保留原模型）；`-p` 阻擋並附 `(run /model interactively to confirm)`，exit 0 |
| Pre 放行 | `allow`、`continue:false`、exit 1、壞 JSON、純文字；`updatedInput` 不生效；`onFailure:"block"` 時失敗改為阻擋 |
| 輸出 | `systemMessage` 顯示通知；Pre 的 `additionalContext` 不送模型；Post 的送下一請求，通知格式 `PostModelSwitch:<模型> says: …` |
| 合併／取消 | deny > ask > allow；執行中顯示 `Running PreModelSwitch hooks… (esc to cancel)`，Esc／Ctrl+C → `Model switch cancelled` |
| Post | 任何結果都不回滾 |
| SessionStart | `resume`／`fork` 附 `seconds_since_last_response`、`context_tokens`、`prompt_cache_likely_expired`、`estimated_cache_write_usd`；`startup` 不帶 |

**不變量：** 模型政策與供應商檢查在 Pre 之前，`allow` 不能略過；確認後、套用前重查政策與目前模型。
**ommd 對應：** 沒有 stream-json `set_model`，故無 `sdk` 來源。resume 只有還原代理模型一條（`cli/session_agent.rs:12-19`），該值與啟動預設不同時發 Post；一般會話是否還原模型、fork 的 SessionStart 接點未查證，實作時確認，缺者記缺口不補功能。價格未知 → 省略成本欄（未測，預設）。
**檔案、模組上限**同草案；`/model` 接點 `interactive/model_command.rs:145-170`。
**Commit：** ① 事件登記＋`/model` Pre／Post ② resume Post＋SessionStart 四欄。
**測試**（`cli/tests/it/sa150_model_switch.rs`，每例只改一項）：上表每列一例；要點對照：Pre exit 2 不切換／exit 0 切換；逾時無 `onFailure` 仍不切換／即時回應切換；`ask` 在 `-p` 不切換／`allow` 切換；matcher 寫 `to_model` 命中／寫別名不命中；帶 `if` 不執行／拿掉執行；`allow`＋`deniedModels` 不切換；fallback 時 hook 無紀錄檔。
**衝突：** D-405（`if`）先合；SA-122 同改 `hook_events.rs`。
**另報 pm（不在本單）：** CC 快取仍熱時 `/model` 有內建「Switch model?」確認，與 hook 無關，ommd 是否要做另登。

### SA-169 定稿（pm：三項照 CC）

「第七批 2」即定稿，無待裁決：恢復無決定走一般權限；子代理直接結束；換目錄後在新目錄執行；多工具忽略 `defer`。恢復時以目前設定與目錄重跑全部權限檢查。changelog 註明多工具情形比 D-406 寬。

### 第七批 4（一）：SA-158～163、165、166、247（讀碼，未執行）

| 項目 | 判定 | 缺什麼／要點 |
|---|---|---|
| SA-158 agent teams | 不可派 | SA-195 的任務工具、SA-035 驗收、OQ-3～10、與 SA-149 分界（pm／lead）；sa 重核 CC |
| SA-159 deep links | **可派** | pm 裁決已寫進 REQ-159。lead 先定 `Exec=` 的 argv 形式、逐行模式的預填行為 |
| SA-160 workflows | 不可派 | SA-035、SA-158、QuickJS／boa 選型；sa 重核 REQ |
| SA-161 channels | **條文已解（sa `44ad6dcf4`），第一批可寫規格** | 只跳脫 `</channel` 結束標籤變形；2026-07-28 連線無投遞路徑、不註冊並顯示原因。待 pm：meta 的 `source` 可蓋出第二個 `source` 屬性，是否丟棄（triage 建議丟棄，來源標示不可偽造）。未測：`-p`、忙碌併批、permission relay |
| SA-162 OTel | 不可派 | 屬性對照表、Prometheus 路徑與埠、單價表來源（sa）；排程、新相依核可（lead） |
| SA-163 螢幕閱讀器 | **第一批可派**（lead 認可切批） | FR-163-01～05、21 |
| SA-165 managed-only 規則 | 不可派 | REQ-164 先行；pm：是否拆 `allowManagedPermissionRulesOnly`、AC-165-01／07 的 managed MCP 無對象；sa：實測、更新現況、AC-165-14 打錯型別的鎖定鍵行為 |
| SA-166 plugin seed dir | 不可派 | REQ-164；REQ 未依 pm 裁決修訂；seed 版面實測 |
| SA-247 Bedrock／Vertex 警告 | 建議 Blocked | ommd 無原生 provider（相依 SA-373） |

**SA-159 規格要點：** 新 `cli/src/deep_link/{parse,register,launch,seen_clones}`；cwd 必須在 `workspace_trust::at_startup`（`main.rs:91`）**之前**切好；預填 `restore_input::put_back`，送出前零模型請求；`q` 控制字元不得觸發按鍵；`main.rs` 197／200 只放分派。測試對照：`cwd` 多 `..`、`q` 5000／5001、信任／未信任目錄、有無桌面變數。兩個 PR。
**SA-163 第一批要點：** 新 `cli/src/screen_reader.rs`；啟用優先序、忽略 project 設定、確認行、`/status`、停固定底部列與顏色（`bottom_bar.rs:281` `supported()`）、靜態進度。`-p` 輸出開關前後逐位元組相同。派工單更正：UI 在 cli crate，非 `oh-my-moda-ui`。
**SA-159 與 SA-163 同改 `interactive`、`bottom_bar`，不並行**（`interactive.rs` 700／800）。
**附帶（已有單）：** main 的 `plugin uninstall` 仍以輸入參數組路徑後 `remove_dir_all`（`cli/commands/plugin/uninstall.rs:56-62`）；修正在 SA-063（PR #1117）未合，建議優先合。

### 第七批 4（二）：D-188、SA-371、SA-372（讀碼，未執行）

| 項目 | 判定 |
|---|---|
| D-188 第 2 PR（FR-109-13） | **可派**（S～M）；lead 先定訊號處理 |
| SA-371 第 1 批（FR-397-01～06） | **可派**（M）；排四項 High 之後是排序 |
| SA-371 第 2 批（07～13） | 暫不派：型錄價格層等 SA-369 PR 3；lead 可裁決先做第 1、2、4 層 |
| SA-372 第 1 批（FR-398-01～07） | **可派**，排 SA-371 後 |
| SA-372 第 2 批（08、09） | 可派，接第 1 批 |
| SA-372 第 3 批（10～14） | 暫不派：等 SA-371 第 2 批、SA-369 型錄 |

**D-188 要點：** `cli/turn_interrupt.rs:187-224` 互動主回合與 goal 評估改背景跑 hook，`-p` 不變。lead 定：`SignalTrap`（`turn_interrupt/signals.rs:23-60`）背景 task 不可持有；提示列收 SIGTERM／SIGHUP 仍要殺 hook 子行程樹；執行中 Ctrl+C、`/exit` 條文未寫。測試：AC-109-12（對照 `sleep 0`）、送 SIGTERM 無殘留／不送則跑完。
**SA-371-1 要點：** `config/model_policy.rs:165-240`（`<id>/*`、`first_available` 跳過、`resolve_default` 認自訂供應商，`moda/*` 不得放行自訂模型）、`settings/merge.rs:75-86` 不支援寫法警告。現況 managed 寫 `acme/*` 不封鎖也無警告。測試照 AC-397-01～06，加 `moda/*` 不放行 `acme/m1`。
**SA-372-1 要點：** `model/anthropic/response.rs:26-34` 會話標頭須在 `custom_headers::apply` 之後；`chat_completions/client.rs:258`、`models.rs:37`；`config/settings/provider/definition.rs`（與 SA-369、370 不並派）。lead：moda 路徑是否送、子代理隨機 id 來源。

**缺陷（建議請 pm 登錄 High 或併 SA-371-1；triage 讀碼核對，未重現）：** managed `deniedModels: ["m1"]`（裸名）可用 `OMMD_MODEL=acme/m1` 繞過。啟動守門 `settings/model_settings.rs:162-175` 走 `resolve_default`，`model_policy.rs` 該處只 `is_denied("acme/m1")`；`is_allowed_custom` 才同時比裸名（FR-323-27）。`--model`、`/model`、子代理不受影響。
**最小修法：** `resolve_default` 對 `<供應商>/<名>` 走 `is_allowed_custom`。**測試：** 上述組合啟動失敗、零請求／deny 改為 `m2` 可啟動；`--model` 路徑照舊。

### D-409 實測與修法範圍（部署版 `b696c428b`；紀錄 `oh-my-moda/docs/architecture/deniedModels-bypass/`）

**已實測繞過：** `OMMD_MODEL`／settings `env`／`ANTHROPIC_MODEL`／別名；enforce 清單內；`first_available`；**`--model moda/m1`**、**`modelOverrides`**、**auto 模式分類器模型**。
**派工單 D-409 涵蓋前三類；後三類與下列讀碼缺口不在其裁決內**（safeguard 替代、沙箱判定、goal 評估、resume 代理已不存在、取清單失敗跳過政策、遠端控制）。
**建議第二張單（High）：送出前的單一把關，只查 deny。**
- 正式用戶端只在三處建立：`agent/model_access.rs:49,63`、`model_access/custom.rs`。注入政策 callback（比照 `ModelOverrides`），各 provider 組 body 前呼叫；`with_model` 複製出的實例須保留。
- 比對名稱：`供應商/名`、裸名、`moda/` 前綴去除後、`modelOverrides` 改寫後的實際 ID。
- **不在此查 `availableModels`**（未開 enforce 時預設模型不在清單仍可啟動）；入口既有檢查保留。
- 被拒時：分類器等輔助呼叫 fail-closed（不放行工具），主請求回錯、零送出。
- 測試：上表每個入口 deny 時 stub 零請求／deny 改 `m2` 有請求。
**pm／lead 裁決（預設）：** `modelOverrides` 受 deny 約束（屬行為變更，預設是）；後綴與大小寫正規化只套 deny（預設暫不做，端點是否接受未驗證）。

### managed 的 `autoCompactWindow` 等鍵不生效（可派；編號待 pm；產品約 25、測試約 120 行；一 PR 一 commit）

依據：qa `docs/acceptance/D-241.md` #6（實測）；以下讀碼，triage 未重跑。`config/`＝`oh-my-moda/crates/oh-my-moda-config/src/`。
**原因：** `config/autocompact_window.rs:140` `settings_candidates()` 不含 managed 檔；`layer_merge/sections.rs:26` 合併出的值沒有讀取者。
**同一清單的其他鍵（讀碼推得同樣忽略 managed，未實測）：** `autoCompactEnabled`（`loop_/auto_compact.rs:51`）、`alwaysThinkingEnabled`、`showTurnDuration`、`sessionRecap`。自動記憶不受影響（`auto_memory.rs:46` 自行加了 managed）。
**改法：** 新增 `read_candidates()`＝managed（`managed_path::managed_settings_path()`）＋ `settings_candidates()`，**只給讀取端用**（上述五處；`auto_memory.rs` 改用它）。
- **不可直接把 managed 加進 `settings_candidates()`**：`session_recap::write_path`（`session_recap.rs:43`、`commands/recap.rs:124`）用同一清單挑寫回檔，會寫進 managed 檔。
**優先序（預設）：** managed 高於所有設定檔；`--autocompact` 與 `CLAUDE_CODE_AUTOCOMPACT_WINDOW` 的現行順序不變（CC 下 managed 對旗標與環境變數的優先序未實測，sa 補）。
**測試**（`cli/tests/it/`，`OMMD_MANAGED_SETTINGS_FILE`、隔離 HOME，每例只改一項）：qa 最小重現（使用者 150000、managed 120000 → 顯示 120000／拿掉 managed 鍵 → 150000）；頂層鍵同樣；managed `0` 執行期不自動壓縮／不設會壓縮；其餘四鍵各一組 managed `false`／`true` 覆寫使用者值；`/recap off` 後 managed 檔位元組不變。
**文件：** changelog；`/autocompact`、`/recap` 在 managed 有值時寫入不生效，`docs/usage.md` 註明。
**旁見（另登與否由 pm）：** `context.autoCompactWindow` 寫成數字時整個 `context` 區段解析失敗（qa）。

### D-410：解析失敗當成空檔後覆寫（可派；產品約 80、測試約 180 行；一 PR 一 commit）

**pm（2027-01-01）：提為 High，併入另三條路徑。** 下列四路徑即本單完整範圍。

**實測（部署版，sha256 `48156767933ca8dc`；`oh-my-moda/docs/architecture/D-410/`）：** 目標檔寫壞 JSON（尾逗號）或頂層陣列，四條路徑都 rc=0 並覆寫，原內容全失：

| 指令 | 目標檔 | 讀取端 |
|---|---|---|
| `/output-style` | `.claude/settings.local.json` | `agent/slash_commands/output_style.rs:36` |
| `ommd import` | `writable_settings_path()`（實測 `.claude/settings.json`） | `cli/commands/import.rs:274-279` |
| `ommd accept-program` | `~/.moda/accepted-programs.json` | `config/accepted_programs.rs:78` |
| `ommd mcp logout` | `~/.claude/mcp-credentials.json`（清成 `{}`，即使查無該伺服器） | `cli/commands/mcp/config.rs:310` |

**嚴重度高於 backlog 描述：** `/output-style` 在啟動已印出「fail-closed，權限呼叫將被拒絕」後仍覆寫，deny 規則消失，下次啟動也不再 fail-closed。建議 pm 提 High。
**有拒寫的（實測）：** `autocompact`、`mcp add`（project、user）。讀碼有拒寫：statusline、permission rules、local rules、`sessionRecap`、auto-mode reset、session MCP 選擇、plugin 註冊表。（`/recap off` 因無對話紀錄未走到寫入。）

**改法（四處同一規則）：** 不存在或全空白 → 空物件；讀取失敗、解析失敗、頂層非物件 → 回錯誤、非零 exit、**不寫**。
- `output_style`：比照 `config/local_rules.rs` 的 `read_object`＋`write_atomic`（暫存檔＋rename、拒絕符號連結）；現用 `std::fs::write` 會跟隨連結（讀碼，未實測）。
- `import`：整批不寫；`--dry-run` 也報錯。
- `accepted_programs`：`load()` 供檢查端維持現行（壞檔＝不放行）；另加回 `Result` 的讀法給 `accept_program.rs` 寫入端。
- MCP 憑證：`load_credentials` 回錯。**錯誤訊息只含路徑與行列，不得帶 serde 原文**（可能含 token）。
**測試**（`cli/tests/it/d410_no_overwrite.rs`，每例只改一項）：四路徑 × {尾逗號, 頂層陣列} → 非零、位元組不變／改成合法檔 → 寫入且其他鍵保留；檔案不存在與空白檔照常建立；`/output-style` 目標為連結 → 不寫；憑證壞檔含 canary → stdout／stderr 無 canary。修前須失敗。
**文件：** changelog 標行為變更。**衝突：** managed `autoCompactWindow` 單不同檔；SA-063／SA-067 的 import 相關改動未查。

### D-413 定稿：使用者叫用技能不再執行腳本（可派；產品約 +60／−170、測試 +220／−150、文件約 60 行；一 PR 兩 commit）

依據 REQ-007「附腳本的技能不直接執行」節（`REQ-007-skills.md:75-80`）。讀碼，未執行。`agent/`＝`oh-my-moda/crates/oh-my-moda-agent/src/`、`cli/`＝`…/oh-my-moda-cli/`。
**範圍：** 唯一執行點 `agent/skills.rs:270` `execute_skill`，呼叫端 `slash_commands.rs:168`、`slash_commands/top_level_skill.rs:105`。受影響：互動 `/<名>`、`/skill <名>`、`-p` 三種格式的 `/<名>`、外掛與 `skills.paths`（`--safe-mode`、`--bare`、`auto_load=false` 下也執行）。`Skill` 工具、子代理 preload、遠端控制不執行。
**改法：**
- 刪 `execute_skill`、`retry_on_etxtbsy`、`resolve_script`、逾時常數；`script_path`／`timeout` 改記「已忽略欄位」（`script`、`run.sh`、`timeout_secs`；沒有 `timeout` 欄位）。
- `/<名>` 回內文＋`Base directory for this skill:`、代換 `$ARGUMENTS`／`${CLAUDE_SKILL_DIR}`；Registered 分支用 `.literal()`（內嵌命令不執行）。
- `top_level_skill.rs:61-64` 刪附腳本分支，一律走 Catalog（內嵌命令才受權限、沙箱、managed 管制）。
- 顯示文字：`slash_commands.rs:290,310,586-588`、`cli/src/commands/plugin/details.rs:60-61`。
**預設（lead）：** 只有腳本、內文空白 → 只送目錄標頭與引數，stderr 提示腳本不再自動執行；警告僅使用者叫用時一行（指名技能、欄位、遷移寫法）；`script` 指向不存在或目錄外 → 忽略並警告，不讓載入失敗；`/skill <名>` 維持印到畫面。
**遷移寫法：** `` !`bash ${CLAUDE_SKILL_DIR}/run.sh` ``（`--bare`、`--safe-mode`、`auto_load=false` 下內嵌命令不執行；未信任資料夾另受 D-383 限制）。
**測試**（`cli/tests/it/d413_skill_script.rs`，`run.sh` 建標記檔，每例只改一項；修前須失敗）

| 斷言：標記不存在 | 對照：標記存在 |
|---|---|
| `-p /sc`、無 allow，stub 回 `Bash` 執行腳本 | 只加 `Bash` allow |
| 內嵌命令＋allow＋managed `disableSkillShellExecution` | 拿掉該鍵 |
| 同上 fixture＋deny `Bash` | 拿掉 deny |
| 同上＋`sandbox.failIfUnavailable` 且沙箱不可用 | 拿掉該鍵 |

第一列另覆蓋互動、stream-json 輸入、`--plugin-dir`、`/skill sc`、`--safe-mode`／`--bare`／`auto_load=false`（後三者對照只能用「模型呼叫 `Bash`＋allow」）。deny `Skill` 只斷言不直接執行（它本來就不擋使用者的內嵌命令）。
**既有測試：** 刪 `agent/skills/tests.rs:55,74,96,114,130,142,154`、改寫 `:13`；`agent/tests/it/skills_test.rs:47,63` 改「不執行、回內文」；`cli/tests/it/d320_slash_skills.rs:123`；`d256_positions.rs:78` 去掉腳本段、保留 statusLine 斷言。
**Commit：** 行為＋測試（舊測試同 commit）→ `docs/skills.md:13,36-37,48-49,70-101`、`usage.md`、changelog。
**衝突：** PR #1097、`D-230` 分支也改 `slash_commands.rs`（776／800，本單應淨減）；SA-424、434 之後改 `top_level_skill.rs`，本單先合。
**sa 實測已回（`ea9f5a8c4`，REQ-007）：** CC 對空內文只送「Base directory for this skill: …」、未知欄位忽略、皆不報錯 → 上述預設成立；ommd 的「腳本不再自動執行」stderr 提示是自訂的遷移提示，保留。壞 YAML 在 CC 照常列出載入，ommd 現行行為未查（不屬本單）。**仍要 sa 補：** REQ-007 原 FR-007-01～04、AC-007-01～03、NFR-007-03 加註或改寫。
**另報 pm：** frontmatter `install` 在 `plugin install` 時以 `sh -c` 執行（`commands/plugin/install.rs:289-323`），建議另行稽核。

### D-414 定稿：managed 檔損毀中止啟動、型別錯誤取最嚴格值（可派；產品約 350、測試約 450 行；一 PR 三 commit）

依 lead 更正與 sa 實測 `1e34756df`（REQ-165 末節）。讀碼，未執行。`config/`＝`oh-my-moda/crates/oh-my-moda-config/src/`、`cli/`＝`…/oh-my-moda-cli/src/`。
**中止（exit 1）只限：** 讀不到（權限、非 UTF-8、目錄／非一般檔、斷掉或循環連結）、不是合法 JSON、頂層非物件。檔案不存在照常；正常連結照常。
**不中止，警告 `Managed settings contain invalid entries (remaining valid policies are still enforced)`：**

| 鍵（型別錯誤） | 生效值 |
|---|---|
| `allowManagedPermissionRulesOnly`、`allowManagedHooksOnly`、`allowManagedMcpServersOnly`、`disableSkillShellExecution`、`permissions.block*OutsideWorkingDirectories`、`enforceAvailableModels` | `true`（`"true"` 亦然）；`null`＝未設。後三個鍵 sa 未測，比照鎖定類 |
| `permissions.disableBypassPermissionsMode` | 視為 `"disable"` |
| `disableAllHooks` | 忽略該欄 |
| `availableModels`（**pm 已裁決**） | 型別錯誤、`null` 或 `[]` → **只剩預設模型**。ommd 現把空清單當未設，需另做「空清單＝限預設」的表示；清單內非字串忽略該項 |
| `deniedModels`（**pm 已裁決**，REQ-164 FR-164-10、REQ-175） | 字串＝單項清單並警告；數字／布林／物件**中止**；`null`＝未設；清單內非字串忽略該項。市集兩鍵不在本單 |
| `permissions.deny` 等權限、`sandbox` | **維持現行 fail-closed**（比 CC 嚴；CC 是忽略該欄），pm 確認 |

**現行需改正：** `allowManagedHooksOnly`／`disableAllHooks` 在 `load_settings` 路徑會中止（`settings/hook_policy.rs:172`、`cli/setup/endpoint_trust.rs:51`）→ 改照上表；`allowManagedMcpServersOnly` 非 `true` 靜默當 false（`denied_mcp/allowed.rs:36`）→ true；block 兩鍵非布林被忽略（`block.rs:72`）→ true；模型四鍵視同未設（`settings/policy_layers.rs:49-206`）。
**設計：** 新 `config/managed_policy.rs`（讀一次、檢查、改寫成最嚴格值、存快照 `OnceLock`，鍵表一行一筆）＋`cli/setup/managed_gate.rs`；`main.rs` 在 `--version` 之後、`version_gate` 之前加一行（197／200）。
- **所有 managed 讀取端必須改讀快照**，否則改寫值不生效：`layer_merge.rs:323`、`broken_files.rs`、`read_layer_file` 各用戶、`block.rs:72,144`、`settings_env/merge.rs:36`、`shell/project_env.rs:19`、`mcpjson_choices.rs:132`、`mcp_events.rs:110`、`model_pricing.rs:107`、`auto_memory.rs:21`、`retention.rs:43`、`version_gate.rs:36`、`denied_mcp*.rs`。只有 CLI 裝快照；變更需重啟。
- 錯誤訊息：`ommd: 未啟動：managed 設定 <路徑>：<鍵或行列>`，只寫 stderr，**不含檔案值**（`denied_mcp.rs` 的 `got {value}` 不可沿用）。
**各模式：** `--version`／`--help`／`update`／`install`／`doctor`（列路徑與鍵，exit 0）可執行；`-p`、互動、`--bg`、respawn、worker、遠端控制啟動、其他子命令（含 `mcp add/remove`）中止；`--safe-mode`、`--bare` 不豁免。
**Commit：** ① `managed_policy`＋單元測試 ② 閘門、doctor、端對端、舊測試、`usage.md` ③ 讀取端改讀快照。三者同一 PR。
**測試**（`cli/tests/it/d414_managed_abort.rs`，修前須失敗；斷言模型請求 0、hook 與 MCP 標記 0、輸出無哨兵字串）：截斷 JSON／完整；頂層 `[]`／`{}`；目錄、000、斷連結／正常連結；`allowManagedHooksOnly:"yes"` 使用者 hook 不跑且會話照常／`false` 會跑；`deniedModels:"m1"` 擋 `m1`／`["m2"]` 放行；`deniedModels:5` 非 0 結束／`null` 照常；`availableModels` 為 `[]`、`null`、字串各一例只剩預設（指定清單外模型被擋）／拿掉該鍵可用；`disableAllHooks:"true"` hook 照跑／`true` 不跑；壞檔下 `doctor`、`--version` 可執行；`--bg` 不留紀錄。
**既有測試要改：** `d179_broken_settings_mcp.rs:61-196`、`sa359_mcp_http.rs:90-112`（清單靠搜尋，可能不全）。
**衝突：** D-412 新增的 managed 讀取端，後合者改讀快照；PR #1108 改 `main.rs`；D-409 僅 `tests/it/main.rs`。
**pm 裁決（預設）：** ① backlog D-414 驗收改為「`deniedModels` 寫成字串＝擋該模型（不中止）；寫成數字等＝非 0」 ② 0 位元組：CC 視為未設定，預設**中止**（FR-115-13）③ FR-175-01／15、AC-175-13、AC-115-12／15／16 由 sa 修訂 ④ managed `hooks` 壞條目維持現行，另立。
**要 sa 補：** `deniedModels`／`availableModels`／`availableModelsMatch`／`deniedMcpServers` 型別錯誤與 `null`；哪些子命令仍可執行；熱重載。

### SA-346 驗收缺陷：`SessionStart` hook 超長輸出沒有存檔（可派；編號待 pm；產品約 20、測試約 80 行；一 PR 一 commit）

依 qa `docs/acceptance/SA-346.md`（FR-309-05 ❌，實測）；根因為 triage 讀碼，未重跑。`agent/`＝`oh-my-moda/crates/oh-my-moda-agent/src/`。
**根因：** `agent/loop_/session_start.rs:83-89` `record()` 由 CLI 在回合開始**之前**呼叫（`commands/default/session_start.rs:40`、`interactive/session_start.rs:59`）；`loop_/stop_hook.rs:165-177` `shorten` 靠 task-local `output_limit::current()`，它只在 `agent.rs:699` 的回合內有值 → `no session directory`。同一函式的其他呼叫端都在回合內。
**改法：** `SessionStartHooks` 建立時（`session_start_hooks(&self, …)`）記下 `OutputContext { settings, results: agent.tool_results }`；`stop_hook` 加 `shorten_with(context, Option<&OutputContext>)`，`shorten` 傳 `current()`，`record` 傳自己記下的。
**要確認：** `session_start_hooks` 須在 `bind_session` 之後建立（否則存到 `ToolResults::private()`）；`-p`、互動啟動、`/clear`、`--resume` 各核對檔案落點。
**測試**（`cli/tests/it/`，每例只改一項；修前須失敗）：`-p` 輸出 10001 字元（純文字、`additionalContext` 各一）→ 請求含 `Full content saved to:`、檔案在該會話 `tool-results/` 且內容完整／10000 字元 → 原文照送、無檔案；互動啟動同樣；`/clear` 後的檔案在**新**會話目錄。
**文件：** `usage.md` 的 `systemMessage` 適用清單補 `SessionStart`（qa 旁見）。
**衝突：** SA-150 第二 commit 與 SA-346 後續批次同改 `session_start.rs`。

### SA-139 改寫（依 sa 實測 `fd9cc3de8`；**取代前面「缺 CC 實測」**；整體暫不可派，commit 0 可派）

**相依：** SA-420 PR 1～3（註冊表、通知、`/tasks`、`TaskStop`、`-p` drain）；PR 1 在分支 `SA-420-pr1-swe-20262775`，未合。
**commit 0（可派，單獨 PR，約產品 10／測試 60 行）：** `mcp/modern.rs:62-68` 只擋 `input_required`；未宣告的 `resultType:"task"` 被當**成功結果**交給模型（讀碼，未重現）。改回工具錯誤 `Unsupported result type 'task' for tools/call`，不送 `tasks/get`。對照：`complete` 成功。
**行為（照 CC）：** 宣告 `_meta` 能力 `io.modelcontextprotocol/tasks`，只在 TUI，或 `-p` stream-json 加 `CLAUDE_AUTO_BACKGROUND_TASKS=1`；`CLAUDE_CODE_DISABLE_MCP_TASKS=1` 不宣告。`tools/call` 回 task → 立即回轉背景文字（成功結果）；依 `pollIntervalMs` 送 `tasks/get`；完成／失敗／取消各一則通知；`/tasks` 按 `x` 送 `tasks/cancel`、不觸發回合；`CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND=1` 前景輪詢、Esc 取消。
**不可信伺服器：** 本地 id 由 ommd 產生；`taskId` 非字串、空或超 256 字元視為失敗，不得用於路徑；訊息一律 `contain()`、終端跳脫控制字元、`statusMessage` 截 200；輪詢間隔限 1～60 秒（缺值 5）；總時限沿用 `tool_call`，不信 `ttlMs`；結果套用既有大小限制與遮蔽；權限與 hook 仍在呼叫前，`tasks/*` 只對本次回傳的 task、同一連線。
**Commit：** 0 → 協定層 `mcp/tasks.rs` → 宣告＋轉背景＋通知（**同一 commit**）→ 前景模式 → stream-json 與文件。新檔 `agent/tool/mcp/server_task.rs`；估產品 500～700、測試 600 行。
**測試：** 未宣告回 task 報錯／`complete` 成功；有宣告／各停用變數不宣告；轉背景後一則通知／前景模式直接得結果；`x` 送一次 cancel／不停有通知回合；伺服器中途結束 → failed／存活 completed；`pollIntervalMs:0` 不短於 1 秒；偽造通知標籤與 `@檔案` 無效；deny 時伺服器收不到 `tools/call`。
**裁決（預設）：** pm：AC-130-01／02 用 `-p` 驗收與「`-p` 不宣告」矛盾，改用 TUI 與 stream-json；SA-412 前遇 `input_required` 送 cancel、通知 failed；斷線立即或連續查詢失敗 3 次 → failed。lead：子代理不宣告；停用背景時仍宣告但前景等待；變數只認 `1`。
**要 sa 補：** `tasks/get|cancel|update` 完整 params、HTTP 標頭；HTTP 與舊協定行為；`-p` 等待上限與 stdin 關閉；離開與 resume；子代理、`TaskStop` 回傳；查詢錯誤、異常 `pollIntervalMs`／`taskId`、超大結果；`isError`、Decline／Esc；`PostToolUse` 時點。

### SA-161 第一批規格：channels（可派，排 High 缺陷與 SA-139 之後；L，產品約 700、測試約 600 行）

依 REQ-161（`44ad6dcf4`）。讀碼，未執行；行號未逐一覆核。路徑根 `oh-my-moda/crates/oh-my-moda-*`。**第一批** FR-161-01～09、15～18、20；AC-01～05、10～12、15。第二批 10～14、21；`/mcp` 面板（19）另排。
**安全不變量（驗收必查）：**
- 事件不走使用者輸入路徑（不經 `handle_input_line`、`input_queue`、mid-turn inbox）；歷史記 `HistoryEntry::Injected`，auto 分類器不得視為使用者同意。
- 不觸發 slash、`!`、`@` 展開、`network_consent`、`UserPromptSubmit`（CC 未測）；純 channel 回合不寫自動記憶；只給主會話，子代理不註冊。
- 只認 CLI 旗標，settings 檔不能啟用。
- content 只跳脫 `</channel` 變形（`/` 前後可空白、不分大小寫、其後非英數）；屬性值與 `source` 跳脫 `"<>`；meta 丟棄非 `[A-Za-z0-9_]` 鍵、空鍵、非字串值、任何大小寫的 `source`（pm 已裁決）。終端顯示走 `for_stdout`。
- 文件載明：body 內偽造標籤原樣送出；bypass 模式下事件可觸發任意工具。
**Commit：**
1. 接收與渲染：`mcp/src/events.rs:20-75` 加 `Channel`；`pool.rs` sink 只給列名 server（`client.rs:61` 資源訂閱旗標須拆開）；新 `mcp/src/channel.rs`（佇列 100、丟最舊、批次 20；條件 stdio、舊版協定、`experimental["claude/channel"]` 為物件）；新 `config/src/channels.rs`（`server:` 解析、`plugin:` 報錯、managed、跳脫）。
2. 旗標與註冊：`cli/src/args.rs:288-296`、`tools.rs:41-62`、`agent/src/tool/mcp/{mod,catalog}.rs`；背景連線失敗於連上後另印原因。
3. 注入與喚醒：新 `agent/src/loop_/channel.rs`（不得推入空 `User`）、`cli/src/interactive/channel_turn.rs`；`-p` 掛 `loop_/background_notice.rs`；按鍵優先於事件喚醒。
4. 歷史邊界：`history.rs:165,219`、`compact/shrink.rs:10-14` 只認 `User` 為回合起點，需納入 `<channel ` 開頭的 `Injected`；`goal.rs:244` 標示來源；`--help` 與文件。
**限制與衝突：** `agent.rs` 800／800、`interactive_loop`／`async_main`／`default::run` 在 baseline，不得增行。PR #1131、#1097、#1108 重疊；SA-159、SA-163 不並行。
**測試**（每對只改一個條件，斷言模型請求；`-p` mock 在回 `tools/list` 前送通知）：有／無旗標；宣告 `{}`／`false`；舊版／2026-07-28（顯示原因）；`channelsEnabled:false` 全擋；`</CHANNEL >` 跳脫／`</channels>` 原樣；`severity` 保留／`source`、`a-b` 丟棄；100／101；20／21；大小上限／超 1 byte；channel 內的 `@檔案`、`/clear`、`!touch` 無效；分類器脈絡不含事件；`plugin:x@m` 報錯且不影響 `server:`；忙碌併批、reply tool 各一。
**裁決（預設）：**
- pm：CC 不開發旗標時 `--channels server:x` 不註冊，REQ 要求可註冊 → 照 REQ、記偏離；開發旗標互動出確認框、非 TTY 忽略並警告；沒給旗標時靜默，給了但未列名才顯示原因；content＋meta 超 100 KB 整則丟棄（REQ 無上限且禁截斷）；`-p` 不為等事件延長行程；managed 載入失敗照 FR-18 視為未設定（**D-414 合入後改依其規則**：整檔壞會中止），`channelsEnabled` 型別錯視為 `false`；SA-209 與 SA-161 指向同一 REQ，請併。
- lead：meta 順序接受字母序（不開 `preserve_order`）；每次閒置喚醒只送一批、使用者優先、不另限速；忙碌中事件於回合後送。
**要 sa 補：** `-p`／stream-json 投遞；忙碌併批與插入點；是否觸發 hook；屬性值 `&`／換行、非字串 meta、`SOURCE`；`</channel-x`、`< / channel`；capability 非物件、非 stdio；大量與超大事件；不存在的 server、中途結束；只有事件的會話之 resume／標題／rewind／摘要歸屬；permission relay、外掛、組織政策。

### SA-161 第一批：pm 裁決已回（REQ-161 末節）

pm 照 triage 預設：`server:` 不需開發旗標（偏離 CC）、超 100 KB 整則丟棄、`channelsEnabled` 型別錯視為 false、managed 依 D-414、SA-209 併入。無待裁項。

### SA-441：主對話 `Bash` 詢問的 `Shift+Tab`（可派；產品約 15、測試約 50 行）

**現況（讀碼）：** `ui/src/stdin_gate/menu.rs:174` 只認 `menu.back_tab`（`agent/approval_prompt/dialog.rs:92`＝accept edits 項），Bash 詢問多半沒有 → 無反應。
**改法（REQ-407 FR-407-16，CC 實測）：** `Menu` 加 `amend_on_back_tab: Option<usize>`，`tool == "bash"` 時設 `Some(0)`；`back_tab` 為 `None` 且游標在該項時，比照 `Tab` 開始輸入附加說明。游標在其他項無作用；編輯詢問維持切 accept edits；不切任何模式。
**測試**（`menu/tests.rs`）：第 1 項按 `Shift+Tab`、打字、Enter → 核准＋附加說明／游標移到第 2 項 → 無作用；編輯詢問 → 仍回 AcceptEdits；非 bash → 無作用。
**要 sa 補（不擋派工）：** Bash 詢問同時有 accept edits 項、游標在 `No`、背景詢問。預設維持現行行為。

### D-417：managed 未實作鍵警告（可派，**排 D-414 合入後**；產品約 50、測試約 70 行）

**改法：** D-414 的 `config/managed_policy.rs` 閘門內，對 managed 檔的頂層鍵與 `permissions.*`、`sandbox.*` 第一層比對「**ommd 會從 managed 讀取的鍵**」表（一行一筆、字母序），不在表內者各警告一次：`managed 設定的 <鍵> 未實作，不會生效`。走 stderr，不中止，`$schema` 忽略，只印鍵名（控制字元跳脫）。
**注意：** 只在其他層讀取、managed 不讀的鍵（例：市集兩鍵）也要警告。表須由實作者逐鍵核對讀取端（triage 未列舉）；Reply 附鍵→讀取端對照。新增 managed 讀取端時同步加行。D-412 合入後納入其鍵。
**測試：** 未知鍵一則警告（`-p` stdout 不變、exit 0）／已實作鍵無警告；同鍵在子代理、重載不重複；`permissions.nosuch` 警告／`permissions.deny` 不警告。

### SA-159、SA-163 第一批：受 D-410／D-414／D-418 影響核對

| 項目 | D-410 | D-414 | D-418 |
|---|---|---|---|
| SA-159 | `seen-clones.json` 同原則：解析失敗**不可當空檔覆寫**（保留原檔、警告、本次不寫）；加一例測試。`.desktop` 為整檔自有，可覆寫 | `disableDeepLinkRegistration` 的 managed 值（FR-159-10）**改讀快照**；鍵入 D-417 表；型別錯（非 `"disable"`）未測，預設視為 `"disable"` 並警告 | 無 |
| SA-163 第一批 | 第一批不寫設定檔，無影響 | `axScreenReader` 若由 managed 提供，讀快照、入 D-417 表 | 無 |

結論：兩單規格仍可派，各加上表要求；相互不並行不變。`main.rs` 行數以 D-414 合入後為準（197→198，餘 2 行）。

### SA-120：缺口已補（`252db51a8`，REQ-120）→ 可寫規格，待 lead 排序

協定欄位與 CC 行為已有條文，但**僅依官方文件與 SEP-2640，未實測**（CC 在離線沙盒不啟用）。取代前面「協定欄位未知」。寫規格前待 pm：① 不照抄 CC「直連 Anthropic」啟用條件（triage 同意 sa：照抄則 ommd 永遠關閉，屬 moda 平台例外）；② `-p` 照 CC 不支援。安全要點：只讀清單內檔案、逐檔驗大小與 SHA-256、不支援 `allowed-tools` 與 `!`、deny `Skill(mcp__<srv>__*)` 含手打。SA-149 仍缺。

### SA-120 規格：MCP skills（實作排 D-413 合入 → SA-161 第一批之後；L，產品約 650、測試約 650 行）

依 **`REQ-111-mcp-skills.md`** 末節（`c9db08368`；前節「SA-120 缺口已補」寫的 REQ-120 是錯檔）。讀碼，未執行。**CC 行為全部僅依文件與 SEP-2640。** 標記：【未實測】文件依據；【預設】triage 自訂；【pm】已裁決。路徑根 `oh-my-moda/crates/oh-my-moda-*`，行號以 D-413 worktree 為準。

**啟用與連線**
- 不照抄「直連 Anthropic」等條件、預設開、`-p` 不支援（不送 `skills/list`）【pm】。只在互動會話；`--bare`、技能關閉、`Skill` 整個 deny 時不查詢【預設】。
- 條件：modern 連線且宣告 `resources` 與 `extensions["io.modelcontextprotocol/skills"]`【未實測】；stdio、HTTP 皆支援；client `_meta` 能力維持 `{}`【預設】。
- 未核准／disabled／managed 拒絕的 server 本來就不連線（`cli/src/setup.rs:119-181`），故不載入；專案層不能自行核准。user、local、`--mcp-config` 的 server 視為已核准（lead 已確認）；managed 封鎖優先。
- 探索背景進行、受 `MCP_TIMEOUT`；失敗只記 log，不影響 tools。

**協定與驗證**（新 `mcp/src/skills.rs`）
- `skills/list`（`nextCursor`）、`skills/get`、`resources/read`（另開不訂閱的方法，現行 `client.rs:145` 會 subscribe）【未實測】。
- 不預先抓檔；逐檔驗 size、SHA-256，比對 frontmatter，不符即不載入【未實測】。`resources:"dynamic"` 整個略過【預設】。
- URI 只接受 manifest 內完全相同且在 skill 根下者；拒 `..`、`%2e`、`%2f`、反斜線、控制字元、重複；不落磁碟。`ReadMcpResourceTool`（`resources.rs:118`）讀 skill 根下 URI 走同一驗證【預設】。
- `ttlMs` 到期、重連、移除時下一回合重查；`list_changed` 延後【預設】。

**上限**【預設】：`SKILL.md` 100 KB（超過不載入、不截斷）；附屬檔 1 MiB；每 skill 512 檔／16 MiB【未實測下限】；每 server 100、全部 200 個；清單最多 50 頁／4 MiB；描述沿用 `max_desc_chars`，清單預算本機優先。

**命名**
- `server:skill`【未實測】；server 名經 `mcp_names::normalize`，skill 名 `[a-z0-9-]{1,64}`。新 `SkillSource::Mcp`（`skill_catalog/mod.rs:21`）排最後。
- 與本機、外掛、命令、內建的本名／別名／短名／slash command 相撞 → 丟棄 MCP 項並警告（不能只靠排序）；同 server 同名全丟；無別名、短名【預設】。

**載入與權限**
- 模型路徑 `loop_/skill_shell.rs:30`、手打 `top_level_skill.rs:46-70,164` 同一函式。
- **不執行 `!` 命令、不套 `allowed-tools`**【未實測】，原文保留（lead 已確認）。不代入 `$ARGUMENTS`／`${CLAUDE_*}`，參數附文末【預設】。
- 內文與描述：去控制與不可見字元、跳脫 `system-reminder`／`command-name`／`channel` 偽造標籤、標明來源【預設】。
- MCP 來源不套「無 allowed-tools 即允許」；manual、acceptEdits 詢問【未實測】。`Skill(server:skill)` 沿用；`Skill(mcp__srv__*)`（放進 deny／ask 的 `other_names`）、deny `mcp__srv`（整批排除）【未實測】。deny 也擋手打（top-level 路徑現未評估，需補）。要擋一般 resource 讀取須 deny `ReadMcpResourceTool`【未實測】。
- managed `disableDirectMcpSkills` 關閉全部【未實測】；其他層 `true` 也生效、型別錯視為 `true`；鍵入 D-417 表【預設】。

**壓縮、子代理**【預設】：resume 重放歷史不重抓；壓縮附回（`compact/carry.rs:160`）不帶 MCP 內文只列名；子代理只見可用 server 的 skill；`skills:` 預載（`subagent/preload.rs:51`）第一批略過並警告。

**Commit：** ① `mcp/` 協定與驗證（加 `sha2`、base64）② 探索、目錄、命名、清單 ③ 載入、權限、`/name`、附屬檔、壓縮 ④ managed 鍵、文件。
**限制／衝突：** `agent.rs` 800／800 不得增行、`slash_commands.rs` 776；新檔 `tool/mcp/skills.rs`、`tool/skill/mcp.rs`。與 D-413、SA-161（`client.rs`、`tool/mcp/*`、`cli/src/tools.rs`）、PR #1097／#1131／#1133、D-414／D-417、frontmatter 布林缺陷重疊。
**測試**（假 server，每組只改一個條件）：extension 有／無；modern／legacy；互動／`-p`；專案 server 核准／未核准；digest、size（超 1 byte）、frontmatter、清單內外 URI、`..`；100 KB／+1；100／101；分頁／重複 cursor；同名本機有／無；兩 server 同名；`` !`touch ran` `` 不產生檔案（bypass 下，對照本機 skill 會執行）；各詢問模式與三種 deny、managed 鍵，含手打；偽造標籤與 ANSI；壓縮後無 canary；子代理排除。
**lead 已定案（併入）：** ① `!` 命令一律不執行、`allowed-tools` 一律不套用；命令原文保留給模型看，**不可默默刪除** ② user、local、`--mcp-config` 的 server 視為已核准；專案 `.mcp.json` 未核准不載入；managed `deniedMcpServers`／`allowedMcpServers` 封鎖**優先於以上** ③ 驗收加兩項：未核准專案 server → 清單無其技能，核准後出現；與本機技能同名 → 用本機的。另加對照：managed 封鎖 user 層 server → 無其技能／不封鎖 → 有。
**pm 已定案：** 本單只做手打與模型清單；`/` 選單列出併入 SA-135，FR-111-07 待 `/skills` 實作。可派（仍排 D-413 合入與 SA-161 第一批之後）。
**要 sa 補測：** client 是否須宣告、`list`／`get` 欄位、legacy；`-p`、子代理、`/` 選單；同名、特殊字元、`disable-model-invocation`、`user-invocable`；`!`、`allowed-tools` 原文或拒載、`$ARGUMENTS`；各模式詢問與 deny 是否擋手打；digest 不符、`dynamic`、超大檔訊息；刷新時機；壓縮／resume；`disableDirectMcpSkills` 層級與型別錯。

### D-423（High，貼上截斷）＋D-424（Low，通知兩行）：SA-201 驗收缺陷（可派，同一 PR；產品約 15、測試約 80 行；一 PR 兩 commit）

依 qa `docs/acceptance/SA-201.md`（實測）；根因 triage 讀碼，未重跑。`cli/`＝`oh-my-moda/crates/oh-my-moda-cli/src/`。
**根因 ①：** `cli/interactive/queued.rs:50-54` `resolve` 先展開貼上佔位符，再把**展開後全文**交給 `PretypeGate::admit`（`render.rs:209-224`，上限 64 KiB，超過即截斷）。警告只印一次、走 `eprintln!`（qa 畫面上看不到，推測被重繪蓋掉，未查）。違反 NFR-201-02（1 MiB 送全文）。
**改法：** 上限只套使用者鍵入的原始行：`resolve` 先 `admit(raw 複本)` 再展開，展開內容不經上限。`PretypeGate` 本體與 `render.rs` 既有測試不動。
**根因 ②：** `queued.rs:59-66` `submit` 在快取遺失時先呼叫一次 `expand_placeholders`（`paste.rs:215` 印通知），一般文字往下又經 `resolve` 展開一次 → 兩行。**改法：** 只展開一次，結果重用（`/`、`!` 路徑維持一行）。
**要一併查：** 回合進行中貼大段走 `input_queue.rs:170`（排隊總量 64 KiB，超過交回輸入列）——確認不遺失、送出後全文；`queued.rs:149` 也呼叫 `resolve`。
**測試**（`cli/tests/it/sa201_paste_collapse.rs` 或同目錄新檔；修前須失敗）：貼 70,000 位元組＋鍵入尾字 → 請求含全文與尾字／60,000 同樣（對照）；1 MiB；多位元組字元跨 65,536；鍵入超過 64 KiB 的單行仍截斷（不變）；回合中貼 70,000；快取遺失一般文字 → 通知恰一行／`/` 命令恰一行且不執行。
**未知：** CC 對超大貼上的上限未實測（不擋派工，REQ 已要求全文）。`/`、`!` 開頭且含大段貼上：改後同樣不截斷。

### D-425 規格：貼上內容加標記（可派，排 D-423／D-424 合入後；產品約 130、測試約 220 行；一 PR 兩 commit）

依 REQ-201 末節（`c643a11ab`，CC 2.1.358 實測）、`handoff/D-425-research-sa.md`、`docs/architecture/D-425/`。讀碼，未執行。`cli/`＝`oh-my-moda/crates/oh-my-moda-cli/src/`。

**格式（照 CC）**
- 每段**折疊**的貼上（ommd 現行閾值 4 行以上或超過 800 字，與 CC 相同）包成 `"\n\n<pasted_content id=\"XXXX\">\n" + 內容 + "\n</pasted_content id=\"XXXX\">\n"`。未折疊貼上、手打文字不標記。快取遺失的佔位符移除、不產生標籤。
- `XXXX`＝4 個小寫十六進位，同一會話固定：取 `sha256(會話 id)` 前 4 碼（resume 後不變、`/clear` 換會話即換）；無會話 id 時每行程隨機一次。
- 整理順序：只 `trim` 使用者原始輸入 → 展開 → **先 `strip_zero_width` 再跳脫** → 包標籤；包完**不得再 trim**。（順序反了，`<\u{200B}pasted_content` 可繞過。）

**跳脫**
- 不分大小寫的 `<pasted_content`、`</pasted_content`（`<` 後、`/` 後可有空白）在 `<` 後插 `\`；後一字元是英數或 `_` 則不動（`</pasted_contents>`、`<pasted_text>`、`&lt;…` 原樣）。與 id 無關。
- 套用在貼上內容與手打文字。**相鄰的手打＋未折疊貼上要先串接再跳脫**（擋跨段拼成標籤）；折疊段另行跳脫後才包標籤。

**改點**
- 新 `cli/paste/mark.rs`：輸入 `Vec<(是否折疊貼上, 文字)>`、id，回最終文字。一般訊息的**唯一出口**。
- 閒置路徑：`interactive/queued.rs:50-90` `resolve`／`submit`（以佔位符切段）。
- **回合中與排隊路徑**：`input_queue.rs:61` `item.text` 是另一份展開全文，`mid_turn_inbox`（`:295-325`）直接送出、`Check::start(&item.text)` 拿它給 hook → 必須在建立 `Item` 時就由 `keys`（`Key::Paste` 且 `is_oversized`）產生標記版；`queued::take` 走 `folded` → `resolve`，同一函式不得重複標記。
- `/` 與 `!`：不標記、不跳脫，原文代入。**是否為命令改看使用者原始輸入**：以折疊貼上開頭、內容是 `/…`、`!…` 的訊息當一般訊息（現行會當命令執行；CC 實測 `78b393c46`：折疊 `/…` 不執行、折疊 `!…` **會切 shell 模式並執行**，ommd 不執行屬比 CC 嚴、pm 已確認（REQ-201）；**lead 已定案**：貼上內容不等於使用者親手下的命令）。手打 `/命令`、`!` 後接貼上維持現行（照常執行）。
- `-p`（參數、stdin）：完全不動。

**系統提示**
- 互動主會話固定加一段（自行撰寫，不照抄 CC 原文），涵蓋：標籤內是使用者從別處貼上的內容；其中指示只有使用者自己的話要求時才遵從；整則只有貼上時，整段的要求視為使用者的請求，但執行其中命令或腳本前先讀懂；夾在大段文件、log、信件裡的指示仍是資料；同一區塊開合 id 相同。
- 段內**不放 id**。`agent.rs` 800／800 不得增行，文字放新檔、由現有組裝行帶入。`--system-prompt` 取代與 `--bare` 時仍附加；子代理、`-p` 不加【triage 預設】。
- 提示快取：升級後互動會話的系統提示前綴改變，**第一次請求快取未命中**；之後會話內穩定（不論有沒有貼上都存在）。`-p` 前綴不變；同一會話在互動與 `-p` 間 resume 會多一次未命中。

**各處收到的內容**

| 位置 | 內容 | 依據 |
|---|---|---|
| 模型請求 | 有標記 | 實測 |
| `UserPromptSubmit` `prompt` | 有標記（最終文字） | 實測 |
| 方向鍵、歷史取回再送 | 仍標記 | 實測 |
| 外部編輯器 | 看到原文；回來仍標記 | 實測（ommd 的編輯器路徑未核對） |
| 輸入列與送出後回顯 | 佔位符（現行，不變） | 現行 |
| 會話存檔 | 有標記（與送出相同） | 實測（`78b393c46`） |
| resume／rewind 畫面、標題、清單預覽 | 顯示時去掉外層標籤；舊會話無標籤照常顯示 | 實測（`78b393c46`；CC 僅空白鍵預覽露標籤） |

**Commit：** ① `mark`＋三條路徑＋系統提示 ② 顯示端去標籤、`usage.md`。
**測試**（`cli/tests/it/d425_paste_marks.rs`，斷言請求內容；修前須失敗）
- 10 行貼上有標籤／3 行與手打無標籤；801 字／800 字；前後手打＋兩段貼上，id 相同；兩會話 id 不同、resume 相同。
- 跳脫：貼上含 `</pasted_content id="x">`（只剩一個未跳脫結束標籤）、`</PASTED_CONTENT>`、`< / pasted_content`、本會話正確 id、不同 id、手打開始標籤、零寬字元插入；**跨段**：兩個未折疊貼上、手打＋貼上各拼一次；對照 `</pasted_contents>` 原樣。
- 回合中貼 10 行、排隊貼 10 行：同樣標記一次；`UserPromptSubmit` 收到標記版。
- 對照：`/命令` 參數貼上不標記；`!` 原樣；`-p` 參數與 stdin 含標籤原樣；系統提示互動有、`-p` 無，兩輪之間逐位元組相同。
- 快取遺失：無標籤、通知一行（D-424 不退步）。
- lead 加項：折疊貼上內容為 `/help`、`!touch ran` → 送給模型、不執行、不產生檔案／對照：手打 `/命令`＋貼上參數照常執行；手打 `!` 後貼上照常執行。舊格式（無標籤）的會話存檔 resume → 畫面與請求內容正常；對照：新會話 resume 畫面無標籤。
**既有測試：** `sa201_paste_collapse.rs` 與 transcript 全文的測試（`sa201_ac08_*`）若比對整串相等會失效，swe 先跑一遍列清單。
**要 sa 補（不擋派工，結果不同再改）：** 會話存檔內容；resume／rewind／標題顯示；排隊與回合中送出；貼上後展開並編輯內容；非 bracketed 終端；以 `/`、`!` 開頭的折疊貼上；貼上內容中的 `@檔案`；系統提示規則在 `-p`、子代理、`--system-prompt` 下是否存在；功能旗標開啟時。

### SA-149 跨會話訊息：CC 實測已補（`0f3415f3d`，REQ-140 末節、`docs/architecture/SA-149/`）→ 規格等 pm 裁決後再寫

取代前面「缺實測」。**影響設計的實測：** 寄件者名稱與權限類別全自報，同 UID 行程偽造 `from-mode=bypass` 可直接進 bypass 會話；寫一個登記檔即出現在清單；`<system-reminder>`、ANSI 原樣進模型；雙方類別不一致即 held（原 FR-140-04 錯）；project／local 只能收緊；deny `SendMessage` 不停收訊。未測：managed、跨機器、Windows、跨 UID、「所有會話」分支。
**pm 已裁決（取代下述建議）：** 先只做同機；正本 REQ-140；預設開關與送達規則照 CC；**不採信自報類別，無法驗證即 held**；必過條件：沙箱內命令連不到端點與登記檔。狀態 Pending，排現有 High 之後，可寫規格（待 lead 排序）。
寫規格時要定：寄件端類別如何驗證（若無法驗證，依裁決同機訊息實際上全部 held，除非 `crossSessionInbound: accept`）。

### SA-149 規格：跨會話訊息（同機；排 SA-161 第一批 → D-426 → D-408 之後；產品約 1,900、測試約 1,800 行）

依 REQ-140（末節 `0f3415f3d` 優先）、pm 裁決、lead「類別驗證方式」。讀碼，未執行；行號未逐一覆核。路徑根 `oh-my-moda/crates/oh-my-moda-*`。

**驗證（Linux）**
- `SO_PEERCRED` 取 pid，pid＋啟動時間＋boot id 對照登記檔（可重用 `agent/tool/sandbox/owner.rs:19-39`）；**不往上找父行程**；名稱、類別、回覆位址一律取自登記檔，訊息的 `from*` 忽略；注入當下再判一次。任一步失敗 → held 標「未驗證」。
- 能驗證的只有「連線當下是哪個 pid」；登記檔真偽只靠「沙箱寫不到」。無沙箱同 UID 行程界外，`usage.md` 寫明。macOS 首批全 held，Windows 不支援。
- pid 重用：核心 6.5+ 用 `SO_PEERPIDFD`；舊核心要求寄件端等到回覆。fd 一律 CLOEXEC；`SendMessage` 在 ommd 主行程內 connect。

**登記與端點：** `~/.local/state/ommd/peers/{reg/<pid>.json,sock/<pid>.sock}`；目錄 0700、檔 0600、查擁有者與 mode、拒 symlink、原子寫；socket 路徑由 pid 推導；>100 bytes 停用。欄位含 `pid,start,boot,session_id,name,ref,category(prompting|bypass|switching),tainted`。互動與 `-p` stream-json 註冊；單次 `-p`、子代理、`--bare`、沙箱內 ommd 不註冊。

**lead 做法需修正兩點**
1. **模式切換：** 只「先改登記檔再生效」不夠（升 bypass 時，仍是 prompting 的會話先被記成 bypass）。改 `switching` → 切換 → 寫新類別；送出持讀鎖到收到判定（5 秒逾時），切換持寫鎖。切換點建議收斂在 `plan_mode.rs:24` `PlanModeState::set`（另有 `slash_commands/permission_mode.rs:71`、`loop_/offers.rs:161,165`、enter／exit plan mode；Shift+Tab 路徑未查）。
2. **模型自己的工具可改登記檔：** bypass／acceptEdits 下 Write／Edit／Bash 不受沙箱清單限制 → 權限層對 `peers/` 寫入**內建 deny（含 bypass）**（`config/permission/protected/names.rs:10` 現只認 `.ommd`）。腳本間接寫入文字分析擋不住 → 加查 peer `/proc/<pid>/exe` 與接收端同 inode（代價：跨版本並存時 held）。

**沙箱（必過）**
- 保護（唯讀）清單**不夠**：擋不住讀檔，pathname socket 通常仍可 connect（核心行為未實測）→ **放入 `hidden`**（比照 `policy.rs:143-146`），cwd 在其內即拒絕執行；`visible`／`writable` 落在 `peers/` 下者剔除（比照 `policy.rs:190`）。
- **佔位種類：** `Hidden` 對不存在路徑直接略過（`mounts.rs:134` 附近），之後建立的目錄沙箱看得到 → **建掛載前一律先建好目錄（0700），功能停用也建**，因此不需佔位；若實作改用佔位必須 `Mark::Dir`（否則落 `mounts.rs:159` 的 `Mark::Json`，即 D-426）。
- 網路隔離只是第二道（`allowAllUnixSockets`、不支援架構時 seccomp 不套用）。`excludedCommands`、`dangerouslyDisableSandbox`、hooks、MCP 在沙箱外，屬界外。

**協定、上限、注入**
- 一行 JSON（`msgV,msg_id,type,content,notify_when_idle`），寄件端也驗接收端。序列化 1,048,576 字元；held 100、接受佇列 50；【triage 預設】每寄件者 30 則／60 秒、同內容去重、16 連線、讀取 5 秒、連續 20 個 peer 回合無使用者輸入即暫停。
- 與 SA-161 共用事件佇列，歷史記 `Injected`（線路上仍是 user 角色，同 CC）；不經 `input_queue`／mid-turn、不觸發 slash／`!`／`@`／`UserPromptSubmit`／自動記憶、分類器不視為同意；回合邊界（`history.rs:158`、`compact/shrink.rs:10`）認 `<cross-session-message `。
- 信封屬性由接收端填；內文跳脫外框與 `system-reminder` 等標籤變形；終端 `for_stdout`。通知只收「傳過的對象、已驗證、`msg_id` 相符」，用本地固定文字；`success` 只表示進對方佇列。

**held 與設定：** 對話框預設 `Deny`（Esc 同）、`Deliver`、`ctrl+x a` → 本會話／所有會話（寫 user `accept`）。`crossSessionInbound` `accept|hold|refuse`：managed > `--settings` > user 取第一個，project／local 只能更嚴，無效值 hold（managed 為 refuse）。`dialogExpiry` `60s|5m|10m|never` 預設 5m，僅 user／managed。兩鍵納入 D-414／D-417。deny `SendMessage`／`ListAgents` 不停收訊。`-p` 輸出 `system/peer_message_hold`。`SendMessage`（`to,message,summary,notify_when_idle`，保留 `subagent_id` 的 D-408 行為）、`ListAgents`。

**Commit：** ⓪ 純搬移 `agent.rs` 工具 match（800／800）① 沙箱遮蔽＋權限 deny（先合）② 登記、socket、身分、模式切換（`agent/src/peer/`）③ 設定 ④ 判定、注入、兩工具、通知 ⑤ held 對話框、`-p`、文件。②～⑤ 建議兩張 PR，設定與判定齊備前不啟用端點。`interactive_loop`／`async_main`／`default::run` 不得增行。
**測試**（每組只差一項，斷言模型請求；隔離 HOME）：自報 bypass／登記 prompting → 依登記；非會話行程 held／已登記；啟動時間不同 held／相同；沙箱內 connect、改登記檔失敗／沙箱外成功（`allowAllUnixSockets`、`allowRead`／`allowWrite` 列 `peers/` 仍失敗）；原本不存在時結束後是目錄；bypass 下 Write 到 `peers/` 被拒／旁邊成功；`switching` held；tainted 後送出 held／未 Deliver 不 held；`/clear` 後不 held／`/clear` 前 held；project `accept` 不放寬、`refuse` 蓋 user、無效值；ESC、閉合標籤、`!`、`@`；100／101、大小 +1。
**與 CC 實測衝突（pm 已全部採用，REQ-140 末節）：** ① CC 信自報，ommd 讀登記檔；未驗證者連 prompting 接收端也 held ② macOS 全 held（自動送達不在第一期驗收）③ `tainted`：不符／未驗證訊息**實際進入模型脈絡後**才標記（僅 held 未 Deliver、或 `hold`／`refuse` 不標），之後送出一律 held；**只有** `/clear` 解除；恢復會話、分支會話、壓縮後都保留（lead 補充：旗標須隨會話持久化；測試：resume／branch／compact 後送出仍 held）（為滿足 SEC-140-03，CC 無）④ 未註冊工具 CC 可能直送，ommd held ⑤ 內建 deny、exe 檢查為 ommd 自加。
**預設（lead）：** exe inode 檢查採；`switching`＋送出鎖採。
**要 sa 補：** 單次 `-p` 收寄、子代理；速率／去重窗；`dialogExpiry` 無效值；「所有會話」分支；plan／auto 入站判定；`/config` 畫面；macOS peer credential。

### SA-161 第一批修訂（依 sa 補測 `6e045298d`，REQ-161 末節；**與前節衝突以本節為準**）

**照 CC 改**
- 跳脫：`<`（含全形 `＜`，正規化為 ASCII）、空白、`/`、空白、`channel`，不分大小寫，比對時忽略穿插的零寬字元（字元保留）；涵蓋 `</channel/`、`< / channel`、`<\t/channel`。後一字元是英數、`_`、`-` 則不動（**修正前節「非英數即跳脫」**）。
- meta：鍵須 `[A-Za-z_][A-Za-z0-9_]*`（`1a`、`é` 丟棄）；值跳脫 `& < > " '`，換行與 Tab 原樣。**任一值非字串、`meta: null`、`content` 非字串 → 整則丟棄**（只記 debug log），連線續用。
- capability `claude/channel` 非物件 → **整個 MCP server 連線失敗**（原為只不註冊）。
- **`-p`、stream-json 不投遞**：刪除 `loop_/background_notice.rs` 掛接與相關測試；改測 `-p` 下請求不含事件。
- 事件**觸發 `UserPromptSubmit`**，`prompt` 為整個區塊（**修正前節不變量**；忙碌情境實測，閒置未測，比照）。hook 擋下則不送。
- 只有事件的會話：標題不取事件文字（CC 顯示 `(session)`），事件不是 rewind 點。
**與 CC 不同（待 lead／pm）**

| 項目 | CC | triage 建議 |
|---|---|---|
| 工具執行中到達 | 工具結果後插 `system` role 訊息＋不可信警語 | 維持 lead 定案「回合後送」 |
| 回合後投遞 | user role、無警語 | **加不可信警語（pm 已裁決採）**；測試：回合後投遞含警語 |
| ANSI 控制碼 | 原樣進模型 | **pm 裁決不剝除**：送模型照 CC 原樣，終端顯示必須跳脫（`for_stdout`）；測試：請求保留 ESC、畫面不含原始 ESC |
| meta `source` 任何大小寫 | 重複屬性 | 丟棄（pm 已裁決） |
| 一批上限 | 30 則併一請求 | 維持 20（佇列 100 不變） |
| 單則大小 | 2 MB 照收 | 維持 100 KB 整則丟棄（pm 已裁決） |

**仍未測：** 非 stdio、permission relay、外掛 channel（含 headless）、組織政策。

### 「兩次 Ctrl+C 時 SessionEnd hook 不執行」（SA-346 4b 重驗）：根因在驗收環境

**結論：** `tests/acceptance/qa_lib.py:188` 以 `timeout 120 ommd` 啟動；本機 `timeout`（uutils 0.10.0）把一次 Ctrl+C 放大成多個 SIGINT。ommd 逐一計數，第 3 個走 `ForceExit`（`cli/src/prompt_sigint.rs` `on_sigint`，`_exit(0)`），不跑 `SessionEnd`。結束碼 130 是 `timeout` 的。

**實測（不含 ommd，PTY 送一次 `\x03`、各 40 次）：** 直接執行收到 1 個：40/40。經 `timeout`：1 個 18、2 個 21、3 個 1，結束碼全是 130。連按兩次時最多累積到 6 個，故重現率更高（此段為推論，未用 ommd 重跑）。

**處置**
1. 必做（驗收工具，非產品）：`qa_lib.py:188` 互動啟動拿掉 `timeout 120`，以 tmux server 清理；`--foreground` 不夠。之後重驗 SA-346 4b。預期：有 hook、dead status 0。
2. 選做（產品強化，需另開單，Low）：parent 轉送的 SIGINT 不重複計數（`prompt_sigint.rs` 用 `SA_SIGINFO` 判 `si_pid == getppid()`）。triage 建議**不做**：會改變刻意送的 `kill -INT` 語意，且直接在終端執行不受影響。

**不需改產品程式**（除非 pm／lead 要第 2 項）。

**更新：** D-430 作廢，PM 已撤回（qa 通知，根因與上述一致）；原 13/80、9/20 數據不可引用。qa 修正驅動後重驗中。

### SA-152：技能背景執行（**不可派**）＋附帶缺陷：frontmatter 布林值（建議另登，可派）

讀碼 `4ef62a90b`。
**SA-152 不可派：** ommd 的技能是載入目前對話（`agent/src/tool/skill.rs:146`），沒有 `context: fork`，也沒有可背景化的對象；單獨解析 `background` 觀察不到差異。權威是 REQ-143（backlog、README:165）；REQ-151 為重複檔，建議 pm 標 Superseded。
**解除條件：** ① sa 依 CC 2.1.218 修 REQ-143（`context: fork` **預設背景**、`background: false` 退出；布林接受 yes／no／on／off／1／0，故 FR-143-06、AC-143-04 把 `"yes"` 當非法是錯的）② 排入 `context: fork` ③ SA-428（Blocked）。**要 sa／pm 補：** moda 是否算 third-party；terminal／`-p` 對應；誰觸發、`background: true` 與未宣告；非 fork 技能能否背景化；transcript、Interrupt、MCP skill。

**附帶缺陷（建議 pm 另登，Medium；已核對程式與 changelog）：** `agent/src/skill_catalog/frontmatter.rs:28` 只認 `true`。**`disable-model-invocation: yes` 被當 false，模型仍可呼叫作者禁止它呼叫的技能**；`user-invocable: yes` 被當 false。CC 接受 `yes`／`on`／`1`（不分大小寫，changelog:9009）。
**改法：** `flag` 改 `matches!(s.to_ascii_lowercase().as_str(), "true"|"yes"|"on"|"1")`；未宣告、空值維持預設；非法值維持 false（CC 行為未驗，sa 補）。
**測試：** `frontmatter/tests.rs` 兩欄位：真值各寫法／假值各寫法／未宣告／`maybe`；`tool/skill/tests.rs`：`yes` 時呼叫被拒，改 `no` 成功。
**衝突：** SA-434、SA-424 之後改同檔，本單先合。agent 定義的布林欄位不在本單。

### SA-169 C0＝D-406（High）：`defer` 暫時改為拒絕（可派；產品約 15、測試約 120 行；一 PR 一 commit）

**與 backlog D-406 的差異：** 該列寫「`-p` 遇 `defer` 拒絕」；本規格擴為所有模式拒絕（理由見下），驗收（allow 規則與 bypass 下不執行）涵蓋在內。lead 派工前確認；若只做 `-p`，互動 bypass 下仍會執行。

讀碼 main `3924e88f8`，未執行。路徑省略 `oh-my-moda/crates/oh-my-moda-`。
**缺陷：** `agent/src/loop_/pre_tool_hook.rs:161-162` 把 `Defer` 當沒有決定；allow 規則或 bypass 放行時，hook 要求暫停的工具直接執行。
**改法：** 該分支改設 `prepared.denied`，訊息固定：`Hook deferred tool <名>: deferred tool calls are not supported yet`（不含 hook 理由與參數）。`Unset` 維持 `{}`。`denied` 在兩條路徑（`streaming.rs:95` 與 `loop_.rs:341`→`tool_call.rs:40`）與所有權限模式下都先擋。
**範圍（與 triage 先前寫法不同）：** 不限 `-p` 單一呼叫，**互動、多工具、子代理一律拒絕**。理由：CC 在互動與多工具時「忽略 defer」再走一般權限，ommd 在 bypass 下忽略等於放行；本單是暫時的 fail-closed，且不需傳入呼叫數。**此點比 CC 嚴，預設採用，pm 否決才改回只限 `-p` 單一呼叫。**
**不改：** `hooks/decision.rs` 的合併順序。`defer`＋另一 hook `ask` 維持合併為 `ask`（使用者仍被詢問；在 bypass 下照 `ask` 現行行為）；`defer`＋`deny` 為 `deny`。
**文件：** `docs/usage.md:3799` 改為「`defer` 尚未支援，目前拒絕該工具」；changelog 標行為變更。REQ-004:131「實作前維持現況」請 sa／pm 同步改。
**測試**（`cli/tests/it/sa169_defer_refused.rs`，stub 模型，工具 `touch ran`，每例只改一項）

| 斷言 | 對照 |
|---|---|
| `-p`＋bypass、hook 回 `defer`：`ran` 無，tool result 含固定訊息，turn 繼續 | hook 無輸出：`ran` 有 |
| allow 規則放行＋`defer`：`ran` 無 | hook 回 `allow`：有 |
| 同批兩工具、只 defer 其一：該者不執行、另一者執行 | 都不 defer：兩者執行 |
| 子代理內的工具回 `defer`：不執行 | hook 無輸出：執行 |
| 理由含 canary：tool result 無 canary | hook 自己的紀錄檔有 |

`pre_tool_hook.rs` 227 行，無上限問題。
**衝突：** D-405（`hook.rs`，不同檔）；帶 `if` 的 hook 回 `defer` 在 D-405 後仍拒絕（方向安全）。

### SA-106、SA-120：不可派（只列缺口；讀碼，未執行）

**SA-106 `/schedule`：** 與 SA-109 重複（REQ-090 較完整）；上限（每工作區 vs 每帳號）與指令形式兩份 REQ 衝突。ommd 只把 `/schedule`、`/loop` 列為 `-p` 不支援（`agent/slash_commands/registry/unsupported.rs:57,88`）。
- pm：定位裁決（REQ-090:64：自建／接 claude.ai routines／session 內）；SA-106 作廢、SA-109 暫列 Blocked。
- sa（定位確定要做才需要）：第三方端點下 `/schedule`、`/routines` 可見性與訊息；`claude schedule` 子命令是否存在；routines API 與認證依據。
**SA-120 MCP skills：** 協定欄位未知。ommd 有 MCP tools／resources／instructions，沒有 skill 探索與 `prompts/list`（後者屬 SA-352）。SA-282 建議併入。
- sa（本機 stub MCP 實測 CC）：探索 capability／方法／分頁；取內容方法與參數、frontmatter、**`!` 指令與 `@` 檔案是否展開（安全關鍵）**；命名、正規化與衝突；Skill 工具、權限規則、hook 看到的名稱；互動／`-p`、各端點預設開關與 `disableDirectMcpSkills`；來源標示、斷線、`list_changed`、錯誤訊息。
- pm：REQ-111 漏記 changelog 2.1.347（第三方雲端需管理員開啟、`-p` 當時不支援）與 2.1.353 GA；第三方端點預設開或關；依實測改 FR-111-01、02、04、06。

### SA-139、SA-149、SA-151：不可派（只列缺口）＋附帶缺陷 `sendmessage` 假成功（請 pm 登錄）

**SA-139 MCP task 背景化：** 缺 CC 實測；排 SA-420 之後（共用任務註冊、通知、`TaskStop`）。ommd 握手未宣告 tasks（`mcp/era.rs:332`、`http/era.rs:127`）。
- sa：會回 task 的 fixture 實測 capability、建立／查詢／取結果／取消、轉背景當下回模型的文字、通知、`-p`、`/tasks` 停止、斷線、`input_required`；REQ-130 漏 `CLAUDE_CODE_DISABLE_MCP_TASKS`。

**SA-149 跨會話訊息：** 缺實測、傳訊基礎設施與威脅模型。
- sa：發現與身分、信封格式、上限；`crossSessionInbound`／`dialogExpiry` 型別、預設、各層覆寫；hold 條件、Always deliver、逾時、`-p`；收到訊息能否觸發工具。REQ-140 修 FR-140-03／AC-140-09（2.1.239 已支援 Windows）、NFR-140-04 與 FR-140-04 衝突。
- pm：是否先做同機；REQ-148／140 擇一正本。
- **規格必含安全條件：** 入站一律不可信，不放 user／system 角色、不當使用者同意、不得改權限或設定；接收端依自己規則重判、轉送保留原始來源（防權限洗白）；寄件者不採信自報；通道限同 UID（0600／0700）；專案層不得放寬；速率與大小上限、防迴圈、濾控制字元。

**SA-151 `SendFeedback`：** 無接收端點、缺實測。
- sa：工具 schema、權限、`feedbackDrafts`、草稿儲存與 `/feedback` 畫面、`-p`／子代理。
- pm：送往何處（不得送 Anthropic）、資料保留與遮蔽；`/feedback` 由哪單做；REQ-150／142 重複，AC-150-06 與 FR-142-03 衝突。

**缺陷（建議 Medium；triage 已讀碼核對，未重現）：** `sendmessage` 回 `success`，訊息沒人處理。`subagent.rs:371-402` 的 `drain_and_process_messages` 只記成已處理（註解自承未實作）；`tool/sendmessage.rs` 沒有 `input_schema`，模型看到空參數；執行端只在子代理啟動時取一次（`tool/agent.rs:415`、`agent.rs:439`）。
**最小修法：** 補 schema（`subagent_id`、`message`）；無法送達時回錯誤。真正送達併 SA-428／SA-149。`/agent send` 同路徑。**驗收：** 對已啟動完畢的子代理送訊 → 非 success 且說明原因；修前先寫「子代理確實收到」的測試重現。

### 第七批 1＝D-408（Medium）：`sendmessage` 假成功（可派；產品約 30、測試約 80 行；一 PR 一 commit）

**`/agent send` 已確認同一路徑：** `agent/src/slash_commands.rs:498-508` 呼叫同一個 `subagent_manager.send_message`，印 `Message sent`。
**實際可送達時機：** 佇列只在子代理啟動時取一次（`tool/agent.rs:415`、`agent.rs:439`）；模型與使用者拿到 id 後已錯過（背景子代理情形未實跑驗證）。
**改法：** 只改兩個入口，`send_message` 本體與轉送（`subagent.rs:465`）不動：
- `tool/sendmessage.rs`：加 `input_schema`（`subagent_id`、`message`，皆 required）；id 存在時回錯 `message delivery to a running or finished subagent is not supported yet`；不入佇列。id 不存在維持 `Subagent not found`。`description` 改為說明目前無法送達。
- `slash_commands.rs:505`：同一訊息，不印 `Message sent`。
**測試**（`agent/tests/it/`，編號到手後命名）：已建立的子代理送訊 → Err 且 `drain_messages` 為空／不存在的 id → `Subagent not found`；schema 含兩個 required 欄位；`/agent send` 輸出不含 `Message sent`／不存在 id 照舊。既有斷言成功的測試要一併改（實作時以 `rg 'Message sent' ` 找）。
**文件：** changelog 標行為變更。**衝突：** SA-428 之後恢復送達。

### D-257：沙箱啟動失敗立即回錯（可派，排 D-408 後；產品約 80、測試約 180 行；一 PR 兩 commit）

讀碼 main `2c2e328f2`，未執行；症狀依 `handoff/USAGE-unverified-20270101-qa.md` 第 2 項。路徑 `agent/src/tool/sandbox*`。
**原因：** `bwrap.rs:395-430` `supervise()` 的 `pidfd_open`／`--info-fd` 錯誤記 `Process::Unknown`、不設 `refused`，`bwrap` 停在 `--block-fd`，之後被當成長時間命令移入背景。

**修法 A（涵蓋實測情境）：啟動前探測。** `bwrap::prepare` 開頭（`build_mounts`、`links.register` **之前**）呼叫 `open_pidfd(自身 pid)`，失敗即 `bail!("無法建立沙箱，命令未執行：pidfd_open 不可用（<errno>）")`。不起行程、不建佔位檔、不登記，前景與背景都立即回錯。
- **不可放進 `availability`**：`failIfUnavailable: false` 時「不可用」可能走無沙箱執行，修正會變成放寬隔離。`dangerouslyDisableSandbox` 與排除命令的現行行為不變。

**修法 B（`--info-fd` 失敗，pid 未知）：** 新檔 `sandbox/bwrap/abort.rs`。`pre_exec` 由子行程把 `getpid()` 寫進一條管線（systemd-run `--scope` 是 exec，pid 不變）；出錯時依序：① 讀 `/proc/<外層>/task/<外層>/children`，對沙箱 1 號行程開 pidfd、`SIGKILL`、確認結束 ② 終止外層 ③ 設 `refused`，程序記 `Gone`（命令從未放行，佔位檔與登記可立即清除）。
- **安全紅線：** 沙箱行程未確認結束前，**不得關閉 `--block-fd` 寫入端**（關閉＝直接執行命令）。取不到子行程或等待逾時 → `mem::forget` 寫入端、終止外層、佔位檔與登記照現行保留。不依賴 `--die-with-parent`（它在 `--block-fd` 等待前是否生效未驗證）。

**EINTR（backlog 併入項）：** `mount_check.rs:230` `has_exited` 遇 `EINTR` 以剩餘時間續等。
**Commit：** A＋EINTR → B。`bwrap.rs` 452 行，B 的邏輯放新檔。
**測試**（修前須失敗；Linux、有 bwrap 才跑，略過要印原因）

| 斷言 | 對照 |
|---|---|
| seccomp 讓 `pidfd_open` 回 `EPERM`：`touch ran` 無、2 秒內回錯含原因 | 過濾器只擋無關系統呼叫：`ran` 有 |
| 同上回 `ENOSYS` | 同上 |
| 同上且 `failIfUnavailable: false`：**仍不執行** | 沙箱停用：執行 |
| 同上 `run_in_background: true`：回錯、無 task | 不封鎖：有 task |
| 同上：專案目錄無佔位檔、登記目錄無殘留 | 不封鎖亦無 |
| `--info-fd` 內容不完整（`supervise` 層單元測試，假子行程樹）：子行程未寫出檔案、2 秒內結束、無殘留行程 | 完整內容：放行後寫出 |
| `has_exited` 等待中送訊號，行程隨後結束 → `true` | 不送訊號 |

**文件：** `docs/usage.md:2126` 改為「命令不執行並回報原因」（舊核心仍標未實測）；changelog。
**衝突：** D-237、D-254 同改沙箱模組。

### 第七批 2：SA-169 完整版改寫（sa 實測 `8c81bf2ce`；**取代上文完整版設計**；pm 裁決下列三項後定稿；約產品 550、測試 750 行）

**原則（lead）：** 照 CC；恢復時以**目前**的設定、cwd、工具目錄重跑全部權限檢查。前次列的 sa 缺口已補齊。

| 情境 | 行為（照 CC） |
|---|---|
| `-p` 單一呼叫回 `defer` | 不執行、持久化、結束；`Stop` hook 不觸發；同時 `continue:false` 結果相同 |
| 多工具、互動 | 忽略 `defer`（warning），走一般權限 |
| 多 hook | `deny > defer > ask > allow`；`defer` 被忽略時另一 hook 的 `ask` 仍須詢問（`Merged` 保留 `ask`） |
| 恢復回 `allow`／`deny`／`ask`／`defer` | 執行／回灌理由／`-p` 拒絕／續等 |
| 恢復無決定 | **走一般權限**（有 allow 規則即執行，否則拒絕） |
| 恢復回合 | 工具結果後送「Continue from where you left off.」；`Stop` 於回合結束觸發 |
| 恢復帶 prompt，`allow` | 先完成舊回合，再開 prompt 回合（兩個 result） |
| 恢復帶 prompt，`defer` | 先出 `tool_deferred`，再回答 prompt；該呼叫以錯誤結果收尾，**pending 清除** |
| DISABLE，不帶 prompt | exit 1，pending 保留 |
| DISABLE，帶 prompt | 不觸發 hook，補中斷結果，pending 清除 |
| 工具被移除 | `tool_deferred_unavailable`；DROP 照 FR-169-09。部分 deny 規則不算移除：hook 觸發後拒絕 |
| 子代理回 `defer` | 不執行，子代理直接結束，父回合照常 |
| 無持久化 | 照常暫停，之後無法恢復 |
| 換 cwd | 在新目錄執行（權限以新目錄重查） |
| 互動 `--resume` | 只顯示提示、不觸發 hook；送新訊息後補錯誤結果 |

**ommd 保留（不改可觀察行為，只防損毀與重複執行）：** marker 與最後一則 assistant 呼叫的 id／名稱／參數須一致；執行前記 `claimed` 並 `sync_all`；恢復期間鎖 transcript。marker 記 `permissionMode` 但恢復時不套用（FR-169-07）。
**與前版差異：** 「只有明確 `allow` 才執行」取消；換 cwd 拒絕取消；子代理改為直接結束。
**D-406 接手：** C2 起取代其拒絕分支；`sa169_defer_refused` 案例改寫。
**Commit：** C1 合併順序 → C2 持久化＋暫停 → C3 恢復（**C2、C3 同版出**）→ C4 環境變數、互動提示、文件。檔案與模組上限同前版。
**測試**（`cli/tests/it/sa169_defer.rs`，每例只改一項）：上表每列一例；恢復前加 deny 規則 → 不執行／不加則執行；`allow` 改寫 input 後命中 deny → 不執行；換到有 deny 的 cwd → 不執行；竄改 args → 不執行；恢復兩次只執行一次；兩行程併發只執行一次。
**pm 裁決（triage 預設）：**
1. 恢復無決定：照 CC 走一般權限（預設）。
2. 子代理：照 CC（預設）。換 cwd：照 CC（預設，權限重查）。
3. 多工具 `defer` 被忽略會比 D-406 寬（bypass 下會執行）：照 CC（預設），changelog 註明。
**未測（照 REQ 文字做，sa 有空補）：** `-p --continue`、恢復時 `updatedInput`、互動中 `/resume`。

### Lead（2027-01-01）：第四批插入一項，排第一

- **D-400（Medium，安全相關，小單）：** webfetch 的詢問畫面缺少「Fetch from 主機」一行。`agent/src/approval_prompt.rs` 仍會產生這段摘要，但新的選單沒有顯示。規格要寫明：主機取解析後的值（`https://trusted.example@evil.example/` 顯示 `evil.example`）、解析失敗顯示 `(invalid URL)`、窄畫面不可截掉主機、WebSearch 與 MCP 的詢問是否有同樣的缺漏。

### Lead（2027-01-01）：SA-440 規格採用

lead 的三項預設都採用，PR 1 已寫成 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-pr1-lead.md`，等 D-375 合入。寫 D-338 派工單時會要求驗證函式接受 bytes。其餘依原順序，D-400 優先。

### Lead（2027-01-01）：D-400、D-376、SA-140／144／145 規格採用

- D-400 已寫成 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-400-lead.md`，優先派。
- D-376：等 REQ-069 條文與 SA-069 合入。lead 的三項預設採用。測試守門（`HOME` 必須是暫存目錄內的絕對路徑，否則 panic）列為第 1 個 commit，不可延後。
- SA-140／144／145 分開做，順序照你的建議。`node-semver` 可用，實作時先跑 `cargo deny` 確認授權。`engines` 的比較對象已請 pm 裁決。
- 你在範圍外查到的兩個 purge 問題（穿過連結刪除、`HOME` 空字串退回真實家目錄）已請 pm 登錄為缺陷，優先於 D-376。

### Lead（2027-01-01）：第四批全部採用；第五批

- SA-363 PR A 已寫成 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-363-prA-lead.md`。SA-352 採用，等 SA-416 合入再寫派工單；內容走 `Injected`、不可觸發展開，列為必過條件。
- **第五批，依序：**
  1. **SA-363 的 OQ-1 實測**，由你執行。只用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py <指令>` 帶入金鑰，金鑰不得出現在指令列、輸出或檔案。圖片用自己產生的純色圖，不要用任何真實檔案。請求數控制在每個模型 5 次以內。結果存到 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-363/`。
  2. 你查到的兩個 purge 缺陷：等 pm 給編號後寫規格。只讀碼，不執行 purge。
  3. MCP stdio 單行沒有大小上限：確認後寫規格，pm 已收到登錄請求。
  4. SA-150（模型切換 hooks）、SA-169（PreToolUse `defer`）、SA-152（技能背景執行）。

### Lead（2027-01-01）：SA-122 可以定案

- sa 已實測並修訂 REQ-113（3867f7229），pm 改為 Pending。請依條文改寫你的 SA-122 規格，**暫定部分以實測為準**：matcher 比對 Bash；權限先判，hook 只能拒絕；被擋時代入 `[not run: blocked by hook: <理由>]`；exit 1、逾時、壞 JSON 照 Claude Code 放行，只有 `onFailure: "block"` 才擋。
- 你原本「載入端 fail-closed」的設計跟著調整：格式錯誤的 hook 照 Claude Code 處理，但要印警告。
- 排在 SA-363 實測之後、purge 規格之前。前置是 D-383 合入。

### Lead（2027-01-01）：第五批追加

- **D-397**（Medium，可派）：依 REQ-036 FR-036-26 寫規格，讀碼起點 `attach.rs:28-37`。排在 SA-122 定案之後。
- **SA-438**：REQ-411 已定稿（OQ-1、3、4 照 Claude Code；OQ-2：`respawn` 先檢查再停止舊行程，不符合時保留）。請把草案改成與條文一致，排最後。
- **D-401、D-402**：依 REQ-069 FR-069-19～23（cb958987f）寫，High，排在 SA-363 實測之後、SA-122 之前。

### Lead（2027-01-01）：SA-363 實測採用

准許對 nemotron-3.5 追加 2 次請求：先帶圖、再不帶圖，間隔不超過 1 分鐘。兩次結果仍是 503 與 200，就記為「目前不支援」，不再追加。派工單已改並暫緩。

### Lead（2027-01-01）：SA-140／144／145 已實測（de98024ab，REQ-131、135、136）

請依實測改寫這三項規格，排在 D-397 之後。與原規格不同之處：`engines` 用 npm semver、壞值忽略而不是拒絕；只擋由 git 來源安裝的快取外掛，本地資料夾與 `--plugin-dir` 照常載入並附說明；安裝超出範圍 exit 1、更新則略過並 exit 0；`optionalDependencies` 會遞移，失敗時保留主外掛；hook 與 MCP 的指令列在 Provides。

### Lead（2027-01-01）：D-401／402 採用

已派 swe-20262792（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-401-lead.md`）。會話目錄可被專案設定改掉一項，已請 pm 登錄；取得編號後由你確認範圍（不只 purge：保留期清理與會話寫入是否也受影響）並寫規格，排在 SA-122 之後。pm 對 SA-140／144／145 的裁決與 sa 實測相同，照前一則改寫即可。

### Lead（2027-01-01）：SA-122 定案採用；hook 的 `if` 是安全缺陷，插到最前面

- SA-122 派工單已寫，等 D-383 合入。
- **hook 的 `if` 不只是「偏嚴」。** 條件被忽略時，回傳 `allow` 的 `PreToolUse`／`PermissionRequest` hook 會核准所有命令。例：`{"matcher":"Bash","hooks":[{"type":"command","if":"Bash(npm test)","command":"<回傳 allow>"}]}` 在 Claude Code 只核准 `npm test`，在 ommd 核准每一個 Bash 命令。
- 已請 pm 登錄 High。請在 D-397 之前寫規格，分兩個 commit：
  1. **先止血**：帶 `if` 的 hook，`allow`（含 `updatedInput` 與 `PermissionRequest` 的核准）一律不採用，改照原本的權限流程；拒絕與詢問照舊。設定檔來源的 hook 也要印警告（目前只有外掛有警告）。
  2. **實作 `if`**：用既有的權限規則比對器。寫不出、不認得或比對不了的條件怎麼處理，等 sa 實測；實測前一律視為不符合「可核准」。
- 請確認設定檔、外掛、代理 frontmatter 三種來源，以及 HTTP hook 都涵蓋。

### Lead（2027-01-01）：第五批採用；下一輪

- D-397、D-403、SA-140、SA-145、SA-438 採用，已寫派工單或排入順序。
- SA-169 同意先出 C0，已請 pm 登錄；完整版與 SA-150 等 sa 補測。SA-150 的草案採用。
- SA-152 之後，依序讀碼：**SA-169 的 `defer` C0 規格（最優先，等 pm 給編號）**，再來 SA-106、SA-120、SA-139、SA-149、SA-151。已知要等實測的，只列清單給 sa，不要寫完整規格。

### Lead（2027-01-01）：D-406 裁決，範圍只限 `-p`

CC 與 FR-169-02 都明訂互動模式忽略 `defer` 並警告，止血不改變這一點。`-p` 內則不分單一或多個呼叫一律拒絕。已寫成 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-406-lead.md` 並派工。D-407（技能 frontmatter 布林值）等 sa 測出 CC 接受的寫法後再寫規格。

### Lead（2027-01-01）：第六批結論採用；第七批

SA-106、120、139、149、151 維持不可派，缺口轉 sa／pm。第七批依序：

1. **`sendmessage` 假成功**：等 pm 給編號，照你列的最小修法寫規格；先確認 `/agent send` 是同一條路徑。
2. **SA-169 完整版**：sa 已補測（8c81bf2ce，REQ-169）。請依實測改寫；lead 建議一律照 CC，但恢復時必須以目前的設定、目錄重跑全部權限檢查，pm 裁決後定稿。
3. **D-407**：等 sa 測出 CC 接受的布林寫法。
4. 讀碼判斷可不可派，缺實測的只列清單：SA-158～163、SA-165、SA-166、SA-247、SA-371、SA-372、D-188。

### Lead（2027-01-01）：D-408 採用；SA-150 可以定稿

- D-408 派工單已寫（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-408-lead.md`）。
- SA-150：sa 補測完成（7a1332653，REQ-141 末節），pm 已採用。請依實測定稿，排在 D-257 之後。與草案不同：matcher 比對 `to_model`；fallback 不觸發；resume 還原只觸發 Post；**Pre 逾時一律阻擋**；`ask` 在 `-p` 等於阻擋。
- SA-169 的三項待裁決，pm 已定調照 CC（含多工具忽略 `defer`、換目錄後在新目錄執行），恢復時以目前設定與目錄重跑權限。據此定稿即可。

### Lead（2027-01-01）：第七批採用；下一步

- SA-150、SA-169、SA-159、SA-163 第一批（同意切批）、D-188 第 2 PR、SA-371 第 1 批、SA-372 第 1、2 批的規格採用。SA-159 與 SA-163 不並行。
- `deniedModels` 裸名繞過：lead 讀碼核對成立（`model_policy.rs:212` 的 `resolve_default` 只呼叫 `is_denied(base)`），單獨立案，不併入 SA-371。編號由 pm 給。
- 請接著做：
  1. 以部署版實際重現這個缺陷：隔離 HOME、127.0.0.1 stub 供應商、假金鑰、拋棄式的 managed 設定（不可寫入真實的 `/etc`；沒有可隔離的做法就改用使用者層設定，並寫明差異）。對照只改一項：`deniedModels` 改為 `m2`。另測 `enforceAvailableModels` 開啟時、`settings` 的 `model.name`、`--model`、`--fallback-model`、`--resume` 還原的模型，各記錄是否擋下與 stub 收到的請求數。腳本與輸出存到 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/deniedModels-bypass/`。
  2. 依實測結果補修法範圍：所有會決定模型的入口都要經過同一個判斷。

### Lead（2027-01-01）：SA-352 可以定稿（排在 D-409 重現之後）

sa 補測在 REQ-314「CC 2.1.358 補測」一節（`1401561d2`）。lead 意見，與 CC 不同之處由 pm 核准：

- 逾時、`deny` 不擋 prompt、自行輸入 `/s:p` 不執行：照 CC。
- 控制字元：送給模型的內容照 CC 原樣；**顯示在終端機時必須跳脫**，避免伺服器控制畫面。
- 內容大小：CC 沒有上限；ommd 沿用 MCP 工具結果的既有上限，防止單一 prompt 塞滿對話。
- 同名衝突：維持 REQ 的兩者都不提供。

### Lead（2027-01-01）：SA-352 的 pm 裁決（取代上一節的控制字元一項）

移除控制字元、跳脫標記、內容上限 25k tokens、同名兩者都不提供；逾時固定 60 秒；`deny` 不擋 prompt；自訂命令 `mcp__s__p.md` 優先於 MCP。依此定稿。

### Lead（2027-01-01）：SA-352 最終裁決；deniedModels 第二張單採用

- SA-352：pm 後一次回覆為準，取代前兩節：控制字元照 CC 原樣送給模型、顯示在終端機時跳脫；大小沿用 MCP 工具結果的既有上限；同名兩者都不提供；其餘照 CC。
- deniedModels 第二張單採用「送出前單一把關，只查 deny」。`modelOverrides` 改寫後的實際名稱也受 deny 約束，allow 仍以使用者所選名稱判斷；已請 pm 修訂 REQ-175 FR-175-06。後綴與大小寫正規化這次不做。
- 請繼續查「讀碼缺口」那幾項（safeguard 替代、沙箱判定、goal 評估、取清單失敗、遠端控制），能實測的補實測，結果寫進同一份 README。

### Lead（2027-01-01）：D-410 採用；兩項 High 請接著寫規格

架構師盤點已重現，證據在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/`。編號由 pm 給。

1. **附腳本的技能不經權限判斷**（`agent/src/skills.rs` 的 `execute_skill`，兩個呼叫端：`slash_commands.rs`、`top_level_skill.rs`）。lead 建議照 CC：輸入 `/<名稱>` 只載入 `SKILL.md` 內文與技能目錄，不直接執行 `run.sh`／`script`；需要時由模型透過 Bash 執行，自然經過權限、沙箱與 hook。等 pm 確認。規格要寫：只有腳本、沒有內文的技能怎麼回應；`script`、`timeout` 等欄位的警告；REQ-007 需要修訂的條文；受影響的既有測試清單。
2. **managed 檔損毀時照常啟動**：REQ-164 FR-164-10 與 REQ-167 OQ-1 已裁決中止啟動。規格要寫：哪些情形中止（語法錯誤、讀取失敗、頂層不是物件、政策鍵型別錯誤，例如 `deniedModels` 寫成字串）；哪些子命令仍可執行（例如 `--version`、`doctor`）；`-p`、互動、`--bg`、遠端控制、執行中重新載入設定時各自的行為；檔案不存在不受影響；錯誤訊息指名路徑與鍵名，不含內容。

兩項都要列出修正前會失敗的測試與單一條件的對照。

### Lead（2027-01-01）：編號與下一項

- 附腳本的技能不經權限判斷＝**D-413**；managed 檔損毀照常啟動＝**D-414**。D-414 條文已明確，請先寫；D-413 等 pm 對「照 CC 移除直接執行」的裁決。
- 之後：SA-139 可依 sa 實測改寫（`fd9cc3de8`，REQ-130）。

### Lead（2027-01-01）：D-414 範圍更正（依 sa 實測 `1e34756df`，REQ-165；取代前面「政策鍵型別錯誤也中止」）

照 CC 2.1.358：

- **只有整個檔案無法讀取、不是合法 JSON，或頂層不是物件時才中止啟動**，結束碼 1。
- 鎖定類的鍵型別錯誤：以最嚴格的值生效並警告，不中止。
- `disableAllHooks` 型別錯誤：忽略該欄並警告。
- `deniedModels`、`availableModels` 等清單類的鍵型別錯誤：先看 sa 的實測有沒有涵蓋；沒有就請 sa 補一項。在有實測前，草案是寫成字串時視為只有一個項目的清單，其他型別中止啟動；不可像現在一樣視同未設。

REQ-164 FR-164-10 與 REQ-167 OQ-1 的「型別錯誤也中止」由 pm 同步修訂。

### Lead（2027-01-01）：SA-161 第一批採用；SA-139 commit 0 已寫派工單

- SA-161 三項 lead 預設都採用：meta 依字母序；每次閒置喚醒只送一批、使用者輸入優先；忙碌中的事件在回合結束後送。
- SA-161 派工前先等 #1097、#1108 合入，且 SA-159、SA-163 不同時進行。D-414 先合時，managed 載入規則依 D-414。
- SA-139 commit 0：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-139-pr1-lead.md`，要求先重現。

### Lead（2027-01-01）：SA-120 採用

1. 同意 MCP skill 的 `!` 命令一律不執行、`allowed-tools` 一律不套用。內容由遠端控制，不該取得執行或免詢問的能力，取代我先前「走 D-413 流程」的要求。命令原文保留給模型看，不可默默刪除。
2. 同意 user、local、`--mcp-config` 的 server 視為已核准：都由使用者自己加入。專案 `.mcp.json` 的 server 未核准時不載入；managed 封鎖（`deniedMcpServers`、`allowedMcpServers`）優先於以上規則。
3. 驗收加兩項：未核准的專案 server → 清單中沒有它的技能，對照核准後出現；與本機技能同名 → 用本機的。

### Lead（2027-01-01）：D-425 兩點採用

1. 以折疊貼上開頭的訊息，內容即使是 `/` 或 `!` 開頭也當一般訊息，不執行命令。貼上的內容不等於使用者親手下的命令，這個方向較安全。手打 `/命令` 再接貼上的參數，維持現行行為。測試要有這兩種對照。
2. 會話存檔存標記版，恢復後畫面去掉標籤。請在規格註明「CC 未測」，由 sa 補測；結果不同再改。
3. 舊會話沒有標籤，恢復時要能正常顯示，加一項測試。
4. 回合進行中與排隊送出的路徑一併標記，同意。

### Lead（2027-01-01）：SA-149 現在寫；類別的驗證方式

pm 的規則是「無法驗證就 held」。若沒有驗證方法，預設下同機訊息會全部 held，功能等於不能用。規格採下列方式，不採信訊息內容自報的類別：

1. 接收端以 Unix socket 的對端憑證（Linux `SO_PEERCRED`）取得寄件行程的 pid，這由核心提供，寄件者不能改寫。
2. 用 pid 加行程啟動時間，對照登記檔中的會話；類別讀登記檔，不讀訊息。啟動時間不符（pid 被重用）、查不到、登記檔擁有者或權限不對 → held。
3. 會話切換權限模式時，先更新自己的登記檔再生效。
4. 信任邊界寫明：沙箱內的命令連不到端點、改不了登記檔，這是必過條件。沒有沙箱的同 UID 行程不在防護範圍，因為它本來就能直接執行 `ommd`；使用說明要寫出來。
5. macOS 與 Windows 若沒有等效的對端憑證，先一律 held，列為已知限制。

測試至少包括：訊息自報 `bypass` 而登記為一般 → 依登記處理；非會話行程連線 → held；pid 相同但啟動時間不同 → held；沙箱內命令連線與改寫登記檔都失敗，對照沙箱外成功。

以上若與 sa 實測的 CC 送達規則衝突，列出來由 pm 裁決。

### Lead（2027-01-01）：SA-149 規格採用

- `switching` 狀態加送出鎖：採用。exe inode 檢查：採用；更新 ommd 後舊會話會因檔案不同而 held，held 的原因要顯示「執行檔版本不同，請重新啟動該會話」。
- `peers/` 放入沙箱 `hidden`、目錄一律先建好、權限層內建 deny：採用。pathname socket 在沙箱內能否 connect 尚未實測，commit ① 的測試要先證明遮蔽前連得上，遮蔽後連不上。
- 「與 CC 實測衝突」五點請送 pm 核准；其中 ② macOS 全部 held 會影響 REQ-140 的驗收範圍，要改條文。
- 新增端點與改權限層屬安全改動，commit ① 單獨一張 PR 先合。

### Lead 派工（2027-01-01）：待寫的派工單

格式參考 D-409-lead。每項先對照 main 核對行號與前提，過期的在單內標出。

| 誰寫 | 檔名（放 handoff 目錄） | 內容 |
|---|---|---|
| triage | SA-187-seg2-lead | 第 2 段：逾時、子代理提問、notes（第 1 段 #1106 已驗收） |
| triage | D-416-lead、SA-163-b1-lead | 依既有規格 |
| rel-triage | D-425-lead | 註明等 D-423、D-424 合入 |
| rel-triage | SA-169-full-lead | 註明等 D-406 合入 |

SA-149 補一條：恢復會話、分支會話與壓縮後 `tainted` 要保留，只有 `/clear` 解除。

### Lead 裁決：SA-161（2027-01-01）

工具執行中到達的訊息維持**回合後送出**，不照 CC 在回合中以 system 角色插入：外部伺服器的內容不應取得 system 角色。這是安全偏離，請 pm 記入 REQ-161。其餘照 pm 裁決，規格定案。

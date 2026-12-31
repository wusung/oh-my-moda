# usage.md 副本併入正本：逐段判定

基準：main 27fa45626。筆數：DUP 54、MOVE 34（插入單元 13，M1～M13）、DROP 8、SKIP 0（副本無進行中任務的段落）。
原始碼路徑省略前綴 `oh-my-moda/crates/`。「rc.3」指 v0.11.0-rc.3。行號「L」為正本 docs/usage.md。

## 判定表

| # | 副本行 | 內容 | 判定 | 依據 |
|---|---|---|---|---|
| 1 | 1 | 標題「ommd 使用指南」 | DUP | 正本 L1 |
| 2 | 3 | v0.11.0 只有 rc.1、尚未驗收 | DROP | 過期：`git tag` 已有 v0.11.0-rc.1～rc.3；版本狀態不寫入正本 |
| 3 | 5-7 | 計畫模式簡介＋REQ 連結 | DUP | 正本 L579-590 |
| 4 | 9-13 | 進入方式（/plan、旗標、EnterPlanMode） | DUP | L591-592、L607 |
| 5 | 13 | EnterPlanMode 已在 plan 模式時無作用 | MOVE | M1 |
| 6 | 17 | 唯讀工具照常（含 Fs） | DUP | L594；其中「Fs」過期（D-182，L5617） |
| 7 | 18 | 寫入工具不執行、計畫檔／scratchpad 例外、Bash 依一般規則 | DUP | L593-599 |
| 8 | 24-25 | 計畫寫入 plans 目錄、0700/0600、plansDirectory | DUP | L606、L620 |
| 9 | 26-29 | 審批選單三選項 | DUP | L611-617 |
| 10 | 30 | 核准後切換模式 | DUP | L611、L613-615 |
| 11 | 32 | -p 時計畫直接作為輸出、退出碼 0 | DROP | 錯誤：-p 不提供這兩個工具（agent.rs:153、agent.rs:176，D-065）；正本 L607 正確 |
| 12 | 36-39 | permissions.mode／plansDirectory 設定表 | DUP | L609、L620、L5741 起、L5869 起 |
| 13 | 41 | showClearContextOnPlanAccept、useAutoModeDuringPlan 未實作 | DROP | `rg` 兩鍵名於 crates/*.rs 零命中；屬 REQ 批次註記，無原始碼依據 |
| 14 | 45 | Shift+Tab 不循環模式、三個進入途徑 | DUP | L608-609（help.rs:104）。「狀態行已明示」不成立：該字串只在 --help |
| 15 | 47-49 | 相關規格連結 | DUP | L579 節（對應 SA-203）；REQ 連結不需搬 |
| 16 | — | /plan 關閉後回到 Manual（副本「切換開關 plan ↔ manual」） | MOVE | M2 |
| 17 | 53 | 沙箱寫入範圍、bubblewrap | DUP | L1867、L1892 |
| 18 | 55 | 不是安全邊界 | DUP | L1855、L1865 |
| 19 | 56 | 網路隔離 | DUP | L1859、L1948 起 |
| 20 | 57 | 憑證位置 | DUP | L1862、L1909 起 |
| 21 | 58 | /tmp 不能寫 | DUP | L1893 |
| 22 | 59 | 符號連結還原 | DUP | L1861、L1904 起 |
| 23 | 60-62 | Git 目錄、根目錄啟動、兩條途徑 | DUP | L2036-2058（Git 目錄） |
| 24 | 64 | 主文件連結 | DUP | 正本自身 L1852 |
| 25 | 68-69 | managed 沙箱逐鍵合併、以原始鍵為準 | MOVE | M3（正本 L5270 只有一句） |
| 26 | 70 | 專案層放寬鎖定 | MOVE | M3（正本 L1964、L2031 只含部分） |
| 27 | 71 | disallowedTools 各層聯集 | DUP | L5201-5209 |
| 28 | 72 | skills／context／checkpoint 逐鍵合併 | MOVE | M4 |
| 29 | 73 | 以上非安全邊界 | DUP | L1855、L5270 節 |
| 30 | 75-78 | auto-mode reset 只動使用者層、權限保留 | DUP | L2607 |
| 31 | 79-80 | 暫存檔建立即鎖權限、寫實際檔案保留連結 | DUP | L2607「保留原檔權限與符號連結」（實作細節不另搬） |
| 32 | 81 | YAML 含註解不改檔 | DUP | L2607 |
| 33 | 81 | 字串值裡的 # 不視為註解 | DROP | 已知缺陷 D-310（docs/requirements/backlog.md:623，Pending：含 # 字串仍被誤判），不可寫成保證 |
| 34 | 82 | 先檢查再寫 | DUP | L2607 |
| 35 | 83 | --settings 指向使用者層視為重置目標；managed／其他不動 | DUP | L2607 |
| 36 | 83 | 其他來源有 autoMode 時印「仍然有效」 | MOVE | M5 |
| 37 | 87-91 | .mcp.json 逐一詢問、-p、Pending approval | DUP | L1132-1140 |
| 38 | 93-101 | 核准設定鍵、專案檔只能拒絕、reset-project-choices | DUP | L1140-1150 |
| 39 | 103 | 核准只涵蓋 .mcp.json | DUP | L1152 |
| 40 | 107-111 | 資料夾信任、-p／CI、管線 | DUP | L5823-5852 |
| 41 | 113-115 | -p 仍執行 hooks、連結 | DUP | L5854 起 |
| 42 | 119-127 | 路徑規則比對實際檔案、Read(路徑) | DUP | L5593-5605 |
| 43 | 131-137 | 規則適用工具、搜尋略過 | DUP | L5607-5615 |
| 44 | 141 | --tools 細節（空字串、default、未知名稱、大小寫、MCP） | MOVE | M6（正本 L244 只有摘要） |
| 45 | 141 | 「名稱不分大小寫（Read、read 相同）」未提棄用 | MOVE | 併入 M6：小寫名已棄用（selection.rs:40-48） |
| 46 | 142 | 設定檔 tools 已棄用 | MOVE | M6 |
| 47 | 143 | --disallowed-tools 裸名移除工具 | DUP | L5190 一帶（只寫工具名稱的 deny） |
| 48 | 143 | --allowed-tools 不新增工具 | MOVE | M7（正本該句與原始碼相反） |
| 49 | 144 | --restricted 移除 bash、webfetch；指名恢復 | MOVE | M6 |
| 50 | 144 | OMMD_RESTRICTED／CLAUDE_CODE_RESTRICTED | DUP | L246 |
| 51 | 145-146 | restricted 尚未限制項目、非安全限制 | MOVE | M6（後者正本 L244 已有） |
| 52 | 148-159 | fs 工具已移除、換算表與注意事項 | DUP | L5617-5628 |
| 53 | 161-175 | 路徑寫法表與規則 | DUP | L5630-5647 |
| 54 | 177-188 | 啟動警告寫法表 | DUP | L5717-5728 |
| 55 | 190-195 | 目前限制（符號連結、Bash） | DUP | L5676-5739 |
| 56 | 197-201 | markdown 顯示引言 | DUP | L4955-4957 |
| 57 | 203-214 | markdown 元素顯示表 | MOVE | M8（正本 L4962 連結指向副本，合併後必須搬） |
| 58 | 216 | v0.12.0 換列、段落行首空白 | DUP | L4974-4977 |
| 59 | 218 | 原樣顯示的語法 | MOVE | M8 |
| 60 | 220-223 | 顏色判定與 NO_COLOR | DUP | L4959（truecolor／256／16 色細節併入 M8） |
| 61 | 225-228 | /copy、-p 取原文 | DUP | L4960 |
| 62 | 230-250 | 工具呼叫顯示引言與範例 | DUP | L407-425 |
| 63 | 252 | 標記顏色 | MOVE | M9（正本 L421 只有摘要） |
| 64 | 253 | 路徑顯示規則 | MOVE | M9 |
| 65 | 254 | 結果行數、每行 500 字元 | MOVE | M9 |
| 66 | 255 | Write 新檔 | DUP | L422 |
| 67 | 256 | 差異 50 列、No changes、10 MB | MOVE | M9 |
| 68 | 258 | 無色時 +/-、非 UTF-8 符號替代 | MOVE | M9 |
| 69 | 260 | 只影響畫面 | MOVE | M9 |
| 70 | 262 | tool_progress 心跳、subagent_retry（主體） | DUP | L4476。副本「v0.11.0 起」錯誤：rc.3 無此字串，正本 v0.12.0 正確 |
| 71 | 262 | parent_tool_use_id、30 秒內結束不送、retry_delay_ms | MOVE | M10 |
| 72 | 264-270 | 使用者訊息、排隊、輸入列樣式 | DUP | L988；輸入列顏色併入 M11 |
| 73 | 268 | 改變視窗大小只影響新訊息 | MOVE | M11 |
| 74 | 271 | 進度列／完成列／中斷列顏色 | MOVE | M11 |
| 75 | 272-275 | 模式列格式、agent 數、goal、截斷 | MOVE | M11（L996-1001 已有閒置／工作中／agent） |
| 76 | 276-281 | API Error 細節、遮蔽、--debug-file | MOVE | M11（L999 只有基本格式） |
| 77 | 283-289 | 模式顏色表 | DUP | L989 |
| 78 | 291-293 | 16 色、NO_COLOR、控制字元 | MOVE | M11 |
| 79 | 295-297 | D-205 移除提示引言 | DUP | L3410、L3319 起 |
| 80 | 301 | 歷史預算預設 min(視窗×50%, 32000) | DROP | 過期：history.rs:254-276 未設定＝不限制（u64::MAX）；正本 L3410 |
| 81 | 303 | 移除時顯示則數與 token（stderr／對話區） | MOVE | M12 |
| 82 | 304-306 | OMMD_HISTORY_BUDGET 調高、0、非法值 | DUP | L3410 |
| 83 | 307 | 每次恢復只顯示一次 | MOVE | M12 |
| 84 | 309-313 | 自動壓縮只換成「context compressed」、不保留摘要 | DROP | 過期：現以模型摘要壓縮（crates/oh-my-moda-agent/src/compact/mod.rs:1、:143）；`rg "context compressed"` 零命中；正本 L3338-3345 |
| 85 | 314 | 壓縮提示顯示位置 | DROP | 隨上列行為過期；現行畫面見正本 L3353-3357（loop_/auto_compact.rs） |
| 86 | 315-316 | --autocompact、/autocompact、環境變數、0 關閉 | DUP | L3363-3368 |
| 87 | 318 | 提示不印對話內容 | MOVE | 併入 M12 |
| 88 | 320-322 | 重試：529 可調、無效值警告 | DUP | L4481 |
| 89 | 322 | 「未啟用 CLAUDE_CODE_RETRY_WATCHDOG 的預設重試模式」 | DROP | `rg RETRY_WATCHDOG` 於 crates 零命中 |
| 90 | 324-325 | 兩個 OVERLOADED 變數範圍與公式 | DUP | L4481、L4463（policy.rs:12-30） |
| 91 | 327-331 | git 唯讀子命令清單 | MOVE | M13（正本 L1621 節仍寫「所有 git 命令」詢問） |
| 92 | 332-335 | 印內容形式與 Read 規則 | MOVE | M13 |
| 93 | 336 | 寫入命令照常詢問 | MOVE | M13 |
| 94 | 337 | GIT_OPTIONAL_LOCKS=0 | MOVE | M13（副本限定 git 命令有誤：所有 Bash 子程序都設，git_locks.rs:1-20） |
| 95 | 339 | 不是安全邊界 | DUP | L1633 |
| 96 | 341 | 不信任目錄勿用 -p（repo 設定可執行程式） | MOVE | M13 |

## MOVE 明細

### M1 EnterPlanMode 冪等

- 錨點（唯一子字串，L588）：
~~~~text
- `--permission-mode plan` 啟動選項：在啟動時直接進入計畫模式。
~~~~
- 方式：其後插入
- 證據：oh-my-moda-agent/src/tool/enter_plan_mode.rs:40-43
- 文字：
~~~~markdown
- 互動模式中模型也可呼叫 `EnterPlanMode` 進入；已在計畫模式時呼叫沒有作用。
~~~~

### M2 /plan 回到 Manual

- 錨點（唯一子字串，L587）：
~~~~text
`/plan` 斜線命令：切換計畫模式的開啟與關閉。
~~~~
- 方式：同一行末尾接續
- 證據：oh-my-moda-agent/src/slash_commands.rs:352-361
- 文字：
~~~~markdown
以 `/plan` 關閉後一律回到 Manual 模式。
~~~~

### M3 managed 沙箱合併與鎖定

- 錨點（唯一子字串，L5270）：
~~~~text
`skills.paths` 取各層聯集（D-241）
~~~~
- 方式：該條目之後插入子條目
- 證據：oh-my-moda-config/src/settings/layer_merge/sandbox.rs:20-52、:176-224（rc.3 無此檔）
- 文字：
~~~~markdown
  - `sandbox`（v0.12.0 起，尚未出版）：managed 只覆寫它寫出的鍵。`enabled`、`failIfUnavailable`、`allowUnsandboxedCommands`、`network.proxy`、`network.allowAllUnixSockets`、`credentials.preset` 以寫出的值為準；`excludedCommands`、`filesystem.*`、`network.allowedDomains`、`network.deniedDomains`、`certificateMasking.paths` 各層聯集去重，空陣列不清除下層。是否「寫出」看原始設定，明寫預設值也算，舊蛇形鍵名相同。
  - **專案層放寬的鎖定**（v0.12.0 起，尚未出版）：有效的 `sandbox.enabled` 為 `true`，且 managed 或 `--settings` 明確寫出 `allowUnsandboxedCommands: false` 時，專案層的 `enabled`、`failIfUnavailable: false`、`excludedCommands`、`filesystem.allowWrite`、`filesystem.allowRead`、`network.allowedDomains`、`network.proxy`、`allowAllUnixSockets: true`，以及沙箱網域的 allow 規則都會忽略；`denyRead`、`denyWrite` 照常生效。只寫在使用者設定檔的 `false` 不構成鎖定。
~~~~

### M4 skills／context／checkpoint 鍵清單

- 錨點（唯一子字串，L5270）：
~~~~text
`skills.paths` 取各層聯集（D-241）
~~~~
- 方式：M3 之後插入
- 證據：oh-my-moda-config/src/settings/layer_merge/sections.rs:12-50
- 文字：
~~~~markdown
  - 逐鍵以 managed 為準的鍵：`skills.auto_load`、`context.autocompact`、`context.autoCompactWindow`、`context.summary_length`、`context.preserve_remember`、`checkpoint.enabled`、`checkpoint.max_checkpoints`、`checkpoint.cleanup_period_days`；未寫出的鍵不覆寫。
~~~~

### M5 reset 後提示

- 錨點（唯一子字串，L2607）：
~~~~text
非互動環境必須加 `-y`
~~~~
- 方式：該條目之後插入
- 證據：oh-my-moda-cli/src/commands/auto_mode/reset.rs:68-71（rc.3 `git grep 仍然有效` 零命中）
- 文字：
~~~~markdown
- v0.12.0 起（尚未出版）：managed 或非使用者層 `--settings` 仍有 `autoMode` 時，`reset` 會提示那些規則仍然有效。
~~~~

### M6 --tools／--restricted 細節

- 錨點（唯一子字串，L246）：
~~~~text
設定檔的 `env` 不能啟用或關閉。`OMMD_SIMPLE=1`
~~~~
- 方式：該段落之後插入
- 證據：oh-my-moda-cli/src/tools/selection.rs:9-57；args.rs:298-303；oh-my-moda-config/src/settings/layer_merge.rs:308-318；oh-my-moda-agent/src/agent.rs:337-360（rc.3 無 selection.rs）
- 文字：
~~~~markdown
工具清單（v0.12.0 起，尚未出版）：

- `--tools <工具…>` 決定可用的內建工具，`-p`、互動模式、子代理與子命令共用。`--tools ""` 表示沒有內建工具；`--tools default` 與未指定相同；未知名稱靜默忽略；比對不分大小寫，但 `bash`、`read` 等小寫名已棄用（stderr 警告）。MCP 工具不受影響，要關閉請用 `--disallowed-tools "mcp__*"`。
- 設定檔頂層 `tools` 鍵已棄用：`--tools` 會覆寫它；每個含此鍵的設定層印一行警告，下一個 minor 版本移除。請改用 `--tools` 或 `permissions.deny`。
- `--restricted`（部分實作）移除內建的 `Bash` 與 `WebFetch`，只有 `--tools` 逐一指名才恢復。尚未限制設定來源與檔案工具範圍；旗標帶入的 hooks、外掛、MCP 伺服器仍可執行命令。
~~~~

### M7 allow 清單不新增工具

- 錨點（唯一子字串，L5193）：
~~~~text
沒有用 `--tools` 或 settings `tools` 明確指定工具時
~~~~
- 方式：整行替換
- 證據：oh-my-moda-agent/src/agent.rs:337-360 只讀 settings.tools 與 tool_removals；oh-my-moda-config/src/tool_rules.rs:93-102 只寫入 permissions
- 文字：
~~~~markdown
- `--allowed-tools` 只影響是否要求核准，不會新增工具；可用的工具由 `--tools`／設定 `tools` 決定。
~~~~

### M8 markdown 元素表

- 錨點（唯一子字串，L4962）：
~~~~text
各元素的顯示方式見 [oh-my-moda/docs/usage.md
~~~~
- 方式：整行替換
- 證據：oh-my-moda-cli/src/markdown/block.rs:403-406；inline.rs:1-5、:202、:289、:312；number.rs:11-22；table.rs:9-11、:151；markdown.rs:27；oh-my-moda-ui/src/theme.rs:98-108
- 文字：
~~~~markdown
| 元素 | 顯示方式 |
|---|---|
| `# 標題` | 粗體、斜體加底線；二級以下只有粗體 |
| `**粗體**`、`*斜體*` | 粗體、斜體 |
| 行內程式碼 | 程式碼色 |
| `[文字](網址)`、`![替代文字](網址)` | `文字 (網址)`；文字與網址相同時只顯示一次 |
| `www.` 開頭的網址 | 前面補 `http://` |
| `&nbsp;` | 空白 |
| 清單 | `- ` 或 `1. `；編號清單第二層用 `a.`、第三層用 `i.`，更深用數字 |
| `> 引用` | `▎ ` 開頭的斜體 |
| 程式碼區塊 | 只顯示內容，長行折行；要原文用 `/copy` |
| 表格 | 框線繪製，每欄至少三格寬；太寬時儲存格內折行，仍放不下就逐列列出 `欄名: 內容` |

原樣顯示：`~~文字~~`、`---`、HTML 標籤、`&nbsp;` 以外的 HTML 實體、工作清單的 `[ ]`／`[x]`、註腳、`[文字][參照]`、沒有配對的符號（如 `2 * 3`）。

#### 顏色

`COLORTERM` 為 `truecolor` 或 `24bit` 時用 24 位元色；否則 `TERM` 含 `256color` 時用 256 色；其他用 16 色。
~~~~

### M9 工具呼叫顯示細節

- 錨點（唯一子字串，L424）：
~~~~text
完整說明見 [oh-my-moda/docs/usage.md 的「互動模式的工具呼叫顯示」
~~~~
- 方式：整行替換
- 證據：oh-my-moda-agent/src/tool_render.rs:1-12、:47；tool_render/marker.rs:1-4；header.rs:97、:134；text.rs:7；file_preview.rs:24-25、:111-117
- 文字：
~~~~markdown
- 相鄰呼叫之間空一列。標記 `●` 在執行期間有其他輸出、改變視窗大小或沒有固定底部區時維持灰色；Agent 工具與含 `/dev/tty` 的命令也是。
- 路徑：實際位置在工作目錄內顯示相對路徑，否則顯示絕對路徑（經符號連結指向外部時顯示實際位置）。
- 結果每行最多 500 字元。
- 差異最多 50 列；內容相同顯示 `No changes`；只改換行格式時只顯示行數與說明；原檔超過 10 MB 或非 UTF-8 時不顯示差異。
- 沒有顏色時仍以 `+`、`-` 分辨增刪；非 UTF-8 locale 時 `●`、`⎿`、`…` 改為 `*`、`|`、`...`。
- 只影響畫面；送給模型的結果、會話紀錄、`-p` 與 `--output-format` 輸出不變。
~~~~

### M10 tool_progress 欄位

- 錨點（唯一子字串，L4476）：
~~~~text
子代理內部工具不送心跳。
~~~~
- 方式：其後同段接續
- 證據：oh-my-moda-agent/src/loop_/tool_progress.rs:59-90；retry_event.rs:123-150
- 文字：
~~~~markdown
心跳的 `parent_tool_use_id` 為該工具呼叫 id，工具 30 秒內結束則不送；`subagent_retry` 另含 `retry_delay_ms`，該事件的 `tool_name` 為 `Agent`。
~~~~

### M11 訊息與底部區細節

- 錨點（唯一子字串，L1005）：
~~~~text
完整說明見 [oh-my-moda/docs/usage.md 的「互動模式的訊息與底部區」
~~~~
- 方式：整行替換
- 證據：oh-my-moda-cli/src/dialogue.rs:29、:99-135；render.rs:100-123；bottom_bar/layout.rs:131-132；bottom_bar/mode_line.rs:40-55；interactive/turn_error.rs:12-19；oh-my-moda-agent/src/api_error.rs:20-85
- 文字：
~~~~markdown
v0.11.0 起的其他畫面規則：

- 改變視窗大小後，新印出的訊息用新寬度，舊的不重畫。閒置時輸入列 `❯` 為預設色，工作中為灰色。
- 進度列的符號與動詞為橘色、括號內灰色；完成列灰色；中斷列灰色斜體。
- 模式列縮排兩格；plan 與 manual 模式以 `⏸` 開頭，其他以 `⏵⏵` 開頭；`/goal` 狀態接在最後；太窄時以 `…` 截斷，不折行。
- API 錯誤以紅色斜體顯示。回應沒有 `error.message` 時顯示本文前 200 字元，本文為空時顯示 `API Error: <狀態碼> status code (no body)`；串流中的錯誤沒有狀態碼。訊息併成一行、移除控制字元，憑證顯示為 `[redacted]`；較完整內容用 `--debug-file <檔案>`（類別 `api`）。連線失敗與設定錯誤仍以 `ommd: ` 開頭。
- 16 色終端沒有灰底；`NO_COLOR` 時只保留 `❯`、`●` 與縮排。訊息中的終端控制字元不顯示。
~~~~

### M12 歷史截斷提示

- 錨點（唯一子字串，L3410）：
~~~~text
超過時省略較舊的訊息，並在 stderr 說明
~~~~
- 方式：「並在 stderr 說明」改為右列文字
- 證據：oh-my-moda-agent/src/agent/history_injection.rs:29-49（rc.3 無此提示字串）
- 文字：
~~~~markdown
並顯示省略的則數與約略 token 數（互動模式在對話區，`-p` 寫到 stderr；每次恢復只顯示一次，不印出對話內容）
~~~~

### M13 git 唯讀命令

- 錨點（唯一子字串，L1682）：
~~~~text
（對應 D-172 / REQ-304）
~~~~
- 方式：其後插入新節；另將同節「- 所有 `git` 命令。」改為「- v0.11.0：所有 `git` 命令；v0.12.0 起見下節。」
- 證據：oh-my-moda-config/src/permission/readonly/git.rs:14-90 起（check）；git/reads.rs:1-5；readonly.rs:72-77；oh-my-moda-agent/src/tool/bash/git_locks.rs:1-20（rc.3 無 git.rs）
- 文字：
~~~~markdown
### git 唯讀命令免詢問（v0.12.0 起，尚未出版）

工作目錄內，下列 `git` 命令不詢問就執行，`-p` 也能執行：`status`（`-s`、`-b`、`--porcelain`、`--ignored`）、`log`、`show`、`diff`、`shortlog`、`blame`、`grep`、`cat-file`、`rev-parse`、`rev-list`、`merge-base`、`describe`、`for-each-ref`、`ls-files`、`branch`、`tag`、`remote`、`reflog`、`stash list`、`stash show`、`worktree list`、`config --get <鍵>`。

- 只放行認得的寫法；寫入類命令（`commit`、`add`、`push`、`checkout`、`stash push` 等）照原流程詢問。與 `cd` 到其他目錄併用、前面的命令可能改過設定，或環境有會改變行為的 `GIT_*` 變數時也詢問。
- 印出檔案內容的形式（`log -p`、`show`、`diff`、`blame`、`grep` 等）：寫明路徑時只看該路徑是否與 `Read(路徑)` 的 `deny`、`ask` 規則重疊；沒寫路徑或版本與路徑不能確定時範圍為整個 repo。`--stat`、`--name-only`、`cat-file -t`／`-s` 等不印內容的形式不受影響。
- Bash 子程序設 `GIT_OPTIONAL_LOCKS=0`（環境已有此變數時不覆寫）。
- **注意：** 不信任的目錄不要用 `-p`。repo 的 `.git/config` 可設定 `core.fsmonitor`、`diff.<名稱>.textconv`、`filter.<名稱>.clean` 等外部程式，上述命令可能執行它且不詢問。這項判定不是安全邊界。
~~~~

## 合併時另需處理

- 正本 L424、L1005、L4962 三個指向副本的連結由 M9、M11、M8 整行替換後即消失。
- 正本 L241 預設工具集仍列 Fs（括號已註明移除）；`--help` 的 PLAN MODE 段（args/help.rs:90-103）仍寫「非唯讀 Bash 回傳佔位」，與正本 L594-599 不一致，屬另案。

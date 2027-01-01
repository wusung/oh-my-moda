# REQ-036：背景啟動（`--bg`／`--background`）

**狀態：** 啟動行為（D-118）PM 已採用（2026-12-22，57dc0951c），自訂值全部核准。「常駐與等待核准」（D-120）PM 已採用（ddc2e9bad），自訂值全部核准。FR-036-10 依 PM 裁決改寫為接受子命令。初版已於 SA-036 驗收；本版改變既有行為，見「相容性」。
**對應任務：**

| 任務 | 範圍 |
|---|---|
| D-118（Medium） | FR-036-01～10；AC-036-01～12 |
| D-120（Medium，在 D-118 之後） | FR-036-11～20；AC-036-13～25。完成後 FR-036-06、AC-036-07 失效，由 FR-036-11～20、AC-036-14～16 取代 |

**本 REQ 是 `--bg` 啟動、背景行程生命週期與接回行為的正本。** 管理命令見 REQ-062、REQ-104；agent view 介面見 REQ-084；資料夾信任見 REQ-293；`rm` 的安全條件見 REQ-283。

# 功能說明

`ommd --bg "<prompt>"` 在背景建立工作階段並立即返回，之後以 `attach`、`logs`、`stop` 管理。prompt 是位置參數。`--bg` 與 `-p`／`--print` 不能併用。

# Claude Code 行為（來源）

**官方文件**
- https://code.claude.com/docs/en/agent-view 「From your shell」：prompt 是位置參數，不是 `-p` 的值；併用時在建立工作階段之前拒絕。
- https://code.claude.com/docs/en/errors 「Conflict between `--bg` and `--print`」：v2.1.198 起報錯。
- https://code.claude.com/docs/en/cli-reference ：`--bg` 立即返回，印出 ID 與管理命令。

**實測（CC 2.1.355，隔離設定、假金鑰、本機 stub）**

| 命令 | 結果 |
|---|---|
| `--bg -p hi`、`-p hi --bg`、`--background --print hi`、`--bg -p --output-format json hi` | 結束碼 1，stdout 為空，stderr 為下列衝突訊息。資料夾未受信任時也先報這個錯，沒有建立工作階段 |
| `--bg hi`，資料夾未受信任，沒有終端機 | 結束碼 1，`Workspace not trusted…` |
| `--bg "hello cc"`，已信任 | 結束碼 0，0.4～1.3 秒返回；stdout 為 ID 與管理命令，不含工作階段輸出 |
| `--bg`，沒有 prompt | 結束碼 0；第一行加 `(idle — send a prompt to start)` |
| 回合結束後 | 行程仍在，等待下一個輸入 |
| `--bg mcp list`、`mcp list --bg`、`--bg agents` | 結束碼 0，建立工作階段並在背景終端機執行該子命令（`agents` 會開出 agent view）。官方文件沒有提到這種用法 |
| `--bg mcp list`，資料夾未受信任，沒有終端機 | `Workspace not trusted…`，與 `--bg "<prompt>"` 相同 |

```
--bg and --print conflict: --print never starts the interactive session that `claude agents` attaches to, so the job would be unattachable. The prompt is the positional — drop --print: `claude --bg '<task>'`.
```

```
backgrounded · 92e234e2
  claude agents             list sessions
  claude attach 92e234e2    open in this terminal
  claude logs 92e234e2      show recent output
  claude stop 92e234e2      stop this session
```

# ommd 現況（實測，0.9.0-rc.4）

| 命令 | 結果 |
|---|---|
| `--bg -p "hello"` | 接受，建立工作階段並執行 |
| `--bg "hello"` | 可建立、執行，並可用 `attach` 接回 |
| 返回時間 | 命令本身約 0.15 秒返回，但背景行程仍佔用呼叫端的 stdout：啟動畫面與回覆會印到呼叫端。模型延遲 6 秒時，`$(ommd --bg …)` 要 6.5 秒才返回 |
| ID | 印在 stderr；stdout 是 `Background mode started` |
| 回合結束後 | 背景行程結束，狀態為 `exited`；`attach` 以 `--resume` 重開對話 |
| `--bg`，沒有 prompt | 建立後立即結束，輸出含「no prompt given」錯誤；仍可 `attach` |
| 背景中需要核准的工具 | 直接拒絕，回合繼續，不會卡住 |
| `respawn` 一個以 `-p` 建立的工作階段 | 成功，重新執行原命令 |
| `--bg mcp list`、`--bg doctor`、`--bg rm zzz` | 結束碼 0，建立沒有對話的工作階段並在背景執行子命令。`rm zzz` 的啟動命令回 0；找不到對象的錯誤用 `ommd logs` 看得到，結束碼 1 已寫入紀錄。`attach` 顯示已有輸出後報「沒有對話可接回」，結束碼 1；`respawn` 會重新執行 |
| `mcp list --bg`、`doctor --bg` | 結束碼 2，`unexpected argument '--bg'` |
| `--bg -- doctor` | 以 `doctor` 為 prompt 送給模型 |

# 使用者故事

作為開發者，我想把長時間任務交給背景工作階段並立即拿回終端機，稍後再查看輸出或接回對話。

# 功能需求（FR）

- **FR-036-01 啟動**：`--bg`（別名 `--background`、`-b`）以位置參數為 prompt，建立背景工作階段後立即返回，結束碼 0。
- **FR-036-02 未提供時**：沒有 `--bg` 時行為不變。
- **FR-036-03 與 `-p` 衝突**：`--bg` 與 `-p`／`--print` 同時出現時報錯，結束碼 1，stdout 為空，stderr 印一行：
  ```
  --bg and --print conflict: --print runs non-interactively and can't be a background session. The prompt is the positional — drop --print: `ommd --bg '<task>'`.
  ```
  - 不論順序、長短寫法，或是否另有 `--output-format` 等旗標，結果都相同。
  - 必須早於其他參數檢查、信任判定、建立 worktree、建立工作階段紀錄與任何請求。
  - 只看旗標。prompt 文字中的 `-p`、`--print`、`--bg` 不算，包括 `--` 之後的內容。
  - 屬純命令列參數錯誤（REQ-293 FR-293-02），但結束碼依 CC 為 1，不是 2。
- **FR-036-04 啟動輸出**：stdout 印出 ID 與管理命令，格式比照 CC：
  ```
  backgrounded · <短 ID>[ · <名稱>]
    ommd agents             list sessions
    ommd attach <短 ID>    open in this terminal
    ommd logs <短 ID>      show recent output
    ommd stop <短 ID>      stop this session
  ```
  - 取代 `Background mode started` 與 stderr 的 ID。
- **FR-036-05 不佔用呼叫端**：背景行程不得持有呼叫端的 stdin、stdout、stderr。工作階段的輸出只寫入記錄檔，以 `ommd logs` 或 `ommd attach` 查看。
- **FR-036-06 執行與接回（過渡規則，D-120 完成後由 FR-036-11～20 取代）**：
  - 背景工作階段以互動模式的權限規則執行 prompt。
  - 需要使用者核准的工具一律拒絕並把原因回傳模型，不得無限等待（ommd 自訂；CC 會停下來等使用者接回後核准，ommd 的背景行程目前無法接收輸入）。
  - 回合結束後行程結束，對話保留。`attach` 顯示已有輸出，再以同一個對話進入互動模式（REQ-104 既有行為；CC 的行程則會繼續等待輸入）。
- **FR-036-07 沒有 prompt**：建立工作階段，第一行結尾加 ` (idle — send a prompt to start)`，結束碼 0。記錄檔不得含「no prompt given」錯誤；`attach` 後可直接輸入第一個 prompt。
- **FR-036-08 舊紀錄的 `respawn`**：升級前以 `-p` 建立的紀錄，`respawn` 時報錯，結束碼 1，且不終止舊行程、不更動紀錄（ommd 自訂）：
  ```
  Error: background session "<短 ID>" was started with --print, which can't be combined with --bg. Start it again with: ommd --bg '<task>'
  ```
  - 這類紀錄的 `attach`、`logs`、`stop`、`rm` 照常可用。
  - `respawn --all` 只處理執行中的工作階段（REQ-062 FR-062-06）；其中屬於這類紀錄的略過並印出上列訊息，其餘照常重啟，結束碼 1。
- **FR-036-09 其他只支援 `-p` 的旗標**：`--bg` 搭配 `--output-format` 非 `text`、`--max-turns` 等旗標時，維持現有錯誤與結束碼 2。
- **FR-036-10 加子命令**：`--bg` 後接子命令時接受，在背景執行該子命令（與 CC 相同）。
  - 啟動輸出、返回時間與不佔用呼叫端，都與一般 `--bg` 相同（FR-036-04、FR-036-05）。啟動訊息不得再因為有子命令而改印 stderr。
  - 啟動命令的結束碼只表示是否成功建立；子命令自己的結束碼寫入工作階段紀錄。
  - 子命令的 stdout 與 stderr 都寫入記錄檔，`ommd logs` 可查看。
  - 子命令結束後狀態為 `exited`，不常駐。D-120 完成後也一樣，FR-036-11～19 不適用。
  - `attach` 顯示已有輸出；子命令仍在執行時跟隨到結束。之後維持現有的「沒有對話可接回」錯誤，結束碼 1。
  - 單字 prompt 與子命令同名時（例：`ommd --bg "doctor"`）照子命令執行。要當 prompt 送出時，用 `ommd --bg -- doctor`。
  - 同時有 `-p` 時，報 FR-036-03 的衝突。
  - 信任判定與其他 `--bg` 相同，依 REQ-293 FR-293-14。
  - 旗標在子命令之後（例：`mcp list --bg`）維持現行的結束碼 2。CC 接受這種寫法，影響小，不在 D-118 範圍。

# 常駐與等待核准（D-120）

## CC 行為（來源）

**官方** https://code.claude.com/docs/en/agent-view ：
- 工作中、等待核准或已接回的行程持續執行。已完成或等待下一個訊息，且一小時以上沒有接回的，可以停止行程；對話保留，接回時續接。
- 卸離不會停止工作階段：`Ctrl+Z`、`/exit`、連按兩次 `Ctrl+C` 或 `Ctrl+D`。`Ctrl+C` 維持中斷功能。`/stop` 結束工作階段。
- `claude agents --json` 的 `status` 為 `busy`、`waiting`、`idle`；`waiting` 時 `waitingFor` 說明原因，核准為 `permission prompt`。

**實測（CC 2.1.355，需核准的 Bash 命令）：**

| 操作 | 結果 |
|---|---|
| 沒有接回 | `status: waiting`、`waitingFor: permission prompt`，命令未執行 |
| `attach` | 顯示同一個核准提示，選項與一般互動模式相同 |
| 兩個終端機同時 `attach` | 都顯示同一個提示；一邊核准後，兩邊同步更新，命令只執行一次 |
| `Ctrl+Z` 卸離，未回答 | 結束碼 0，仍在等待，pid 不變 |
| 核准 | 同一個行程接續同一回合；之後可輸入下一個 prompt |
| 選 No | 該次呼叫未執行，等待使用者輸入 |
| 等待中 `stop`，再 `attach` | 對話保留，該次呼叫標為中斷，命令未執行，提示不再出現 |
| 等待中 `respawn` | 同上，換新 pid |

## 功能需求

- **FR-036-11 常駐**：背景工作階段的行程在回合結束後繼續執行，等待下一個輸入。沒有 prompt 時，建立後即等待第一個輸入。
- **FR-036-12 等待使用者**：需要核准時停下，不得自動核准、自動拒絕或逾時。等待期間不發出模型請求。
  - 適用權限核准，以及日後其他需要使用者回答的提示（例：REQ-187 的提問，其逾時依該 REQ）。
  - 權限規則、模式與 hooks 的判定與一般互動模式相同；只有會顯示提示的情況才等待。`dontAsk` 與 `deny` 規則照常拒絕。
- **FR-036-13 狀態**：`ommd agents` 的 Status 使用下列值，並在狀態改變後 1 秒內反映：

  | Status | 意義 | 對應 CC `status` |
  |---|---|---|
  | `running` | 回合進行中 | `busy` |
  | `waiting (permission prompt)` | 等待核准；其他提示用 `input needed` | `waiting` ＋ `waitingFor` |
  | `idle` | 等待下一個輸入 | `idle` |
  | `stopped` | 由使用者停止 | 行程已結束 |
  | `exited` | 行程因閒置、錯誤或外部原因結束 | 行程已結束 |

  - JSON 欄位由 REQ-084 FR-084-07 定義，值採 CC 名稱。
  - 等待核准時，`ommd logs` 的結尾須顯示等待中的工具與內容。
- **FR-036-14 接回**：行程仍在時，`attach` 連到**同一個行程**，不另開 `--resume` 行程。
  - 顯示先前的對話，等待中的提示重新顯示，選項與一般互動模式相同。
  - 接回後輸入框、斜線命令與中斷都可使用。
  - 行程已結束時，依 REQ-104 既有做法以同一個對話重新啟動；重新啟動的行程同樣可以卸離後常駐。
  - 沒有終端機而行程仍在時，結束碼 1，`Error: attach needs a terminal. To see the output, use: ommd logs <短 ID>`（ommd 自訂）。
  - 信任判定依 REQ-293 FR-293-16。執行中的行程維持啟動時的判定。
- **FR-036-15 回答核准**：
  - 核准後，同一回合在同一個行程繼續，該次呼叫只執行一次。拒絕的結果與一般互動模式相同。
  - 每個回答綁定它所針對的那次請求。請求已由另一個終端機回答，或已失效時，回答作廢，不得套用到下一個請求。
- **FR-036-16 多個終端機**：同一工作階段可同時接回多個終端機，畫面同步，任一方都可輸入。
- **FR-036-17 卸離**：`Ctrl+Z`、`/exit`、空輸入框連按兩次 `Ctrl+C` 或 `Ctrl+D`、終端機關閉，都只卸離，不停止工作階段，也不回答等待中的提示。
  - 卸離後回到 shell，結束碼 0，印出 `session still running · ommd attach <短 ID>`。
  - 回合進行中按 `Ctrl+C` 是中斷回合。`/stop` 結束工作階段。
- **FR-036-18 閒置停止**：`idle` 且沒有終端機接回滿 1 小時，行程自行結束，狀態為 `exited`，對話保留。`running`、`waiting`、已接回，或仍有背景工作執行中的不停止。
- **FR-036-19 等待中被結束**：`stop`、`respawn`、行程意外中止或關機時，等待中的呼叫視為中斷：不執行，對話中記為中斷的 tool_result。接回後不自動重新執行，也不重新詢問。
  - 行程意外中止時不自動重啟（ommd 自訂；CC 的 supervisor 可能會重啟）。
- **FR-036-20 連線安全**：
  - 接回用的本機連線端點只允許同一個使用者：放在使用者目錄，目錄 0700、端點 0600；不得監聽網路連接埠。
  - 端點路徑與識別碼不得放入 Bash、hook、MCP 等子程序的環境。
  - 端點失效（行程已死）時，不得把 ID 相同但身分不同的行程當成該工作階段；身分核對沿用 D-071。

## 不在 D-120 範圍

- 全螢幕 agent view、釘選與派發：REQ-084。
- 系統通知：REQ-185。
- 不要求另設全域 supervisor。每個工作階段一個行程即可，做法由 Lead 決定。

# 會話中轉背景 `/background`（SA-422；sa 2027-01-01）

依據：https://code.claude.com/docs/en/agent-view（From inside a session）、commands。實測 CC 2.1.358（隔離 HOME、loopback stub）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-422/out/cc.txt`。ommd 現況：`/background` 在不支援清單（`crates/oh-my-moda-agent/src/slash_commands/registry/unsupported.rs:15`）。前置：D-120（常駐與接回）。

- FR-036-21：互動會話輸入 `/background [prompt]`（別名 `/bg`）把目前對話轉為背景工作階段並結束前景行程（結束碼 0），輸出與 `--bg` 相同（`backgrounded · <id>` 加四行管理命令）。背景工作階段保留完整對話歷史。
- FR-036-22：尚無任何對話時不轉，印 `Nothing to background yet. Send a message first.`，會話照常。
- FR-036-23：帶 prompt 時，背景工作階段以該 prompt 開始一個回合（請求含先前歷史）。回合進行中執行時，回應在背景繼續〔文，未實測〕。名稱：有 prompt 取 prompt，否則取先前第一則訊息。
- FR-036-24：`-p` 印 `/background isn't available in this environment.`，結束碼 0。agent view 停用（`CLAUDE_CODE_DISABLE_AGENT_VIEW=1`）時視為未知命令。
- FR-036-25：沿用目前的模型、權限模式、effort、追加目錄與「不再詢問」授權〔文件對 `/fork` 明列；`/background` 未實測〕。編輯留在原工作目錄，不另開 worktree〔文〕。
- AC-036-26：有一回合對話後 `/bg` → 前景結束碼 0、清單中出現該背景工作階段，`attach` 看得到先前訊息。對照：沒有任何訊息時 `/bg` → FR-036-22 訊息、不建立工作階段。
- AC-036-27：`/bg SECOND` → 假端點收到同時含先前訊息與 `SECOND` 的請求。
- AC-036-28：`ommd -p "/background"` → FR-036-24 訊息、不建立工作階段。
- 範圍外：`←` 鍵轉背景、離開時的 `Background work is running` 對話框、`/fork`（複製而保留前景）。背景子代理在轉背景時的處置依 REQ-407，CC 未實測。

# 非功能需求（NFR）

- NFR-036-01：模型回應時間不影響 `--bg` 的返回時間；在受信任資料夾內 2 秒內返回。
- NFR-036-02：啟動輸出的第一行固定以 `backgrounded · <8 位十六進位 ID>` 開頭，供腳本解析。
- NFR-036-03（D-120）：`idle` 或 `waiting` 時不得輪詢模型端點，CPU 使用率平均低於 1%。
- NFR-036-04（D-120）：行程仍在時，`attach` 在 1 秒內顯示畫面。

# 驗收條件（AC）

**測試方式：** 隔離 HOME、假金鑰、本機 stub、受信任的資料夾（AC-036-02 另有註明）。

- AC-036-01：受信任資料夾，stub 延遲 6 秒，`OUT=$(ommd --bg "hello")` → 2 秒內返回，結束碼 0；`OUT` 第一行符合 `backgrounded · [0-9a-f]{8}`，且不含 stub 的回覆與啟動畫面。stub 收到 1 個含 `hello` 的請求。
- AC-036-02：`--bg -p hi`、`-p hi --bg`、`--background --print hi`、`--bg -p --output-format json hi`，各在受信任與未信任資料夾執行 → 都是結束碼 1、stdout 為空、stderr 含 `--bg and --print conflict`；`ommd agents` 沒有新項目，stub 收到 0 個請求。
- AC-036-03：git repo 內 `ommd --worktree x --bg -p hi` → 同 AC-036-02，且沒有建立 worktree 與分支。
- AC-036-04：`ommd --bg "explain -p and --bg"` 與 `ommd --bg -- "-p"` → 正常建立，stub 收到的 prompt 與輸入相同。
- AC-036-05：`ommd --bg --name n1 "hello"` → 第一行為 `backgrounded · <ID> · n1`。
- AC-036-06：承 AC-036-01，完成後 `ommd logs <ID>` 含 stub 的回覆；在 pty 執行 `ommd attach <ID>` → 顯示先前的回覆並可繼續輸入，下一個請求含先前的對話。
- AC-036-07（D-120 完成後失效）：stub 要求執行需核准的 Bash 命令 → 命令未執行，tool_result 為錯誤，背景行程在 stub 回覆後結束。
- AC-036-08：`ommd --bg` 沒有 prompt → 結束碼 0，第一行結尾為 `(idle — send a prompt to start)`，stub 收到 0 個請求；pty 內 `attach` 後輸入 prompt → stub 收到該 prompt。
- AC-036-09：放入一筆 `argv` 含 `--bg`、`-p` 且行程執行中的舊紀錄，執行 `respawn` → 結束碼 1，行程 pid 仍存在，紀錄不變；`attach` 與 `logs` 可用。
- AC-036-10：`ommd -p "test"` 不含 `--bg` → 行為不變，輸出不含 `backgrounded`。
- AC-036-11：子命令
  - `OUT=$(ommd --bg doctor)`、`ommd --bg "doctor"` → 結束碼 0，stdout 第一行符合 `backgrounded · [0-9a-f]{8}`，stdout 與 stderr 都不含 doctor 的輸出；`ommd logs <ID>` 含 doctor 的輸出，stub 收到 0 個請求。
  - `ommd --bg rm zzz` → 啟動命令結束碼 0；結束後狀態為 `exited`，紀錄的 `exit_code` 為 1，`ommd logs <ID>` 含 `background session "zzz" not found`。
  - 承上，`ommd attach <ID>` → 顯示該錯誤，再報沒有對話可接回，結束碼 1。
- AC-036-12：`ommd --bg -- doctor` 與 `ommd --bg "doctor the tests"` → 正常建立，stub 收到的 prompt 與輸入相同。`--bg -p mcp list` → 結束碼 1，為 FR-036-03 的文字。

**D-120**（stub 先要求一個會建立標記目錄的 Bash 命令，收到 tool_result 後回覆文字；接回用 pty）

- AC-036-13：`ommd --bg "hello"`，回覆後 5 秒 → 行程仍在，`ommd agents` 顯示 `idle`。接回輸入第二個 prompt → pid 不變，請求含先前的對話。
- AC-036-14：命令需要核准，等待 60 秒 → 狀態為 `waiting (permission prompt)`，標記目錄不存在，期間 stub 沒有收到新請求；`ommd logs` 結尾含該命令。
- AC-036-15：承上，接回並核准 → 標記目錄建立，stub 收到 1 個成功的 tool_result，pid 不變，狀態回到 `idle`。
- AC-036-16：接回並拒絕 → 標記目錄不存在，送給模型的內容與一般互動模式拒絕時相同。
- AC-036-17：接回後不回答，分別以 `Ctrl+Z`、關閉 pty 離開 → 狀態仍為 `waiting (permission prompt)`，pid 不變，標記目錄不存在；再次接回仍可核准。
- AC-036-18：兩個 pty 同時接回，第一個核准 → 兩邊都顯示結果，命令只執行一次。stub 隨即要求第二個需核准的命令，第二個 pty 送出先前針對第一個請求的回答 → 第二個命令不得執行。
- AC-036-19：等待中執行 `stop`，再接回 → 標記目錄不存在，沒有核准提示，下一個請求含中斷的 tool_result，可繼續對話。等待中 `respawn` 與 `kill -9` 行程後接回，結果相同。
- AC-036-20：把閒置時限以測試設定縮短 → `idle` 且未接回者結束，狀態 `exited`，接回可續接；`waiting`、`running` 與已接回者不結束。
- AC-036-21：`/exit` 與連按兩次 `Ctrl+C` → 結束碼 0，印出 `session still running`，行程仍在。`/stop` → 行程結束，狀態 `stopped`。
- AC-036-22：行程仍在，`ommd attach <ID> </dev/null` → 結束碼 1，stderr 為 FR-036-14 的文字，工作階段不受影響。
- AC-036-23：`permissions.deny` 命中的命令，以及 `dontAsk` 模式下需核准的命令 → 直接拒絕，不進入 `waiting`。
- AC-036-24：檢查連線端點 → 目錄 0700、端點 0600，沒有新增監聽的網路連接埠；背景工作階段執行 `env` 的輸出不含端點路徑。
- AC-036-25：`ommd --bg` 沒有 prompt → 行程常駐，狀態 `idle`；接回輸入第一個 prompt 後正常執行。

# 相容性（須寫進 changelog）

- `--bg -p "<prompt>"` 改為報錯，請改用 `--bg "<prompt>"`。
- 工作階段輸出不再印到呼叫端的 stdout；要取得結果請用 `ommd logs`，或改用 `ommd -p`。
- ID 由 stderr 移到 stdout，`Background mode started` 移除。
- `--bg` 加子命令仍可使用，但子命令的輸出不再印到呼叫端，改用 `ommd logs` 查看。
- D-120：背景行程不再於回合結束後結束；以行程結束判斷完成的腳本，改看 `ommd agents` 的狀態。升級前啟動、仍在執行的工作階段沒有連線端點，接回時沿用舊做法。
- 須一併改寫的驗收腳本：`tests/acceptance/SA-062.sh`、`SA-104.sh`、`D-071.sh`。後兩支從 stderr 解析 ID。`SA-036` 的舊驗收結論依初版 AC，不適用於本版。

# 不在本次範圍

CC 另有下列行為，ommd 尚未支援，需要時另立 REQ：`--exec`；編輯檔案前自動移入 worktree；`--bg` 位置不明確時的 `Couldn't tell whether --bg is a flag or text here`。

# 相依

- REQ-293 FR-293-14：啟動前的信任判定。D-118 完成後，其中 `--background` 加 `-p` 的過渡規則失效。
- REQ-062、REQ-104：管理命令。REQ-056：工作階段名稱。
- REQ-012：`-p` 與 `--output-format`。
- D-120 另需：SA-303／REQ-285（逐鍵輸入，卸離按鍵依賴它）、D-071（行程身分核對）。REQ-084、REQ-185、REQ-187 日後共用本 REQ 的狀態與接回機制，不是前置。

# ommd 自訂值（D-118，PM 2026-12-22 全部核准）

1. **啟動輸出改為 CC 格式，且不佔用呼叫端 stdout**（FR-036-04、05）。這超出「併用改報錯」的原範圍，但現行做法是為了讓 `--bg -p` 印出結果而設；`-p` 移除後就沒有理由保留，而且會讓 `$(ommd --bg …)` 等到工作結束。
2. 背景中需要核准的工具直接拒絕（沿用現行行為）。只是過渡，缺口由 D-120 補上。
3. 舊的 `-p` 紀錄 `respawn` 時報錯，不自動移除 `-p`，因為原命令可能還有其他只支援 `-p` 的旗標。
4. 衝突訊息的理由改寫，不照抄 CC 的「無法 attach」：ommd 目前可以 attach 這類工作階段，照抄與事實不符。

# ommd 自訂值（D-120，PM 2026-12-22 全部核准）

1. 行程意外中止時不自動重啟（FR-036-19）。日後做 REQ-084 時再評估。
2. 沒有終端機而行程仍在時，`attach` 報錯（FR-036-14）。
3. 閒置 1 小時停止（FR-036-18），與官方時限相同。
4. `/exit` 卸離後回到 shell（FR-036-17），只到 agent view 完成為止。

# 剩餘風險（D-120）

- 同一使用者的其他行程可以接回並核准，包括模型經 Bash 執行的命令。權限規則會先攔下未核准的 `ommd attach`，但使用者若已允許任意 Bash 命令，就擋不住。

# 建議里程碑

開放線。D-118 在 D-114 合入之後（兩者同改背景啟動）；D-120 在 D-118 與 SA-303 之後。

# 變更紀錄

- 初版（SA-036）：`--background` 可與 `--print` 併用。
- 2026-12-22 修訂（SA，D-118）：併用改為報錯；補齊 `--bg "<prompt>"` 的啟動、輸出、執行、接回與舊紀錄行為；AC 全部改寫。
- 2026-12-22（SA，D-118、D-120）：D-118 部分改為 PM 已採用；新增 FR-036-10（子命令報錯）；新增「常駐與等待核准」FR-036-11～20、AC-036-13～25，取代 FR-036-06 的過渡規則。
- 2026-12-22（SA，D-118）：PM 不核准子命令報錯；FR-036-10、AC-036-11 與相容性改為維持接受，並更正現況：子命令的錯誤與結束碼原本就有寫入記錄檔與紀錄。D-120 自訂值改為已核准。
- 2026-12-22（SA，D-127）：FR-036-08 註明 `respawn --all` 只處理執行中的工作階段。
- 2027-01-01：新增 SA-422 `/background`（FR-036-21～25、AC-036-26～28）（sa）。

## `attach` 的權限模式（D-397；sa 2027-01-01，CC 2.1.358 實測）

證據：`docs/architecture/D-397/`。背景工作階段以各模式啟動後 `attach`，footer 與寫檔行為皆為該工作階段的模式（`acceptEdits`、`plan`、`dontAsk`、`bypassPermissions`、`manual`、未指定時的 `auto`）。

- 使用者層 `defaultMode: acceptEdits` 不覆蓋以 `plan` 啟動的工作階段。
- `attach <id> --permission-mode acceptEdits` 不改變模式（仍為 `auto`）。
- 附加中以 Shift+Tab 切換 → detach 再 `attach` 沿用切換後的模式。
- `stop` 後 `attach` 喚醒、`respawn` 皆沿用原模式。

- FR-036-26：`attach`（含行程已結束而以同一對話續接時）與 `respawn` 必須沿用該工作階段目前的權限模式（含附加中切換的結果）；`attach` 端的設定 `defaultMode` 與旗標不覆蓋。bypass 仍受 REQ-411 的同意檢查。
- AC-036-29：`--bg --permission-mode plan` 結束後 `attach` → 模式為 plan、寫檔不直接執行。對照：以 `acceptEdits` 啟動 → 直接寫入。
- AC-036-30：附加中切到 `manual` 後離開再 `attach` → `manual`。

ommd 現況（讀碼，未執行）：`cli/src/commands/background/attach.rs:28-37` 以 `ommd --resume <對話>` 重開，只帶 safe-mode 與信任旗標，權限模式遺失。


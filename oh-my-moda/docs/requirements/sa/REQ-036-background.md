# REQ-036：背景啟動（`--bg`／`--background`）

**狀態：** 修訂稿（2026-12-22，SA，D-118），待 PM 採用。初版已於 SA-036 驗收；本次改變既有行為，見「相容性」。
**本 REQ 是 `--bg` 啟動行為的正本。** 啟動後的管理命令見 REQ-062、REQ-104；資料夾信任見 REQ-293；`rm` 的安全條件見 REQ-283。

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
- **FR-036-06 執行與接回**：
  - 背景工作階段以互動模式的權限規則執行 prompt。
  - 需要使用者核准的工具一律拒絕並把原因回傳模型，不得無限等待（ommd 自訂；CC 會停下來等使用者接回後核准，ommd 的背景行程目前無法接收輸入）。
  - 回合結束後行程結束，對話保留。`attach` 顯示已有輸出，再以同一個對話進入互動模式（REQ-104 既有行為；CC 的行程則會繼續等待輸入）。
- **FR-036-07 沒有 prompt**：建立工作階段，第一行結尾加 ` (idle — send a prompt to start)`，結束碼 0。記錄檔不得含「no prompt given」錯誤；`attach` 後可直接輸入第一個 prompt。
- **FR-036-08 舊紀錄的 `respawn`**：升級前以 `-p` 建立的紀錄，`respawn` 時報錯，結束碼 1，且不終止舊行程、不更動紀錄（ommd 自訂）：
  ```
  Error: background session "<短 ID>" was started with --print, which can't be combined with --bg. Start it again with: ommd --bg '<task>'
  ```
  - 這類紀錄的 `attach`、`logs`、`stop`、`rm` 照常可用。
  - `respawn --all` 略過這類紀錄並印出上列訊息，其餘照常重啟，結束碼 1。
- **FR-036-09 其他只支援 `-p` 的旗標**：`--bg` 搭配 `--output-format` 非 `text`、`--max-turns` 等旗標時，維持現有錯誤與結束碼 2。

# 非功能需求（NFR）

- NFR-036-01：模型回應時間不影響 `--bg` 的返回時間；在受信任資料夾內 2 秒內返回。
- NFR-036-02：啟動輸出的第一行固定以 `backgrounded · <8 位十六進位 ID>` 開頭，供腳本解析。

# 驗收條件（AC）

**測試方式：** 隔離 HOME、假金鑰、本機 stub、受信任的資料夾（AC-036-02 另有註明）。

- AC-036-01：受信任資料夾，stub 延遲 6 秒，`OUT=$(ommd --bg "hello")` → 2 秒內返回，結束碼 0；`OUT` 第一行符合 `backgrounded · [0-9a-f]{8}`，且不含 stub 的回覆與啟動畫面。stub 收到 1 個含 `hello` 的請求。
- AC-036-02：`--bg -p hi`、`-p hi --bg`、`--background --print hi`、`--bg -p --output-format json hi`，各在受信任與未信任資料夾執行 → 都是結束碼 1、stdout 為空、stderr 含 `--bg and --print conflict`；`ommd agents` 沒有新項目，stub 收到 0 個請求。
- AC-036-03：git repo 內 `ommd --worktree x --bg -p hi` → 同 AC-036-02，且沒有建立 worktree 與分支。
- AC-036-04：`ommd --bg "explain -p and --bg"` 與 `ommd --bg -- "-p"` → 正常建立，stub 收到的 prompt 與輸入相同。
- AC-036-05：`ommd --bg --name n1 "hello"` → 第一行為 `backgrounded · <ID> · n1`。
- AC-036-06：承 AC-036-01，完成後 `ommd logs <ID>` 含 stub 的回覆；在 pty 執行 `ommd attach <ID>` → 顯示先前的回覆並可繼續輸入，下一個請求含先前的對話。
- AC-036-07：stub 要求執行需核准的 Bash 命令 → 命令未執行，tool_result 為錯誤，背景行程在 stub 回覆後結束。
- AC-036-08：`ommd --bg` 沒有 prompt → 結束碼 0，第一行結尾為 `(idle — send a prompt to start)`，stub 收到 0 個請求；pty 內 `attach` 後輸入 prompt → stub 收到該 prompt。
- AC-036-09：放入一筆 `argv` 含 `--bg`、`-p` 且行程執行中的舊紀錄，執行 `respawn` → 結束碼 1，行程 pid 仍存在，紀錄不變；`attach` 與 `logs` 可用。
- AC-036-10：`ommd -p "test"` 不含 `--bg` → 行為不變，輸出不含 `backgrounded`。

# 相容性（須寫進 changelog）

- `--bg -p "<prompt>"` 改為報錯，請改用 `--bg "<prompt>"`。
- 工作階段輸出不再印到呼叫端的 stdout；要取得結果請用 `ommd logs`，或改用 `ommd -p`。
- ID 由 stderr 移到 stdout，`Background mode started` 移除。
- 須一併改寫的驗收腳本：`tests/acceptance/SA-062.sh`、`SA-104.sh`、`D-071.sh`。後兩支從 stderr 解析 ID。`SA-036` 的舊驗收結論依初版 AC，不適用於本版。

# 不在本次範圍

CC 另有下列行為，ommd 尚未支援，需要時另立 REQ：`--exec`；編輯檔案前自動移入 worktree；背景行程常駐並等待核准；`--bg` 位置不明確時的 `Couldn't tell whether --bg is a flag or text here`。

# 相依

- REQ-293 FR-293-14：啟動前的信任判定。D-118 完成後，其中 `--background` 加 `-p` 的過渡規則失效。
- REQ-062、REQ-104：管理命令。REQ-056：工作階段名稱。
- REQ-012：`-p` 與 `--output-format`。

# 待 PM 核准

1. **啟動輸出改為 CC 格式，且不佔用呼叫端 stdout**（FR-036-04、05）。這超出「併用改報錯」的原範圍，但現行做法是為了讓 `--bg -p` 印出結果而設；`-p` 移除後就沒有理由保留，而且會讓 `$(ommd --bg …)` 等到工作結束。
2. 背景中需要核准的工具直接拒絕（沿用現行行為）。
3. 舊的 `-p` 紀錄 `respawn` 時報錯，不自動移除 `-p`，因為原命令可能還有其他只支援 `-p` 的旗標。
4. 衝突訊息的理由改寫，不照抄 CC 的「無法 attach」：ommd 目前可以 attach 這類工作階段，照抄與事實不符。

# 建議里程碑

開放線，在 D-114 合入之後（兩者同改背景啟動）。

# 變更紀錄

- 初版（SA-036）：`--background` 可與 `--print` 併用。
- 2026-12-22 修訂（SA，D-118）：併用改為報錯；補齊 `--bg "<prompt>"` 的啟動、輸出、執行、接回與舊紀錄行為；AC 全部改寫。

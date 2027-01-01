# SA-186：LSP 工具與編輯後診斷（設計）

- 規格：REQ-186、backlog SA-186、`handoff/LEAD-OQ-RULINGS-2026-12-05.md` §1。
- 基準：main `b61b6a74f`；SA-384 分支 `pr/quick-sa-384-swe-20262788`。
- CC 依據：2.1.358，在斷網沙盒以假語言伺服器實測 19 個情境（`cc-2.1.358/*.txt`；重跑用 `run.sh`、`probe.py`、`fake_lsp.py`），另讀執行檔字串。標「字串」者只看到訊息文字，沒有重現。
- **沒有編譯，沒有跑 `cargo test`。** `Found N new diagnostic issues` 這行畫面文字來自 REQ 引用的文件，沒有實測。沒有以真的語言伺服器（rust-analyzer 等）測過。

## 1. 結論

1. **由誰啟動：ommd 自己，在第一次需要時才啟動。** 需要是指模型呼叫 `LSP`，或 Write／Edit 改了有對應伺服器的檔案。啟動時、閒置時都不啟動（同 CC）。
2. **設定只來自外掛**（`.lsp.json` 或 manifest 的 `lspServers`）。CC 不讀 `settings.json` 的 `lspServers`，也不讀專案的 `.lsp.json`。這與 REQ 的 FR-186-04 及 OQ-1 裁決不同，見 §3。
3. **未受信任的資料夾：** 互動模式本來就進不去。`-p` 照 CC 啟動。ommd 的 `-p` 在未受信任資料夾已經照 CC 執行專案 hook（REQ-293），單獨擋語言伺服器沒有保護效果。
4. **沙箱啟用時，語言伺服器必須在同一個沙箱內執行。** 這是本設計最重要的一點，理由見 §5.1。
5. **憑證：** 與 stdio MCP 相同，用 `sensitive_command` 移除 ommd 的金鑰，再加上外掛設定明確給的 `env`。CC 會把 `ANTHROPIC_API_KEY` 交給語言伺服器，ommd 不照做。
6. **拆成四張 PR，PR 1、PR 2 沒有前置，可以現在派**（§9）。PR 3、4 要等 REQ-186 改寫與 SA-384 PR-A。

## 2. CC 2.1.358 的行為

| 項目 | 結果 | 證據 |
|---|---|---|
| 何時有 `LSP` 工具 | 有外掛提供伺服器時才有；`--safe-mode`、`--bare` 沒有 | nav、safe、bare |
| `settings.json` 的 `lspServers`、專案 `.lsp.json` | 不生效，沒有工具，也沒有啟動 | settings |
| 何時啟動 | 第一次 `LSP` 呼叫或第一次編輯；閒置 6 秒沒有行程 | idle、nav、diag |
| 編輯是否等伺服器 | 不等。診斷到了才附在之後的請求 | diag |
| `LSP` 呼叫是否等啟動 | 等（`initialize` 延遲 8 秒仍成功） | slow_init |
| 未受信任 | 互動模式先問信任，同意前不啟動；`-p` 照常啟動 | untrusted_tui、untrusted |
| 工作目錄與根目錄 | 都是會話目錄；`positionEncodings` 只有 `utf-16` | nav |
| 環境變數 | 全部繼承，含 `ANTHROPIC_API_KEY`；`args` 與 `env` 都展開 `${VAR}` | nav |
| 行程群組 | 與 CC 同一群組 | nav |
| 當掉 | 該次呼叫回錯誤，下一次呼叫立即重啟，沒有等待；6 次呼叫至少啟動 5 次 | crash_def、crash_always |
| 請求逾時 | `requestTimeout`，預設 60 秒（字串） | slow |
| 正常結束 | 送 `shutdown`，隨即 SIGTERM；不理會的伺服器會**留下來** | nodie |
| CC 被 SIGKILL | 伺服器收到 stdin EOF 後自己結束 | sigkill |
| 權限 | 讀取類，不詢問；目錄外的檔案要詢問；deny `Read` 有效 | nav |
| 結果中的位置 | 列出全部，包含 deny `Read` 的檔案 | nav |
| plan 模式 | 可以用 | plan |
| 子代理 | 共用同一個伺服器；子代理編輯後的診斷交給**主會話** | agent |
| Bash 改檔 | 不通知伺服器；之後的 `LSP` 呼叫用的是**舊內容** | stale |
| 每檔診斷 | 120 項只附 10 項；含 hint | many、diag |
| 伺服器的文字 | 不轉義，診斷訊息可以寫出 `</new-diagnostics>` | diag |
| 自己的資料夾（scratchpad 等） | 不開啟，「because they can run what is saved there」 | 字串 |
| 檔案大小 | 超過 10 MB 不處理 | 字串 |

工具名稱是 `LSP`，參數為 `operation`、`filePath`、`line`、`character`（四者必填，行列都從 1 開始）與 `query`；九種操作見 `nav.txt` 的工具定義。**結果是純文字，不是 JSON。**

## 3. 需要更正的規格與裁決

| 原規格或裁決 | 實測 | 建議 | 決定者 |
|---|---|---|---|
| FR-186-04、OQ-1：讀使用者層與專案層設定 | CC 只讀外掛 | **只讀外掛。** 也少一個由 repo 直接指定執行檔的入口 | lead、pm |
| FR-186-01：工具名 `LspTool`，參數 `params` | 見 §2 | 照 CC 的定義 | sa 改寫 |
| AC-186-04、05：結果是 JSON | 純文字 | 照 CC | sa 改寫 |
| `transport` 含 `tcp`、`ws` | 沒有測 | v1 只做 stdio，其他值略過該伺服器並警告 | pm |
| OQ-4：編輯後 300 ms 去抖，最長 1 秒 | 伺服器自己推送，編輯不等待 | 取消去抖。組下一次請求時，附上已收到的 | lead |
| OQ-6：退避 1／2／4 秒 | 沒有等待 | 取消退避，保留上限 3 次（§6） | lead |
| OQ-7：工具邊界換算 UTF-8 位移 | 行列各減 1 直接送 | 照 CC，不換算 | lead |
| OQ-8：`env` 不展開 `${VAR}` | 會展開 | 照 CC，用 SA-384 的展開 | lead |
| OQ-9：`workspaceSymbol` 上限 100 | 150 個全部回傳 | 取消，用現有的工具輸出上限 | pm |
| OQ-2：摘要內嵌在工具結果 | 另附一段提醒，不在工具結果 | 照 CC；畫面仍顯示一行 `Found N new diagnostic issues in M files` | pm |

## 4. 架構

```mermaid
flowchart LR
  P[外掛 .lsp.json／manifest] --> C[agent/plugin/lsp.rs<br/>只解析]
  C --> S[agent/lsp：LspSession]
  T[LSP 工具] --> S
  E[Write／Edit 成功] -->|不等待| S
  S -->|需要時啟動| X[sandbox::server_command]
  X --> R[oh-my-moda-lsp<br/>協定、文件、診斷]
  R --> N[LspSession 的待送診斷]
  N -->|只在主會話| M[下一次請求的系統提醒]
```

| 檔案 | 內容 |
|---|---|
| 新 crate `oh-my-moda-children` | 由 `mcp/src/child_registry.rs`、`child_registry_stub.rs`、`stderr_tail.rs` 搬來 |
| 新 crate `oh-my-moda-lsp` | `frame.rs`（`Content-Length`）、`connection.rs`（請求、逾時、stdout 讀取）、`server.rs`（狀態、重啟）、`documents.rs`（開檔與同步）、`diagnostics.rs`、`uri.rs`、`format.rs`（結果文字） |
| `agent/src/plugin/lsp.rs`（新） | 解析外掛設定；做法同 SA-384 的 `plugin/mcp.rs` |
| `agent/src/lsp.rs`（新）＋`lsp/` | `LspSession`：副檔名對應伺服器、啟動、共用 |
| `agent/src/tool/lsp.rs`（新） | 工具定義與權限宣告 |
| `agent/src/loop_/lsp_notes.rs`（新） | 編輯通知與附加診斷 |

**`child_registry` 一定要共用，不能複製一份。** `install_signal` 只在訊號仍是預設處置時安裝處理函式；第二份登記表的處理函式會裝不上，SIGTERM 或 SIGHUP 時語言伺服器就不會被清理。

**`LspSession` 的共用：** `Agent` 加 `lsp: Option<Arc<LspSession>>`，在 `agent/loop_setup.rs` 交給 loop，在 `new_subagent` 複製給子代理。工具仍受子代理的工具清單限制。

## 5. 安全

### 5.1 沙箱

語言伺服器會執行資料夾裡的程式：rust-analyzer 執行 `build.rs` 與程序巨集，許多伺服器會載入專案的外掛或設定。若它在沙箱外執行，下列步驟就能離開沙箱，過程中沒有任何詢問：

1. 沙箱內的 Bash（或自動接受的 Edit）寫入 `build.rs`。
2. 模型呼叫 `LSP`，或編輯任何 `.rs` 檔。
3. 語言伺服器在沙箱外執行 `build.rs`，取得使用者的完整權限與網路。

做法：在 `tool/sandbox.rs` 加 `server_command(settings, mode, program, args)`。

- 沙箱啟用時，用與 Bash 相同的 `bwrap::prepare`：寫入範圍、憑證隱藏、網路規則都相同。**以 `without_asking` 建立，** 未列入的主機直接拒絕，因為啟動當下沒有對應的使用者操作可問。
- `failIfUnavailable` 為 true 而沙箱不可用時，不啟動，回錯誤。
- `excludedCommands` 有效：使用者可以明確讓某個伺服器在沙箱外執行。比對的是展開變數後的完整命令。
- 命令以引數傳遞：固定腳本 `exec "$@"` 加上逐項引數，不拼接字串。
- 沙箱未啟用時，與 stdio MCP 相同，直接啟動。這時沒有新的邊界被跨越；同 CC，寫在使用說明。

CC 的字串只提到 macOS 的一種設定會限制語言伺服器的網路，看不出有檔案沙箱。**這是比 CC 嚴格的地方，請 lead 確認，並由 pm 記錄理由。** 代價：伺服器要寫 `~/.cache` 或下載套件時會失敗，使用者要設定 `allowWrite`、允許的網域或 `excludedCommands`；啟動失敗的訊息要寫出這三個設定名稱。

沙箱帶來的三個實作限制：

| 限制 | 做法 |
|---|---|
| 沙箱有自己的 PID 空間；`initialize.processId` 是外面的編號，會監看父行程的伺服器找不到它就自行結束 | 沙箱內送 `processId: null`，沙箱外送實際編號 |
| `--die-with-parent` 跟著**啟動它的執行緒**，不是行程；tokio 的 blocking 執行緒閒置約 10 秒就結束，伺服器會被一起殺掉（已實測：啟動 bwrap 的執行緒結束後，行程隨即被 SIGKILL） | 只能在 async worker 執行緒 `spawn`，不可放進 `spawn_blocking`；測試 T9 |
| `SandboxRun::close` 會等沙箱內的行程全部結束 | 伺服器結束後才呼叫，而且放在 `spawn_blocking` |

會話中以 `/sandbox` 切換沙箱：下一次使用時，設定不同的伺服器先停止再重啟，不沿用沙箱外的行程。

### 5.2 信任與停用

| 情況 | 結果 |
|---|---|
| 互動、背景、`--remote-control`，未受信任 | 啟動 ommd 時已被 `workspace_trust` 擋下 |
| `-p`，未受信任 | 啟動（同 CC、同專案 hook）。使用說明加一句，並指向 `--safe-mode` |
| `--safe-mode`、`--bare` | 沒有工具，也不啟動 |
| deny 規則完整停用 `LSP` | 沒有工具，編輯後也不啟動 |
| `--restricted` | 與 stdio MCP 用同一個 `allowedCommands` 檢查 |
| 檔案不在工作目錄或附加目錄 | 不因編輯而啟動或通知；`LSP` 工具照讀取規則詢問 |
| scratchpad、`~/.moda` 內的檔案 | 不開啟，回說明文字（同 CC） |

伺服器的 `command` 來自使用者安裝的外掛。安裝時已列出元件；`unsupported.rs` 目前把 LSP 列為未支援，PR 3 移除該行，改在安裝時告知「會執行語言伺服器」，做法同 SA-384。

### 5.3 環境變數

1. 以 `sensitive_command` 建立（移除 `SENSITIVE_ENV_VARS` 與供應商變數）。
2. 加上 `CLAUDE_PLUGIN_ROOT`、`CLAUDE_PLUGIN_DATA`、`CLAUDE_PROJECT_DIR`。
3. 最後加上外掛的 `env`，以 SA-384 的函式展開。展開後的值要遮蔽，不出現在錯誤與除錯紀錄。

使用者自訂的其他變數（例如 `MY_SECRET_TOKEN`）照樣繼承，與 Bash、MCP 一致。

### 5.4 伺服器送來的內容

全部視為不可信。結果文字與診斷都移除控制字元；診斷以 `system_reminder::wrap` 包裝，既有的轉義會處理結束標記，不另造 `<new-diagnostics>` 標籤。單一訊息上限 64 MiB，`Content-Length` 超過就停止該伺服器。伺服器要求 `workspace/applyEdit`、`window/showDocument` 一律回「不支援」，不改檔、不開網址。

## 6. 行程生命週期

| 階段 | 做法 | 與 CC |
|---|---|---|
| 識別 | （伺服器名稱、根目錄、沙箱設定）各一個行程；根目錄取 `exec_cwd::current()`，因此 worktree 子代理有自己的伺服器 | CC 未測 worktree |
| 數量 | 同時最多 8 個；超過時停止最久沒用的 | ommd 自訂 |
| 啟動 | 同一把鎖內只啟動一次，並行呼叫等同一個結果；`startupTimeout` 預設 60 秒 | 預設值為 ommd 自訂 |
| 群組 | `process_group(0)`。**回合中的 `Ctrl+C` 是真的 SIGINT，會送到同群組的所有行程**，不分開的話中斷回合就會殺掉伺服器 | 不同，CC 使用 raw 模式 |
| 中斷回合 | 送 `$/cancelRequest`，不停止伺服器 | |
| 當掉 | 該次回錯誤（結束碼與 stderr 末段），下一次使用時重啟；連續 3 次（`maxRestarts`）沒有成功回答就停用到會話結束。成功回答一次即歸零 | 上限沿用裁決 |
| `restartOnCrash: false` | 不重啟，回錯誤 | 同 CC（字串） |
| worktree 移除 | 先停止根目錄在其中的伺服器 | |
| 正常結束 | `shutdown`、`exit`、關閉 stdin，500 ms 後 SIGTERM，再 500 ms 後 SIGKILL | CC 會留下不理會的伺服器 |
| `process::exit`、SIGTERM、SIGHUP | `child_registry` 處理：關閉 stdin → SIGTERM → SIGKILL。登記表增加「以群組結束」旗標，連同伺服器的子行程一起停止 | |
| ommd 被 SIGKILL | 伺服器收到 EOF；沙箱內另有 `--die-with-parent` | 同 CC |

所有伺服器同時關閉，總等待不超過 1 秒，不可逐一累加。

## 7. 文件同步與診斷

**同步。** `LspSession` 記錄每個已開啟檔案最後送出的內容雜湊。

- 編輯成功後：讀取檔案，送 `didOpen` 或整份內容的 `didChange`，再送 `didSave`。在背景執行，**工具結果不等它**。
- `LSP` 呼叫前：重讀該檔，雜湊不同就先送 `didChange`。這修正 CC「Bash 改檔後用舊內容」的問題，成本是一次讀檔。其他已開啟的檔案不檢查。
- 同一檔案的同步依序進行，版本號遞增。最多同時開啟 100 個檔案，超過時關閉最久沒用的。
- 超過 10 MB、非 UTF-8 的檔案不送；呼叫 `LSP` 時回說明。

**診斷。**

1. 伺服器推送 `publishDiagnostics` 時，整份取代該檔目前的診斷。
2. 主會話組下一次請求時取出「新的」：同一檔案中，沒有送過的（嚴重度、代碼、來源、訊息）組合，以個數比較、不比行號。編輯使行號移動時不會重複通知；同一錯誤多出一處會通知。
3. 每檔最多 10 項，依嚴重度再依行號排序；整次最多 30 項，其餘寫 `… +N more`。每項訊息上限 500 字元。
4. 只因 `LSP` 呼叫而開啟、本會話沒有改過的檔案標 `(elsewhere)`，說明「可能原本就有」。
5. 只附在主會話，包含子代理編輯造成的（同 CC）。
6. 接點有兩處：一批工具結果之後（`hook_context.rs` `flush_hook_contexts` 末尾），以及新的使用者訊息（`user_messages.rs`）。以 `HistoryEntry::Injected` 寫入會話紀錄，`--resume` 不重新執行。
7. deny `Read` 的檔案不附診斷；訊息可能引用其內容。

## 8. 權限接點

| 位置 | 改動 |
|---|---|
| `tool/lsp.rs` | `file_use` → `FileUse::path(AccessKind::Read, "filePath", args)`；deny、worktree、連結檢查因此沿用 `file_gate` |
| 同檔 `invoke_filtered` | 結果略過 deny `Read` 的位置，並註明略過幾個。CC 會列出；ommd 的搜尋類工具一律略過，照 ommd 的規則 |
| `config/src/tool_names.rs` | `BUILTIN` 加 `"lsp"`；`path_key` 加 `lsp → filePath` |
| `config/src/permission.rs:246`、`permission/scope.rs:53` | `lsp` 併入讀取類，目錄外時詢問 |
| `loop_/tool_permission.rs` `is_readonly_tool` | 加 `"LSP"`，plan 模式可用 |
| `hooks` | 對外名稱 `LSP`，`PreToolUse`、`PostToolUse` 照一般工具 |

大小寫：登記名稱為 `LSP`，比對用 `canonical`。寫死小寫的 `match` 要逐一確認，漏一處就會變成每次詢問；由 T12 檢查。

## 9. 拆 PR

| PR | 內容 | 前置 | 使用者看得到 |
|---|---|---|---|
| 1 | **純搬移：** `child_registry`、`stderr_tail` 移到 `oh-my-moda-children` | **無，現在可派** | 否 |
| 2 | `oh-my-moda-lsp`：協定、狀態、同步、診斷整理、結果文字；登記表的群組旗標。以假伺服器測試 | PR 1 | 否 |
| 3 | 外掛設定、`LspSession`、沙箱、`LSP` 工具、權限、使用說明 | PR 2、**SA-384 PR-A**、REQ-186 改寫 | 是 |
| 4 | 編輯後診斷與畫面摘要行 | PR 3 | 是 |

- PR 3 的沙箱與工具**不可拆開**，否則會有一段時間能繞過沙箱。
- PR 3 會改 `plugin/loading.rs`，與 SA-384、D-312 的分支重疊；等兩者合入再開。目前沒有其他分支改 `child_registry`、`tool_names.rs`、`hook_context.rs`。
- PR 4 可以在 PR 3 之後單獨延到下一版；工具本身已可用。

## 10. 測試

| # | PR | 內容 |
|---|---|---|
| T1 | 1 | 搬移前後 CI 測試清單相同 |
| T2 | 2 | 分段到達、一次多則、標頭大小寫、超過上限的 `Content-Length` |
| T3 | 2 | 逾時回錯誤並送 `$/cancelRequest`；遲到的回答不會配到別的請求 |
| T4 | 2 | 當掉後下次重啟；連續 3 次停用；中間成功一次會歸零 |
| T5 | 2 | 不理會 `shutdown`、EOF、SIGTERM 的伺服器與其子行程，在期限內都結束 |
| T6 | 2 | 診斷：行號移動不重複、同訊息多一處會通知、每檔 10 項、含結束標記與控制字元 |
| T7 | 3 | 沙箱啟用時，假伺服器寫工作目錄外、讀隱藏的憑證、連線未列入主機都失敗；**對照：沙箱關閉時同一伺服器成功** |
| T8 | 3 | `failIfUnavailable` 時不啟動；`excludedCommands` 有效；切換 `/sandbox` 後換新行程 |
| T9 | 3 | 沙箱內閒置 15 秒後仍是同一個行程；`processId` 為 `null` |
| T10 | 3 | 環境沒有 ommd 金鑰（只比對名稱）；外掛明確給的值存在；錯誤訊息不含展開值 |
| T11 | 3 | 啟動後未使用時沒有行程；`--safe-mode`、`--bare`、deny `LSP` 時沒有工具也沒有行程 |
| T12 | 3 | 目錄內不詢問、目錄外詢問、deny `Read` 拒絕、plan 模式可用；結果略過 deny 的位置 |
| T13 | 3 | 專案 `.lsp.json` 與 settings 的 `lspServers` 不生效 |
| T14 | 3 | 真的 PTY：回合中按 `Ctrl+C`，伺服器仍是同一個行程 |
| T15 | 3 | Bash 改檔後呼叫 `LSP`，伺服器先收到新內容 |
| T16 | 4 | 伺服器延遲 5 秒時，Edit 不等待；診斷附在之後的請求 |
| T17 | 4 | 子代理編輯後，診斷只出現在主會話；`--resume` 不重複 |

驗收另需一次真的伺服器：rust-analyzer，沙箱開與關各一次，由 qa 執行。假伺服器測不出快取目錄與下載的問題。

## 11. 風險

- **沙箱內的實際可用性未知。** rust-analyzer 需要 `target/` 與 cargo 快取。若 qa 發現常見伺服器在預設沙箱都不能用，改善方向是加預設可寫的快取目錄，不是移到沙箱外。
- **記憶體。** 語言伺服器可能用數 GB。設有 `CLAUDE_CODE_TOOL_MEMORY_LIMIT` 時，沙箱路徑已套用 `memory_limit::launcher`；沙箱外也要走同一個 launcher。
- **診斷晚到。** 回合已結束才到的診斷，附在下一則使用者訊息（同 CC）。模型可能在看到錯誤之前就說完成。
- **既有問題（不在本項範圍）：** stdio MCP 伺服器沒有自己的行程群組，回合中按 `Ctrl+C` 可能一起收到 SIGINT。這是讀程式推得，沒有實測。

## 12. 待決定

| # | 問題 | 建議 | 決定者 |
|---|---|---|---|
| 1 | §3 的十項更正 | 全部照表 | lead、pm |
| 2 | 沙箱啟用時，伺服器也在沙箱內（比 CC 嚴格） | 是 | lead；理由由 pm 記錄 |
| 3 | 不把 ommd 金鑰交給伺服器（與 CC 不同，與 ommd 的 MCP 相同） | 是 | lead |
| 4 | `-p` 在未受信任的資料夾是否啟動 | 啟動，同 CC | lead |
| 5 | PR 1、2 是否現在派 | 是；兩者不受 §3 影響，除了重啟上限 | lead |

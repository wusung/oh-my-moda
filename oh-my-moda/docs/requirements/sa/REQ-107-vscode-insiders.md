# REQ-107：VS Code／VS Code Insiders 支援（重核 `--vscode-insiders`）

**狀態：** PM 已採用（2026-12-20，backlog d5db65cdf；OQ-1＝B：`--vscode-insiders` 印 deprecation 並 exit 1 指向 `--ide`，下一個 minor 移除，SA-309）。backlog SA-222 指向本檔。

> **backlog 對應：** backlog SA-222（列名 `REQ-222-vscode-insiders.md`，該檔不存在）指的就是本檔 REQ-107-vscode-insiders.md。

## 功能描述
舊版本 REQ 宣稱 `claude --help` 有 `--vscode-insiders`，提供終端內建編輯器（語法高亮、補全、跳到定義）。重核結果：CC 2.1.353 無此選項，官方文件也無此功能。本 REQ 改為：
1. 記錄 CC 對 VS Code／VS Code Insiders 的實際支援方式；
2. 判定 ommd 的 `--vscode-insiders` 內建編輯器處置；
3. 把 VS Code Insiders 的真正對標需求指向 REQ-041（`--ide`）。

## 現況（ommd）
- `crates/oh-my-moda-cli/src/args.rs:319-321`：`--vscode-insiders` 旗標（說明「Enable VS Code Insiders built-in editor」，`ommd --help` 有列）。
- `crates/oh-my-moda-cli/src/interactive.rs:79-84`、`crates/oh-my-moda-cli/src/commands/default.rs:253-258`、`default.rs:331`：帶旗標時進入 `handle_vscode_insiders_mode`。
- `crates/oh-my-moda-cli/src/editor/`（`mod.rs` 221 行、`keys.rs` 434 行、`view.rs` 151 行，共 806 行；`main.rs:37` `mod editor;`）：終端全螢幕編輯器，有關鍵字高亮與補全；`keys.rs:283` `handle_ai_command` 名為 AI，實為本地指令（如 `get-content`），不呼叫模型；無跳到定義（commit 241f98392、cc055b1f9，掛 SA-206）。
- `scripts/module-baseline.json:17-18` 列有 `editor/keys.rs::handle_ai_command`（109 行）與 `handle_insert_mode`（108 行）兩筆函式超標基準。
- 非終端執行：`ommd --vscode-insiders </dev/null` 印 `Error: VS Code Insiders mode requires a terminal`，**exit 0**（已部署 rc.11 實測，`/tmp/cc-sa024/out/ommd-vsi.txt`）。
- `crates/oh-my-moda-cli/src/ide.rs:44-66` `detect_ide()`：只在 PATH 找 `code`、`jetbrains`、`idea` 等執行檔，找到就以 cwd 為參數啟動該執行檔（`ide.rs:101-112`）；不偵測 `code-insiders`，也不走 CC 的 lock file／`ide` MCP server 連線（屬 REQ-041 的落差，本 REQ 不處理）。

## Claude Code 行為（來源）
以下引文擷取日期 2026-12-20。

- `claude --help`（2.1.353）：無 `--vscode-insiders`；相關選項只有 `--ide  Automatically connect to IDE on startup if exactly one valid IDE is available`。
- https://code.claude.com/docs/en/vs-code：
  - 「The extension is the recommended way to use Claude Code in VS Code, and you can also install it in Cursor and other editors built on VS Code.」
  - 「You can also search for "Claude Code" in your editor's Extensions view, or get it from Open VSX for other editors built on VS Code.」
  - Prerequisites：「VS Code 1.94.0 or later」、「A paid Claude plan (Pro, Max, Ultra, Team, or Enterprise), or a Claude Console account if you pay for API usage」
- https://code.claude.com/docs/en/vs-code-settings（Run the Claude Code CLI with VS Code）：
  - 「**VS Code's integrated terminal**: with the extension installed, open the terminal with `` Ctrl+` ``, and run `claude`. The CLI connects automatically.」
  - 「**An external terminal**: run `claude` in the folder that's open in VS Code, type `/ide`, and select VS Code.」
  - 「The CLI connects to VS Code through a local MCP server named `ide`, which the VS Code extension runs.」
  - 「each extension activation generates a fresh random auth token and writes it to a lock file at `~/.claude/ide/<port>.lock`. The CLI must present the token as the `X-Claude-Code-Ide-Authorization` header to connect.」
- https://code.claude.com/docs/en/cli-reference：「`--ide` | Automatically connect to IDE on startup if exactly one valid IDE is available」
- 文件檢索：`vs-code.md`、`vs-code-guide.md`、`vs-code-settings.md`、`cli-reference.md` 全文搜尋 `insiders`（不分大小寫）0 筆。官方文件未個別提及 VS Code Insiders。

### CC 2.1.353 黑箱實測（2026-12-20，SA）
**環境**：隔離 `CLAUDE_CONFIG_DIR=/tmp/cc-sa024/cfg`，假金鑰，本機假 Messages API。證據：`/tmp/cc-sa024/out/`（`vsi.*`、`ide.*`、`binary-insiders-strings.txt`），暫存、未進 repo。

| # | 指令／檢查 | 結果 |
|---|---|---|
| 1 | `claude -p hi --vscode-insiders` | exit 1，stderr：`error: unknown option '--vscode-insiders'` |
| 2 | `claude -p hi --ide --output-format stream-json --verbose`（本機無 VS Code） | exit 0；init 的 tools、`mcp_servers` 與不帶 `--ide` 相同；無任何訊息 |
| 3 | `strings` CC 執行檔（`~/.local/share/claude/versions/2.1.353`）搜尋 insiders | 有 `Visual Studio Code - Insiders.app`、`.vscode-insiders`、`.vscode-server-insiders` 字串，與 `Visual Studio Code.app`、`VSCodium.app`、`.cursor-server` 等並列 |

觀察：#3 顯示 CC 的 IDE 偵測／擴充功能安裝程式碼認得 VS Code Insiders 的安裝路徑與 remote server 目錄，但文件未記載、本機無 VS Code 無法實測其行為，**不作為對標依據**，只列入 OQ-3 供 REQ-041 重核時驗證。

## 使用者故事
- 作為 ommd 使用者，我不應看到一個名稱暗示「VS Code Insiders 整合」、實際卻是終端小編輯器的旗標。
- 作為使用 VS Code Insiders 的開發者，我希望 ommd 在 Insiders 的整合終端執行時，能像 CC 一樣連到編輯器（此需求歸 REQ-041）。

## 功能需求（FR）
依 PM 裁決 OQ-1＝B（過渡一版後移除非 CC 功能）：
- **FR-107-01 旗標過渡與移除**：
  - 本版：`--vscode-insiders` 仍可辨識，但不進入編輯器。stderr 印一行 deprecation，說明 Claude Code 沒有此選項、請改用 `--ide`，然後 exit 1。
  - 下一個 minor（SA-309）：移除旗標，`ommd --vscode-insiders` 成為 CLI 未知選項錯誤（對標 #1）。
- **FR-107-02 移除編輯器**：移除 `crates/oh-my-moda-cli/src/editor/` 與 `interactive.rs`、`commands/default.rs` 中的呼叫分支；`main.rs` 移除 `mod editor;`。移除後依 AGENTS.md 以 `module_lint.py --write-baseline` 下修基準（刪除 `scripts/module-baseline.json` 中兩筆 `editor/keys.rs` 項目）。
- **FR-107-03 文件**：`ommd --help` 與 `docs/usage.md`（repo 根目錄，現有 `--vscode-insiders` 段落）不再出現此旗標；`docs/changelog.md` 列為不相容變更。歷史紀錄（`docs/releases/`、`docs/coordination/`）不改。
- **FR-107-04 VS Code Insiders 對標轉交**：VS Code（含 Insiders）的連線需求在 REQ-041 重核時處理，本 REQ 不定義連線行為（見 OQ-2、OQ-3）。

## 非功能需求（NFR）
- NFR-107-01：移除為單一 PR，只刪除 `--vscode-insiders` 相關程式與測試，不夾帶其他行為改動；PR 說明首行寫「**大量刪除：** 移除非 CC 功能 `--vscode-insiders`（REQ-107）」。
- NFR-107-02：移除後 `cargo test` 測試清單只少 editor 相關測試，其他測試與 main 相同。

## 驗收條件（AC）
- AC-107-01：
  - 本版：`ommd --vscode-insiders </dev/null` 時，exit 1，stderr 一行 deprecation 含 `--vscode-insiders` 與 `--ide`，不進入編輯器，stdout 空。
  - SA-309 之後：exit 非 0，stderr 為 CLI 未知選項訊息。
- AC-107-02：`rg -n -i 'vscode_insiders|vscode-insiders|handle_vscode_insiders_mode' crates/` 無結果；`crates/oh-my-moda-cli/src/editor/` 不存在。
- AC-107-03：`ommd --help` 不含 `vscode-insiders`。
- AC-107-04：`cargo test --workspace` PASS；`scripts/py/module_lint.py` PASS；`rg -n 'editor/' scripts/module-baseline.json` 無結果。

## 相依
- REQ-041（`--ide`）：VS Code／Insiders 的實際對標落在此；ommd 現行 `detect_ide()` 啟動 IDE 執行檔的做法與 CC（連擴充功能的 `ide` MCP server）不同，須另案重核。
- SA-206（backlog）：`--vscode-insiders` 實作原掛此單，移除時同步註記。

## 建議里程碑
開放線（v0.9.0 之後）；SPRINT-FOCUS 期間不派。移除單可在任何 minor 版出，建議與 REQ-041 重核分開。

## 優先序與規模
P3／S：刪約 806 行編輯器與 3 處呼叫分支、改說明與 changelog；無新邏輯。

## 依賴關係圖
```mermaid
graph LR
  B222[backlog SA-222] --> R107[REQ-107 移除 vscode-insiders]
  S206[SA-206 原實作] --> R107
  R107 -->|VS Code Insiders 連線轉交| R041[REQ-041 ide 重核]
  EXT[CC VS Code 擴充功能 ide MCP server] -.-> R041
```

## 開放問題
- **OQ-1（PM）`--vscode-insiders` 處置**
  - 事實：CC 無此選項（黑箱 #1 exit 1 unknown option），文件無「內建程式碼編輯器」；依產品原則「對標 CC」，此為多出來的非 CC 功能。
  - 選項：
    - A：直接移除（FR-107-01～03），下一版即為未知選項。
    - B：保留一版，旗標只印 deprecation 並 exit 1（不再開編輯器），下一個 minor 移除。
    - C：保留現狀（須以 moda 例外理由核准，SA 找不到理由）。
  - SA 建議 A：此旗標無對應 CC 行為可相容，現行功能也不完整（「AI」指令不呼叫模型、無跳到定義、非終端 exit 0）；backlog SA-222 改 Rejected，另開移除單給 lead 排程。
- **OQ-2（PM）VS Code／Insiders 整合的範圍**
  - CC 的整合由 Anthropic 的 VS Code 擴充功能提供 `ide` MCP server，lock file 在 `~/.claude/ide/<port>.lock`。ommd 若要連線，需讀 CC 擴充功能的 lock file（或另做 ommd 擴充功能）。
  - SA 建議：交 REQ-041 重核時一併裁定，不在本 REQ 決定。
- **OQ-3（Lead）Insiders 偵測**
  - CC 執行檔含 Insiders 路徑字串（黑箱 #3），但行為未記載、未實測。
  - SA 建議 REQ-041 重核時，在有 VS Code Insiders 的機器以 `claude --ide`、`/ide` 實測後再決定是否對標。

- **PM 裁決（2026-12-20，backlog d5db65cdf）**
  - OQ-1＝B：本版 `--vscode-insiders` 印 deprecation 並 exit 1，指向 `--ide`；下一個 minor 移除旗標與 editor 模組（SA-309）。FR-107-01、AC-107-01 已改。
  - OQ-2：VS Code 整合範圍歸 REQ-041。
  - OQ-3：交 Lead。

## 變更紀錄
- 2026-12-06：初版（49a77cea9；誤稱 `claude --help` 有 `--vscode-insiders`，需求寫成終端內建編輯器）。
- 2026-12-20：依 CC 2.1.353 重核改寫（SA；PM DONE-NOEVID 核對 23f8095e6）：確認 CC 無 `--vscode-insiders`，CC 的 VS Code／Insiders 支援為擴充功能＋`--ide`／`/ide`；狀態改「建議不採用（待 PM 裁決）」，FR／AC 改為移除 ommd 的非 CC 編輯器並轉交 REQ-041；註明 backlog SA-222 指向本檔；新增 OQ-1～3。
- 2026-12-20：PM 採用（d5db65cdf），OQ-1＝B，FR-107-01／AC-107-01 改為過渡一版（deprecation＋exit 1）後由 SA-309 移除。

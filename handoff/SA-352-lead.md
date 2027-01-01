**Task ID:** SA-352（REQ-314 批次 2：FR-314-06～07、09～14）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，安全（伺服器字串不可信）
**前置：SA-416 合入 main**（改 `catalog.rs`、`mcp/mod.rs`、`client.rs`）。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-352-swe-<n>`（`<wt>`，分支 `SA-352-swe-<n>`，從 main 建）

# MCP prompt 命令 `/mcp__<伺服器>__<prompt>`

讀 REQ-314（`<wt>/oh-my-moda/docs/requirements/sa/`），「CC 2.1.358 補測」與其 PM 裁決優先於前文。錨點讀自 main `fcee07b3e`，未執行。

## 裁決

- 命名：伺服器名轉換同工具名，prompt 名原樣；含空白、控制、不可見或 bidi 字元者不提供。完整命令名撞名者全部不提供並警告。優先序：內建 ＞ 使用者命令／技能 ＞ MCP。
- 參數：空白分隔、單雙引號、依定義順序、多的忽略；引號未閉合則整段含引號為第一個參數；缺必填不送 `prompts/get`。缺的選填參數**不放進** `arguments`（全缺或 prompt 無參數定義時送 `{}`）；明確給的 `""` 照送空字串（CC 實測，REQ-314 末節，`3db426631`）。
- 控制字元：內容原樣送模型；任何終端輸出（名稱、描述、參數名、錯誤、警告）一律 `strip_terminal_controls`（`catalog.rs` `report()` 目前原樣印）。描述上限 4,096 字元。
- 標記：內容與 URI 中的 `<system-reminder`、`<command-` 及其結束標籤，`<` 改 `&lt;`（不分大小寫）。`@`、`!`、`/` 原文保留、不展開。
- 大小：組完的全部內容套 MCP 工具結果上限（`result_limit.rs`：50,000 字元、25,000 token、`MAX_MCP_OUTPUT_TOKENS`）；超過即報錯、不呼叫模型。
- 內容型別：文字、內嵌文字資源（`[Resource from <s> at <uri>] …`）；其他各換一行「未支援」。多則訊息（含 `assistant`）全部當使用者側；空 `messages` 仍送命令標記。
- 失敗：逾時固定 60 秒（不受 `MCP_TOOL_TIMEOUT` 影響）。伺服器錯誤、中斷、逾時：訊息含伺服器名與原因，不呼叫模型、不寫紀錄，`-p` exit 1，互動可 Esc 中止。**逾時**另送 `notifications/cancelled`（`requestId`＝該 `prompts/get` 的 id、`reason: "SdkError: Request timed out"`）；互動 `Esc`／`Ctrl+C` 不送（CC 實測 5 秒內未收到）。
- 政策：deny `mcp__s`、`mcp__s__*` 不擋 prompt。未核准 `.mcp.json`、`disabledMcpjsonServers`、managed `deniedMcpServers`／`allowedMcpServers` 擋下者不啟動、不提供。
- 旗標：`--disable-slash-commands`、`--bare` 仍可執行；`--safe-mode` 不提供。
- 來源：只有使用者輸入與 `-p` 提示（含 `initialPrompt` 接上後字串）可觸發；模型、子代理、背景通知、notice、remote control 不可。
- Hook：`UserPromptSubmit` 只收原始命令字串，擋下則沒有 `prompts/get`。`UserPromptExpansion` 不在本單。
- 不在本單：`/` 選單與 `(MCP)` 顯示（AC-314-12，移 SA-356；本單提供清單 API）。

## 必過：內容不得取得使用者身分

- 使用者打的命令（三行 `<command-*>` 標記，照 REQ 格式）記 `HistoryEntry::User`；**伺服器內容一律 `HistoryEntry::Injected`**。記成 `User` 會被 `loop_.rs` `recent_user_context`（約 254）當成使用者授權。
- 內容不得回灌 `handle_input_line`、技能展開、slash 分派或 `read_mentions`。命令參數中的 `@` 也不展開；同回合排在前面的使用者訊息（D-198）照常展開。
- `goal_loop.rs`（約 111）固定 `typed=true`：MCP 回合須傳 false。
- `goal.rs`（約 244）把 `Injected` 標成「系統附加」餵給目標評估器：查證伺服器內容不會被當系統訊息，需要時加來源標示。
- 內容開頭若是 `Base directory for this skill: `（`compact/carry.rs`）或 SessionStart 前綴（`loop_/session_start.rs`），前面補換行。
- 內容與描述不進 debug log（只記長度）。

## 改法與限制

- `mcp` crate 新檔放 `prompts/list`（分頁、能力判斷、`list_changed`）與 `prompts/get`。agent 新檔 `tool/mcp/prompts.rs`＋`prompts/{args,content,tests}.rs`；cli 新檔 `commands/default/print_mcp_prompt.rs`、`interactive/mcp_prompt.rs`。
- `list` 失敗只警告、工具照常；未宣告 `prompts` 能力不送 `list`。
- `-p`：`startup.rs`（約 22）只等 2 秒；輸入以 `/mcp__` 開頭時等目標伺服器完成或失敗（上限 `MCP_TIMEOUT`）。互動不等、不排隊，未連上即 `Unknown command`。
- 不存在的名稱：`-p` 當一般文字，互動 `Unknown command`（現行）。
- `interactive.rs`（約 223）`slash_disabled::report` 會先擋掉，須放行已知 MCP prompt；約 406 `to_model` 須涵蓋它（hook 在 `prompts/get` 之前）。
- `system/init`（`default.rs` 約 462）目前沒有 `slash_commands`：新增，本單只列 MCP prompt。
- 行數：`agent.rs` 800／800 不可增；`default::run`（215）、`interactive_loop`（197）基準不可增；`handle_input_line` 近 100 行；`slash_commands.rs` 776／800，邏輯不放這裡。
- 重疊：SA-384、D-425／D-423、SA-396、D-413、SA-139。開工與送審前各併一次 main。SA-120、SA-161、SA-350 後合者自行 rebase。建議排在 SA-384 與 D-425 之後。

## Commit（各停下送審）

① mcp 協定 → ② agent 清單／參數／內容／回放 → ③ `-p`、stream-json、整合測試 → ④ 互動、PTY、usage。

## 測試（先寫；`cli/tests/it/sa352_*.rs`，名稱 `sa352_` 開頭，依字母序登記）

新 fixture `sa352_mcp_prompts.py`（不改 `sa305`）。隔離 HOME、127.0.0.1 stub、假金鑰；以 stub 請求紀錄與檔案判定。每列對照只改括號內一項。
- 執行：`prompts/get` 1 次且請求含內容（`hey /mcp__…`、不存在名稱、無能力 → 0 次）。
- 內容 `@a.txt` 不附檔（使用者自己打 → 附）；`` !`touch x` `` 無檔案、`/compact` 原文（同命令放使用者命令檔 → 產生）。
- 分類器請求不含內容（使用者打同字串 → 含）；標記被跳脫、偽技能前綴壓縮後不保留（真技能 → 保留）。
- 控制字元：模型請求保留、stderr／畫面沒有（無控制字元字串原樣顯示）。
- 參數三例與未閉合引號；缺必填 exit 1、零模型請求（補齊 → 送出）。
- error、斷線、超限：exit 1、零模型請求（正常、上限內 → 送出）。60 秒逾時用可注入時間的單元測試，不加產品開關。
- 撞名兩台都不提供（改名 → 提供）；自訂同名命令優先（移除 → 走 MCP）。
- 未核准、managed deny → 伺服器沒啟動（核准、移除 → 啟動）；permission deny `mcp__s` → 仍執行。
- 延遲 6 秒 `-p` 仍執行；`--disable-slash-commands`、`--bare` 可執行（`--safe-mode` → 當一般文字）。
- `UserPromptSubmit` exit 2 → 0 次 `prompts/get`（exit 0 → 1 次）。
- 缺選填：請求 `arguments` 無該鍵（給 `""` → 有鍵且為空字串）；逾時 fixture 收到 `notifications/cancelled` 且 `requestId` 相符（期限內回應 → 沒有）。
- 分頁兩頁都在、名稱含空白不列；`list_changed` 後可執行（不通知 → 不可）；`/goal` 重試不展開。

發現需改既有斷言時先停下回報。

## 步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-mcp -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-352:`）。本機不跑 `cargo test`／`cargo build`。
- commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa352_`（項數大於 0），另跑 `sa416_`。
- 不開 PR、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 文件：`<wt>/docs/usage.md`（用法、限制、與 CC 不同處）、`<wt>/docs/notes/swe/SA-352.md`。
- **未實測**（暫照上文、標未驗證）：remote control 來源行為。
- 不在本單：`-p` 遇不存在的斜線命令附 `system-reminder`（PM 另立 SA-448）；本單維持「`-p` 當一般文字」。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead／pm）

1. 標記跳脫依 REQ-314 PM 節（比 CC 嚴，只跳脫 `system-reminder` 與 `command-*`）；你先前另有「其餘照 CC」，請確認。
2. 超限取報錯（工具結果現行行為是存檔加摘錄）。
3. 選單（AC-314-12、FR-314-08）移 SA-356：triage 預設，需 pm 同意（SA-356 目前 Blocked）。
4. `system/init` 的 `slash_commands` 只列 MCP prompt；要照 CC 列全部應另立單。
5. MCP stdio 單行無大小上限（D-403），本單上限擋不住讀取階段的記憶體耗用。

## Reply

### Lead 派工前確認（2027-01-01 09:20）

1. 標記跳脫照 REQ-314 PM 節（只跳脫 `system-reminder` 與 `command-*`）；PM 裁決優先於先前的「照 CC」。
2. 超限報錯，確認。
3. 選單不在本單（移 SA-356），照正文做；需 PM 追認，已通知。
4. `system/init` 的 `slash_commands` 本單只列 MCP prompt；照 CC 列全部另立單，請 PM 登錄。
5. MCP stdio 單行上限屬 D-403，本單不處理。

技術面已無待確認事項，可派；swe 名額空出後由 triage 排入。

### Lead 定案（2027-01-01）

1. 標記跳脫：照本單。REQ-314 PM 表格核准了比 CC 嚴的跳脫；「其餘照 CC」不含這一項。
2. 超過上限：報錯、不呼叫模型。使用者執行的是完整指示，只送摘錄可能讓模型照殘缺的指示做事。錯誤訊息寫出實際大小、上限與 `MAX_MCP_OUTPUT_TOKENS`。請 pm 核准。
3. `/` 選單顯示移到 SA-356：請 pm 核准。
4. `system/init` 的 `slash_commands` 本單只列 MCP prompt，列出全部另立單。
5. 單行讀取大小由 D-403 處理，本單不等它；使用說明不得宣稱已限制記憶體用量。

### PM 追認（2027-01-01 09:45）

1. 追認：選單（AC-314-12、FR-314-08）移 SA-356，不在 SA-352。SA-356 Notes 已註「2027-01-01 含 REQ-314 FR-314-08 的 MCP prompt 選單顯示（自 SA-352 移入）」，SA-352 不列選單，驗收僅 AC-314-06～15（不含 08）。與 SA-351 互不依賴。
2. 登錄新單：「system/init 的 `slash_commands` 照 Claude Code 列全部」已登為 **SA-447**（stream-json `system/init` 的 `slash_commands` 列出全部命令（SA-352 只列 MCP prompt）），Pending \| Low \| lead，2027-01-01 PM 依 lead 提議登錄（本單）。SA-352 `system/init`（`default.rs` 約 462）本單只列 MCP prompt，不另改。

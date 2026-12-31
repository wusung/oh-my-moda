# REQ-309：hook 事件第一批（輸入、工具結果、會話、核准、子代理、壓縮）

**狀態：** PM 已採用（2026-12-23；OQ-1、OQ-2 已裁決，「ommd 自訂」項目全部核准）。**任務：** SA-346。
**相關：** REQ-004（決策輸出、`additionalContext`、逾時）、REQ-145（`onFailure`）、REQ-305（HTTP hook）、REQ-288（prompt hook）、REQ-167（managed 限制）、REQ-293（資料夾信任）、REQ-051（safe mode）、REQ-021（`--bare`）、REQ-308（排隊訊息）、REQ-300（並行工具）、REQ-129（心跳）。

# 功能描述
讓從 Claude Code 搬來的 hook 在 ommd 也會執行：檢查使用者輸入、檢查或改寫工具結果、代為核准、在會話開始時補充資訊、在會話結束時清理，以及控制子代理結束與對話壓縮。

# 現況（ommd）
- 只有 `PreToolUse`、`Stop`、`Interrupt` 有觸發點。本 REQ 的 8 個事件設定後不執行（實跑，D-196 盤點）。警告由 D-201 處理。
- matcher 一律當成正規表示式，不限整個名稱（`hook.rs` 的 `matcher_matches`）。`Edit` 也會符合 `NotebookEdit`，`Edit, Write` 兩者都不符合。
- 同一事件的 hook 依序執行。
- 自動壓縮不呼叫模型：`autocompact.rs` 以一行說明取代較舊的訊息。畫面與說明多處提到 `/compact`，但讀碼找不到這個指令的處理程式。
- hook 輸入只有 `session_id`、`cwd`、`scratchpad_dir`、`hook_event_name` 與工具欄位。
- **2026-12-31 更新（上面四點為初版狀態，部分已過時）：** main 已有 `SessionStart`、`PermissionRequest`、`PreCompact` 的觸發點；`SessionEnd` 在分支 `SA-346-swe-20262788`（`42e6956b3`），尚未合入。與本文條文的差距：
  - `PermissionRequest`：`--permission-prompts none`、`auto` 模式、`denyInsteadOfPrompting` 時 ommd 不呼叫 hook（`oh-my-moda/crates/oh-my-moda-agent/src/loop_/permission_request.rs:61-69`），不符 FR-309-13（程式缺口）。設定檔 fail-closed、遠端控制核准時也不觸發（同處，CC 對應情況未查）。
  - `PermissionRequest`：較後**設定**的 `allow` 整個取代較前的決策（`oh-my-moda/crates/oh-my-moda-hooks/src/hook/permission_request.rs:142`），不符 FR-309-13 的「最先完成」（程式缺口）。
  - `SessionStart`：`compact` 來源、`sessionTitle`、`initialUserMessage`、`CLAUDE_ENV_FILE` 尚未支援（`docs/notes/swe/SA-346.md`）。
  - `SessionEnd`（分支）：SIGTERM、SIGHUP 時不執行；沒有 `logout` 原因與 `prompt_id`。

# Claude Code 行為（2.1.357，2026-12-23）
**文件：** https://code.claude.com/docs/en/hooks 。**實測：** 隔離 HOME、本機 stub、假金鑰、command hook；`-p` 約 200 例，互動 19 例。標「文件」者沒有實測。

## 觸發時機與輸入
共通欄位：`session_id`、`transcript_path`、`cwd`、`hook_event_name`，加上「其他共通欄位」欄所列。

| 事件 | 觸發 | matcher 對象 | 其他共通欄位 | 事件欄位 |
|---|---|---|---|---|
| `SessionStart` | 啟動、恢復、`/clear`、壓縮後、分支 | `source`：`startup`、`resume`、`clear`、`compact`、`fork` | 無（壓縮後有 `prompt_id`） | `source`；`model`（`-p` 啟動時沒有，互動啟動與壓縮後有）；`session_title`（有命名時）；`resume`、`fork` 另有四個成本欄位 |
| `UserPromptSubmit` | 使用者訊息送出後、模型請求前；背景子代理回報時也觸發 | 不支援，設了也忽略 | `prompt_id`、`permission_mode` | `prompt`（技能與自訂命令為輸入的原文 `/foo bar`）、`session_title`、`attachments`（文件） |
| `PermissionRequest` | 即將詢問，或 `-p` 因無人回答而即將拒絕 | 工具名稱 | `prompt_id`、`permission_mode`、`effort`、`model`、`context_window` | `tool_name`、`tool_input`、`permission_suggestions`；沒有 `tool_use_id` |
| `PostToolUse` | 工具成功後 | 工具名稱 | 同上 | `tool_name`、`tool_input`、`tool_response`、`tool_use_id`、`duration_ms` |
| `PostToolUseFailure` | 工具開始執行後失敗 | 工具名稱 | 同上 | `tool_name`、`tool_input`、`tool_use_id`、`error`、`is_interrupt`、`duration_ms` |
| `SubagentStop` | 子代理完成回答；壓縮等內部代理也觸發，`agent_type` 為空字串 | `agent_type` | 同上，加 `agent_id`、`agent_type` | `stop_hook_active`、`agent_transcript_path`、`last_assistant_message`、`background_tasks`、`session_crons` |
| `PreCompact` | 壓縮前 | `trigger`：`manual`、`auto` | `prompt_id` | `trigger`、`custom_instructions`（沒有時為 `null`） |
| `SessionEnd` | 會話結束 | `reason`：`clear`、`resume`、`logout`、`prompt_input_exit`、`other` | `prompt_id`（有送過訊息時） | `reason` |

- `-p` 一輪的順序：`SessionStart` → `UserPromptSubmit` → `PreToolUse` → `PostToolUse` 或 `PostToolUseFailure` → `Stop` → `SessionEnd`（`other`）。`/clear`：`SessionEnd`（`clear`，舊會話 ID）→ `SessionStart`（`clear`，新 ID）。`/compact`：`PreCompact` → `SessionStart`（`compact`）。
- 互動以 `/exit`、連按兩次 Ctrl+C 或 Ctrl+D 結束時，`reason` 都是 `prompt_input_exit`。`-p` 遇到 API 錯誤時也觸發 `SessionEnd`。
- `/compact` 不觸發 `UserPromptSubmit`。
- 工具名稱不存在、參數不合 schema：沒有任何工具事件。權限拒絕：沒有 `PostToolUse` 與 `PostToolUseFailure`。Read 不存在的檔案屬於 `PostToolUseFailure`。
- `tool_response` 為結構化物件。Bash：`stdout`、`stderr`、`interrupted`、`isImage`、`noOutputExpected`。Write：`type`、`filePath`、`content`、`structuredPatch`、`originalFile`、`userModified`。Read：`type`、`file{filePath,content,numLines,startLine,totalLines}`。
- `error` 與模型看到的失敗內容相同，Bash 的第一行為 `Exit code N`。

**matcher：** 空白、`*` 或省略時全部符合。只含英數、`_`、`-`、空白、`,`、`|` 時為完整名稱，以 `|` 或 `,` 分隔（`Ba` 不符合 Bash，`Edit, Bash` 符合）。含其他字元時為不限位置的正規表示式（`^Ba` 符合）。

## 輸出
「✗」表示輸出沒有作用。exit 0、2 以外的結束碼而 stdout 為合法 JSON 時，除 `onFailure: "block"` 外照樣採用。

| 事件 | 純文字 stdout | `additionalContext` | `decision: "block"` | exit 2 | `continue: false` | `onFailure: "block"` 且失敗 |
|---|---|---|---|---|---|---|
| `SessionStart` | 送給模型 | 送給模型 | ✗ | 只通知使用者 | ✗ | 不擋 |
| `UserPromptSubmit` | 送給模型 | 送給模型 | 不送出 | 不送出 | 不送出，`Operation stopped by hook: <stopReason>` | 不送出 |
| `PermissionRequest` | ✗ | ✗ | ✗ | 不算決策 | ✗ | 拒絕 |
| `PostToolUse` | ✗ | 接在工具結果後 | 理由接在工具結果後 | stderr 接在工具結果後 | 結束回合，優先於 exit 2 | 失敗說明接在工具結果後 |
| `PostToolUseFailure` | ✗ | 同上 | 同上 | 同上 | ✗，回合繼續 | 同上 |
| `SubagentStop` | ✗ | 子代理繼續 | 子代理繼續 | 子代理繼續 | 子代理結束，優先於 `block`；主對話繼續 | 不擋 |
| `PreCompact` | 加入摘要指示 | ✗ | 不壓縮 | 不壓縮 | ✗ | 不壓縮 |
| `SessionEnd` | ✗ | ✗ | ✗ | 只通知使用者 | ✗ | 不擋 |

- **`UserPromptSubmit`：** 擋下時沒有模型請求，訊息為 `UserPromptSubmit operation blocked by hook:`＋理由＋`Original prompt: <原文>`，`-p` 印在 stdout，結束碼 0，`is_error` 為 `false`。`suppressOriginalPrompt: true` 時不顯示原文；因 `onFailure` 擋下時也沒有原文。被擋下的內容不會出現在後續請求。技能被擋下時，內嵌命令不執行。多個 hook 中任一個 `block` 就擋下，該次的 `additionalContext` 不送出。JSON 前有其他文字的 `block` 不生效，整段會當成純文字送給模型。逾時時放行並捨棄輸出。檢查期間按 Esc：不送出，文字回到輸入列。
- **`SessionStart`：** 互動模式先顯示畫面，訊息等 hook 完成才送出。`initialUserMessage` 在 `-p` 先成為第一則訊息，使用者的訊息成為下一回合。寫入 `$CLAUDE_ENV_FILE` 的 `export` 對之後的 Bash 生效。
- **`PostToolUse` 的 `updatedToolOutput`：** 結構符合該工具時取代模型看到的結果，可與 `block`、`additionalContext` 並用。字串、缺少欄位、`null` 時沒有任何提示，**模型仍看到原始結果**。`updatedMCPToolOutput` 對內建工具無效。兩個 hook 都改寫時，後完成者生效。`PostToolUseFailure` 不支援改寫。
- **`SubagentStop`：** 判定與上限（8 次）同 `Stop`。前景與背景子代理都適用。
- **`PreCompact`：** 擋下時顯示 `Compaction blocked by PreCompact hook: [<命令>]: <理由>`。純文字超過 10,000 字元時截斷並註明。自動壓縮被擋下時，對話不壓縮而繼續；若是為了處理 API 的上下文超限錯誤，該請求失敗（文件）。
- **`SessionEnd`：** 逾時的 hook 在 1.5 秒後終止。個別 `timeout` 或 `CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS` 可延長。兩個各 1.2 秒的 hook 並行，都能完成。

**`PermissionRequest` 的決策：** `hookSpecificOutput.decision`。

| 情境 | 結果 |
|---|---|
| `behavior: "allow"`；同上加 exit 1 或 exit 2 | 執行，包含命中 ask 規則與寫入受保護路徑（`.git/hooks`） |
| `behavior: "deny"`，有或沒有 `message` | 拒絕，工具結果為 `message` 或 `Permission denied by hook` |
| `deny`＋`interrupt: true` | 結束回合；`-p` 結束碼 1 |
| `allow`＋`updatedInput` | 以改寫後的參數執行；改寫後命中 deny 規則時拒絕，命中 ask 規則時 `-p` 拒絕；不合 schema 時拒絕並說明 |
| 兩個 `allow`：先完成者改寫、後完成者不改寫；對調延遲再跑一次（設定順序不變） | 前者執行改寫後的參數；後者執行原始參數 |
| `auto` 模式＋ask 規則＋`allow`（對照：拿掉 ask 規則） | hook 觸發並核准（對照：hook 不觸發） |
| `allow`＋`updatedPermissions` 的 `addRules` | 立即生效；`session` 不寫檔，`localSettings` 寫入 `.claude/settings.local.json` |
| `allow`＋`setMode: bypassPermissions`，啟動時沒有開放該模式 | 模式不變 |
| `"ALLOW"`、頂層 `decision`、`permissionDecision`、沒有 `hookEventName`、JSON 前有文字 | 沒有決策 |
| 命中 deny 規則；`dontAsk`；`-p` 中由 PreToolUse 的 `ask` 造成的拒絕 | 不執行這個 hook |
| 兩個 hook，一個 `allow`、一個 `deny` | **先完成者生效**，結果隨執行時間改變 |
| 互動模式 | 詢問畫面與 hook 同時進行，先決定者生效；hook 決定後畫面關閉，並標示 `Allowed by PermissionRequest hook` 或 `Denied by …`；使用者先答是，之後的 `deny` 無效 |

未證實：`auto`、`plan` 模式（stub 環境無法使用分類器）、關鍵路徑刪除（不以 `allow` 實測，避免執行刪除）。

# 功能需求（FR）
## 共通
- **FR-309-01 事件登記：** 每個事件一個檔案，登記在顯式清單，清單記錄事件名稱、matcher 對象、可用的輸出欄位、預設逾時與 `onFailure` 的效果。支援後同步從 D-201 的警告清單移除，並更新 `docs/usage.md`。
- **FR-309-02 matcher：** 依上節的 CC 規則，所有事件共用，包含既有的 `PreToolUse`。不支援 matcher 的事件忽略該欄位。
  - 改變 `PreToolUse` 會讓原本靠部分比對而觸發的 hook 不再觸發。這類 matcher 在啟動時若不符合任何已知工具名稱，警告一次並說明須寫完整名稱或正規表示式（ommd 自訂）。須寫入 changelog。
  - 完整名稱正確、但不再涵蓋相似名稱的 matcher（`Edit` 不再符合 `NotebookEdit`）不警告，因為這是 CC 的正常寫法；changelog 與 `docs/usage.md` 須以這個例子說明，把關 hook 應寫 `Write|Edit|NotebookEdit`（PM 裁決）。
- **FR-309-03 執行：** 同一事件符合的 hook 並行執行，全部完成才合併；`PermissionRequest` 見 FR-309-13。結果依設定順序合併，不受完成順序影響（ommd 自訂，與 FR-004-10 一致）。每個事件的 hook 彼此獨立，一個失敗不影響其他。
- **FR-309-04 輸入：** 欄位名稱與型別照 CC。工具名稱與 `tool_input` 沿用 PreToolUse 的轉換（D-183）。尚無法提供的選用欄位省略，不填假值。實作時至少提供上表的事件欄位與 `session_id`、`transcript_path`、`cwd`、`permission_mode`、`prompt_id`；子代理內的事件加 `agent_id`、`agent_type`。輸入不得含金鑰與請求標頭。
- **FR-309-05 輸出：** JSON 的判定依 REQ-004 FR-004-11、13：整個 stdout 為一個 JSON 物件，前後只能有空白。`additionalContext` 與純文字的轉義、10,000 字元上限、保存與重放依 FR-004-13。`PreToolUse` 的 `deny` 寬鬆解析（REQ-004 OQ-1）不擴及新事件。`block`（`PermissionRequest` 為 `decision`）因前後有文字而未採用時，每個 hook 每個會話警告一次（ommd 自訂，同 REQ-004 OQ-2）。
- **FR-309-06 `systemMessage`、`continue`、`stopReason`：** 效果依上表。`systemMessage` 顯示給使用者，`PreCompact`、`SessionEnd` 捨棄。`PreToolUse` 回 `continue: false` 時照 CC：該次工具仍依決策處理，之後結束回合。
- **FR-309-07 類型：** command 與 HTTP hook 都適用；`SessionStart` 只接受 command，其他類型不執行並說明（MCP 類型支援後加入）。prompt hook 依 REQ-288 的事件清單，隨 SA-306 處理。
- **FR-309-08 逾時：** 依 FR-004-06 的表：`UserPromptSubmit` 30 秒；`SessionEnd` 1.5 秒；其餘 600 秒。逾時即終止 hook 及其子程序，並捨棄輸出。

## 使用者輸入：`UserPromptSubmit`
- **FR-309-09 觸發：** 每則送給模型的使用者訊息觸發一次，在展開技能、執行內嵌命令與送出請求之前。
  - 工作中排隊的 `/技能`、`/goal` 在取出時才觸發（D5）；一般訊息仍在排入時觸發。送出時不再觸發；從排隊取回修改後再送，視為新的一則。
  - 本機處理的內建指令（`/clear`、`/exit` 等）、會話重播與 `--resume` 的歷史訊息不觸發。
  - 背景子代理回報、排程觸發等由系統送入主對話的訊息，在 ommd 有對應功能時同樣觸發。
- **FR-309-10 結果：** 照上節。擋下時不送請求，原文不得出現在後續請求，但仍可能留在本機紀錄。互動模式顯示理由，等待期間可按 Esc 取消並取回文字。`-p` 的輸出與結束碼照 CC。`sessionTitle` 設定會話名稱：去掉前後空白後為空時視為未設定；上限 300 個字元（crates/oh-my-moda-agent/src/loop_/prompt_hook.rs:19 的 `MAX_TITLE`），超過時忽略並警告；訊息被擋下時不改名。
  - `stream-json` 依 REQ-129 FR-129-09，先輸出 `init` 再執行這個 hook。

## 工具結果：`PostToolUse`、`PostToolUseFailure`
- **FR-309-11 觸發與結果：** 照上節的時機與輸出。所有工具都適用，含 MCP、技能與子代理內的呼叫。並行呼叫各自觸發，內容對應自己的工具結果。`tool_response` 使用 CC 的結構；ommd 自有、CC 沒有的工具，以實際結果物件提供。
  - 使用者中斷工具時不觸發。
- **FR-309-12 `updatedToolOutput`：** 結構符合時取代模型看到的結果，並套用 REQ-294 的長度上限。內建工具依 CC 的結構驗證；MCP 工具接受字串或內容區塊陣列，`updatedMCPToolOutput` 只適用 MCP 工具。
  - 結構不符時照 CC 交出原始結果，並且每次都警告使用者，指出 hook 與不符的欄位，不印出內容（OQ-1 裁決）。`docs/usage.md` 須註明：遮蔽敏感內容時，結構不符會讓模型看到原始結果。
  - 多個 hook 都改寫時，採用設定順序的最後一個。
  - 改寫只影響模型看到的內容，不改變已發生的動作。文件須註明不能用它阻止工具執行。

## 核准：`PermissionRequest`
- **FR-309-13 觸發與合併：** 權限判定結果為「詢問」時觸發，包含 `-p` 因無人回答而即將拒絕的情況。
  - `--permission-prompts none` 與 `permissions.denyInsteadOfPrompting`：hook 照常執行並可核准；沒有 hook 核准才拒絕。實測 CC 2.1.357：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-rulings/out/ppnone_allow.txt`、`ppnone_nohook.txt`、`denyinstead.txt`。
  - `auto` 模式：有詢問時（例：命中 ask 規則）照常觸發，`allow` 可核准，併用 `--permission-prompts none` 時相同；沒有詢問就不觸發。實測：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-rulings/out/auto_ask.txt`、`auto_ask_nohook.txt`、`auto_ask_ppnone.txt`、`auto_noask.txt`。分類器擋下的呼叫未實測。
  - 一律詢問類的損失不可由 hook 核准（不變）。
  - 不觸發：已被 deny 規則、REQ-248、工作目錄圍欄或沙箱拒絕；`dontAsk`；`-p` 中由 PreToolUse 的 `ask` 造成的詢問。
  - 與詢問畫面、`--permission-prompt-tool` 同時進行，先決定者生效。使用者已回答時，之後的 hook 結果無效。
  - 多個 hook 時等全部完成，`deny` 優先於 `allow`（**ommd 自訂**，見 OQ-2）；某個 hook 已回 `deny` 時可立即拒絕。
  - 多個 `allow`：採**最先完成**的那一個，含它的 `updatedInput`；它沒有 `updatedInput` 時用原始輸入，較晚完成者的改寫不採用。與設定順序無關。實測 CC 2.1.357：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-rulings/out/multi_*.txt`。
- **FR-309-14 `allow` 的界線：** `allow` 等同使用者對這一次呼叫答「是」，可核准 ask 規則與受保護路徑（照 CC）。以下不得由 hook 核准：
  - 關鍵路徑刪除（REQ-289 f）。依 PreToolUse 的規定處理，仍須由使用者回答；`-p` 拒絕。
  - 一律詢問類的呼叫與損失（例：MCP 事件訂閱、進入 worktree 的損失確認）。`allow` 不算決策並警告，`deny` 照樣生效（ommd 自訂，安全；`loop_/permission_request.rs:53`）。
  - 設定檔解析失敗時的 fail-closed（REQ-153 FR-153-12）。
  - `updatedInput` 改寫後的參數須重新判定 deny 規則、各種直接拒絕、ask 規則、受保護路徑與關鍵路徑。命中 ask 規則或關鍵路徑時仍須由使用者回答，`-p` 拒絕。不合 schema 時拒絕。
- **FR-309-15 `updatedPermissions`：** 只在 `allow` 時採用。支援 `addRules`、`replaceRules`、`removeRules`、`setMode`、`addDirectories`、`removeDirectories`，`destination` 為 `session`、`localSettings`、`projectSettings`、`userSettings`。
  - 不得修改 managed 設定。`allowManagedPermissionRulesOnly` 等 managed 限制開啟時，不受該限制允許的規則不生效也不寫檔。
  - `setMode` 為 `bypassPermissions` 時，只有啟動時已開放該模式才生效，且不得寫成預設模式；REQ-173 的閘門照常適用。
  - 任一項目格式錯誤時，整組 `updatedPermissions` 不套用，並警告；該次 `allow` 仍有效。
- **FR-309-16 顯示與記錄：** 由 hook 決定時，畫面標示核准或拒絕來自 hook，權限變更寫入 debug log。`message` 依 REQ-307 的規則顯示，不得偽造畫面。`interrupt: true` 結束回合，`-p` 結束碼為 1。

## 會話：`SessionStart`、`SessionEnd`
- **FR-309-17 `SessionStart`：** 觸發與 `source` 照上節。ommd 的 `/reset`、`/new` 視為 `clear`；`/teleport` 切換會話視為 `resume`。
  - 純文字與 `additionalContext` 放在第一則訊息之前。一次執行的全部內容寫成一筆紀錄；送給模型時只送最後一筆。恢復會話時重新執行，不重送舊內容。
  - `-p` 在第一回合之前執行。互動模式在背景執行，第一則訊息等它完成才送出。
  - exit 2、失敗與逾時的原因只在互動模式顯示，`-p` 不顯示，會話照常（pm／lead 採用）。
  - 支援 `sessionTitle`、`initialUserMessage`（只限 `-p`）與 `$CLAUDE_ENV_FILE`。環境檔位於會話目錄、權限 0600，每次 Bash 執行前載入，只影響該會話。變數名稱沿用 CC，以相容既有腳本。
  - `watchPaths`、`reloadSkills` 這一批不支援；hook 回傳時警告一次。
  - 互動模式不阻擋畫面，訊息等 hook 完成後才送出，可按 Esc 取回。
- **FR-309-18 `SessionEnd`：** 每次會話結束恰好觸發一次，包含 `/clear`、`/resume` 切換、`/exit`、Ctrl+C 或 Ctrl+D 結束、`-p` 完成與失敗。`reason` 照上表。
  - 不得延後結束超過總預算。預設 1.5 秒；設定檔中 hook 的 `timeout` 可把預算提高到其中最大值，上限 60 秒；沒有 `timeout` 的 hook 仍是預設值。
  - 外掛的 hook 照常執行，但其 `timeout` 不提高預算。
  - `CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS` 直接取代預算，不受 60 秒上限；沒有 `timeout` 的 hook 以它為逾時。（以上依 https://code.claude.com/docs/en/hooks 的 SessionEnd 一節，2026-12-31 讀取；「不受 60 秒上限」文件只寫 override，明文為 lead 裁決。）
  - 輸出不採用（含 `systemMessage`）。
  - SIGKILL 時不觸發。SIGTERM 與 SIGHUP 時盡力執行，總額相同（ommd 自訂，CC 沒有說明）。
  - 失敗訊息寫到 stderr，不改變結束碼。

## 子代理與壓縮：`SubagentStop`、`PreCompact`
- **FR-309-19 `SubagentStop`：** 判定與 `Stop` 共用（REQ-004 FR-004-11～13），只影響該子代理。內部代理沒有類型時 `agent_type` 為空字串。子代理因錯誤或中斷結束時不觸發。
- **FR-309-20 `PreCompact`：** `block`、exit 2 時不壓縮。
  - 自動壓縮被擋下時，保留完整歷史繼續，同一會話每次達到門檻都重新詢問 hook。被擋下的次數不計入「反覆壓縮」判斷（REQ-310 FR-310-09）。CC 的行為未查到。
  - 同一回合內相同的擋下或失敗訊息只顯示一次。CC 的行為未查到。
  - 純文字加入摘要指示。JSON 物件不加入（CC 會把沒有決策的 JSON 原文加入，屬 ommd 自訂的差異）。
  - 加入摘要指示與 `manual` 觸發已在 main（`agent/compact_entry.rs:35`、`loop_/pre_compact_hook.rs:10`）。

## 與既有限制的關係
- **FR-309-21：** 下列規則適用於所有事件，新事件不得自行判斷：

| 項目 | 規則 |
|---|---|
| REQ-167 `allowManagedHooksOnly`、`disableAllHooks` | 只執行 managed 與強制啟用外掛的 hook，被擋下的只寫 debug log |
| REQ-293 資料夾信任 | 互動模式在信任前不執行任何 hook，`SessionStart` 等信任後才觸發；使用者拒絕信任時不觸發 `SessionEnd`。`-p` 照常執行 |
| REQ-051 safe mode、REQ-021 `--bare` | 使用者、專案與外掛的 hook 不執行，managed 的照常 |
| REQ-145 `onFailure` | 效果照上節的表。`SubagentStop` 與 `Stop` 相同，無效。`SessionStart`、`SessionEnd` 無法擋下，設了 `"block"` 只改變錯誤訊息 |
| REQ-129 心跳 | `SessionStart`、`SessionEnd` 與子代理內的事件不送 |

# 非功能需求（NFR）
- NFR-309-01：事件沒有設定 hook 時，不得建立子程序，也不得為組成輸入而額外讀檔。
- NFR-309-02：本文列出的警告與錯誤不得印出使用者訊息、工具結果或 hook 的輸入內容。

# 驗收條件（AC）
除非註明，以 stub 模型、`-p`、command hook 執行，並以標記檔與 stub 收到的請求判定。

- **AC-309-01（FR-309-02，`PreToolUse` 與 `PostToolUse` 各一次）：** 呼叫 Bash，matcher 為 `Ba`、`Edit|Write` → 不觸發；`Bash`、`^Ba`、`Edit, Bash`、`*`、空字串 → 觸發。
- **AC-309-02（FR-309-04）：** 8 個事件各記錄輸入 → 含上表的事件欄位，型別相同；`Stop` 之後的事件，`transcript_path` 指向存在的檔案；內容不含金鑰。
- **AC-309-03（順序）：** 一輪含一個成功與一個失敗的 Bash → 事件順序與「觸發時機與輸入」一節相同，每個事件次數正確。
- **AC-309-04（`UserPromptSubmit`）：**

  | 輸出 | 預期 |
  |---|---|
  | 純文字；`additionalContext` | 請求含該文字 |
  | `block`（exit 0、exit 1）；exit 2；`continue: false` | 0 個請求，stdout 有理由，結束碼 0 |
  | `block`＋`suppressOriginalPrompt` | stdout 沒有原文 |
  | 兩個 hook，一個 `additionalContext`、一個 `block` | 0 個請求 |
  | JSON 前有文字的 `block`；欄位型別錯誤；exit 1；`timeout: 1` 而 `sleep 4` | 1 個請求；第一項有警告 |
  | 語法錯誤的 JSON | 1 個請求（視為純文字，照送） |
| 後三項加 `onFailure: "block"` | 0 個請求 |

  被擋下後以 `-c` 繼續 → 請求不含被擋下的原文。技能含內嵌命令而被擋下 → 內嵌命令沒有執行。
- **AC-309-05（`UserPromptSubmit`，互動）：** 擋下 → 顯示理由，之後可繼續輸入。hook 執行 4 秒，期間按 Esc → 沒有請求，文字回到輸入列。工作中排入兩則一般訊息 → 各觸發一次，在排入時觸發；工作中排入的 `/技能`、`/goal` → 取出時才觸發（D5）。
- **AC-309-06（`PostToolUse`）：** `echo ORIG`：`additionalContext`、`block`、exit 2、`onFailure: "block"` 加 exit 1 → 下一次請求在工具結果後有對應內容，且保留 `ORIG`；`continue: false`、同上加 exit 2 → 沒有下一次請求；純文字 → 沒有送出。命令被權限拒絕、工具不存在 → 不觸發。
- **AC-309-07（`updatedToolOutput`）：** Bash 完整結構、Read 完整結構、MCP 字串 → 模型只看到新內容。字串、缺少欄位、`null` 用於 Bash → 模型看到原始結果，每次都有警告，警告不含工具結果。兩個 hook 改寫，先設定者延遲 1 秒 → 採用後設定者。
- **AC-309-08（`PostToolUseFailure`）：** `exit 3` → `error` 第一行為 `Exit code 3`；`additionalContext`、`block`、exit 2 都送達；`continue: false` → 回合繼續。Read 不存在的檔案 → 觸發。
- **AC-309-09（`PermissionRequest`，default 模式，`python3 s.py m1`）：**

  | 情境 | 預期 |
  |---|---|
  | `allow`；同上加 ask 規則；寫入 `.git/hooks/p` | 執行 |
  | `deny` | 未執行，結果為 `message` |
  | `deny`＋`interrupt` | 沒有下一次請求，結束碼 1 |
  | `allow`＋deny 規則；`dontAsk`；PreToolUse 回 `ask` | hook 沒有執行，命令未執行 |
  | `allow`＋改寫為 `m2` | 只執行 `m2` |
  | 同上，deny 或 ask 規則只命中 `m2`；`command` 為數字 | 未執行 |
  | exit 2 且沒有輸出決策；`"ALLOW"`；頂層 `approve`；JSON 前有文字的 `allow` | 未執行 |
  | exit 1＋`allow`＋`onFailure: "block"`；逾時＋`onFailure: "block"` | 未執行 |
  | `allow` 與 `deny` 各一個，兩種設定順序，各讓其中一個延遲 1 秒 | 都未執行 |
  | 設定檔損毀（fail-closed），hook 在有效檔案 | 未執行 |
  | 一律詢問類呼叫＋`allow`（對照：同一 hook 對一般呼叫） | 未執行並警告（對照執行） |
  | `--permission-prompts none`＋`allow`（對照：不加 hook） | 執行（對照：拒絕、未執行） |
  | 兩個 `allow` 依序改寫為 `m2`、`m3` | 只執行 `m3` |

  關鍵路徑只以單元測試驗證：hook 回 `allow` 後判定仍為「須由使用者回答」，不執行刪除命令。
- **AC-309-10（`updatedPermissions`）：** `addRules` 至 `session` → 同會話第二個相符命令不再觸發，沒有寫檔；至 `localSettings` → 寫入 `.claude/settings.local.json`，既有內容保留。`setMode: bypassPermissions` 而啟動時沒有開放 → 第二個命令仍觸發。managed 設 `allowManagedPermissionRulesOnly` → 規則不生效也不寫檔。
- **AC-309-11（`PermissionRequest`，互動）：** hook 延遲 3 秒回 `allow` → 先出現詢問畫面，之後關閉並標示由 hook 核准，命令執行。hook 延遲 4 秒回 `deny`，使用者先答是 → 執行一次。
- **AC-309-12（`SessionStart`）：** 純文字、`additionalContext`（exit 0、exit 1）→ 第一次請求含內容；exit 2、`block`、`continue: false`、逾時 → 會話照常。matcher `resume` → 啟動時不觸發，`-c` 時觸發。`$CLAUDE_ENV_FILE` 寫入 `export ZZV=hello` → Bash `echo $ZZV` 得到 `hello`，另一個會話得不到。`initialUserMessage` → 第一次請求為該訊息，第二次為使用者訊息。 `-c` 恢復兩次 → 請求只含最後一次執行的內容。exit 2：互動模式有通知，`-p` 沒有。
- **AC-309-13（`SessionEnd`）：** `-p` 成功與 API 錯誤 → 各觸發一次，`other`。互動 `/clear` → `clear`，接著以新會話 ID 觸發 `SessionStart`（`clear`）；`/exit`、兩次 Ctrl+C → `prompt_input_exit`。`sleep 3` → 約 1.5 秒後終止，stderr 有訊息，結束碼不變；加 `timeout: 5` 或環境變數 5000 → 完成。 `timeout: 90` 配 `sleep 70` → 60 秒終止；環境變數 90000 → 完成。只有外掛 hook 設 `timeout: 5` 配 `sleep 3` → 外掛 hook 有執行，約 1.5 秒終止。
- **AC-309-14（`SubagentStop`）：** 第一次回 `block`、`additionalContext`、exit 2 → 子代理多一次請求；`continue: false`＋`block` → 沒有多的請求，主對話繼續；每次都 `block` → 子代理 9 次請求後結束。matcher 為其他類型 → 不觸發。
- **AC-309-15（`PreCompact`）：** 自動壓縮門檻設低，`block`、exit 2、`onFailure: "block"` 加 exit 1 → 請求保留完整歷史並顯示理由；沒有決策 → 照常壓縮；matcher `manual` → 不觸發。`/compact` 支援後補 `manual` 與加入指示的案例。 同一回合連續 4 次達門檻且每次都擋下 → 不出現 thrashing 訊息（對照：沒有 hook 時出現），擋下訊息只顯示一次。
- **AC-309-16（FR-309-21，每個已支援的事件）：** `allowManagedHooksOnly`、`--safe-mode`、`--bare` → 使用者 hook 不執行，managed 的執行。互動模式未信任資料夾，停在對話框 5 秒 → 沒有任何 hook 執行。
- **AC-309-17（HTTP）：** `UserPromptSubmit` 的 `block`、`PostToolUse` 的 `additionalContext`、`PermissionRequest` 的 `allow` 與 `deny` 以 HTTP hook 重做，結果相同。`SessionStart` 設 HTTP hook → 沒有送出請求，有說明。

# 分批建議
每批都能單獨合入。事件在該批合入時才從 D-201 的警告清單移除，所以未完成的事件仍有警告。

| 批次 | 內容 | 前置 | 理由 |
|---|---|---|---|
| 1 | 共通部分（FR-309-01～08）＋`PostToolUse`、`PostToolUseFailure`，已合入（1a PR #1013、1b PR #1025、1c PR #1034） | D-196、D-202 | 與 `PreToolUse` 同一條執行路徑，用來建立共通部分 |
| 2 | `UserPromptSubmit`，已合入（PR #1052） | 批次 1；與 D-198、D-199 同改輸入流程，建議排在其後 | 常用於把關 |
| 3 | `PermissionRequest` | 批次 1 | 涉及權限，單獨審查；`updatedPermissions` 可再拆一張 |
| 4 | `SessionStart`、`SessionEnd` | 批次 1 | 都接在會話切換的唯一路徑（`session_switch.rs`） |
| 5 | `SubagentStop` | 批次 1、D-202 | 沿用 `Stop` 的判定 |
| 6 | `PreCompact`（只含自動壓縮的擋下） | 批次 1 | 其餘等 `/compact` 與模型摘要 |

批次 2～6 彼此沒有相依，可並行。若 v0.11.0 只能放一部分，建議先做批次 1、2，再做批次 3；都不擋版本。

# 其他事件
| 優先序 | 事件 | 說明 |
|---|---|---|
| 已有任務 | `Notification`（SA-185）、`PreModelSwitch`、`PostModelSwitch`（SA-150）、`PreSkillShellCommand`（SA-122）、`WorktreeCreate`、`WorktreeRemove`（REQ-306） | 不在此重複 |
| 第二批（SA-413，條文見下節） | `SubagentStart`、`StopFailure`、`PostToolBatch`、`PermissionDenied`、`UserPromptExpansion` | 觸發點與第一批相鄰，成本低 |
| 低 | `InstructionsLoaded`、`ConfigChange`、`CwdChanged`、`FileChanged`、`PostCompact`、`Setup`、`MessageDisplay` | 用途較窄；`FileChanged` 需要監看檔案，`PostCompact` 等模型摘要 |
| 等對應功能 | `TaskCreated`、`TaskCompleted`、`TeammateIdle`、`DirectoryAdded`、`Elicitation`、`ElicitationResult` | ommd 目前沒有對應功能或不支援 |

# 第二批事件（SA-413）

本節適用第一批的共通規則（FR-309 共通節）。來源：https://code.claude.com/docs/en/hooks ；CC 2.1.358 `-p` 實測 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-413/out/cc.txt`、`cc-denied.txt`。ommd 現況：五個事件名稱列在 `config/src/settings/hook_events.rs`，沒有觸發點（讀碼）。

| 事件 | 觸發時機 | matcher | 共通欄位以外的輸入 | 可做的事 |
|---|---|---|---|---|
| `SubagentStart` | 子代理啟動、恢復（teammate 每處理一則新訊息也算） | 代理類型 | `agent_id`、`agent_type` | 只能加上下文；不能阻擋 |
| `StopFailure` | 回合因 API 錯誤結束（取代 `Stop`） | 錯誤類型 | `error`、`error_details`（有才帶）、`last_assistant_message` | 無；輸出與結束碼忽略（`terminalSequence` 除外） |
| `PostToolBatch` | 一批工具呼叫全部有結果後、下一個模型請求前，一批一次 | 無 | `tool_calls[]`：`tool_name`、`tool_input`、`tool_use_id`、`tool_response` | 加上下文；停止代理迴圈 |
| `PermissionDenied` | auto 模式拒絕工具呼叫（含分類器沒有判定） | 工具名稱 | `tool_name`、`tool_input`、`tool_use_id`、`reason`；MCP 另有 `mcp_server` | `retry: true` 告訴模型可再試；不撤銷拒絕 |
| `UserPromptExpansion` | 使用者輸入的命令展開成提示、送模型前（在 `UserPromptSubmit` 之後） | 命令名稱 | `expansion_type`（`slash_command`／`mcp_prompt`）、`command_name`、`command_args`、`command_source`、`prompt` | 阻擋展開；加上下文 |

## 功能需求

- **FR-309-22 `SubagentStart`：** 每次啟動或恢復子代理觸發一次。`hookSpecificOutput.additionalContext` 加在子代理第一個提示之前；同一子代理再次觸發時，上下文裡已有同一份就不重複加入。結束碼 2 只把 stderr 顯示給使用者，子代理照常啟動。
- **FR-309-23 `StopFailure`：** API 錯誤結束回合時觸發，不觸發 `Stop`。涵蓋 HTTP 錯誤、非 HTTP 錯誤（連線被拒、未回應即斷線、請求逾時）、串流中途錯誤（SSE `error` 事件、沒有事件即斷線、部分輸出後斷線或停滯，含保留部分輸出者）與子代理的 API 錯誤。子代理失敗時輸入帶 `agent_id`、`agent_type`，該子代理不觸發 `SubagentStop`，主回合照常觸發 `Stop`。`last_assistant_message` 是畫面顯示的錯誤文字，不含部分輸出。`error` 對應：429 → `rate_limit`、529 與其他伺服器錯誤、非 HTTP 錯誤、部分輸出後中斷 → `server_error`、401 → `authentication_failed`、模型不存在 → `model_not_found`、SSE `error` 事件（`overloaded_error` 實測）與沒有事件即斷線 → `unknown`；其他依官方清單（`billing_error`、`invalid_request`、`max_output_tokens` 等），判定不出用 `unknown`（實測 400 回 `unknown`）。結束碼與輸出不影響結果。`-p` 主回合失敗時須等 hook 執行完（受 hook 逾時限制）才結束行程（PM 重裁，不比照 CC 的遺漏）。
- **FR-309-24 `PostToolBatch`：** 在該批所有 `PostToolUse`／`PostToolUseFailure` 之後觸發一次；被拒絕的呼叫也列入，`tool_response` 是拒絕訊息。`tool_response` 是模型收到的 `tool_result` 內容（字串或區塊陣列），與 `PostToolUse` 的結構化物件不同。`additionalContext` 只注入下一個模型請求一次。`decision:"block"`、`continue:false`、結束碼 2 → 不發下一個模型請求，訊息顯示為警告並留在對話；`-p` 結束碼 0。
- **FR-309-25 `PermissionDenied`：** 只在 auto 模式的分類器拒絕時觸發；權限詢問被使用者拒絕、`PreToolUse` 阻擋、`deny` 規則命中都不觸發。`hookSpecificOutput.retry: true` 加一則訊息告訴模型可再試；分類器沒有判定（回應無法解析、另一道安全檢查拒絕分類請求）時忽略。結束碼與 stderr 忽略。
- **FR-309-26 `UserPromptExpansion`：** 使用者直接輸入 skill、自訂命令（`slash_command`）或 MCP prompt（`mcp_prompt`）時觸發；內建命令、一般文字、模型透過 `Skill` 工具呼叫不觸發。`prompt` 是輸入原文，`command_args` 保留原空白。`decision:"block"` 或結束碼 2 → 不展開、不發模型請求，向使用者顯示 `UserPromptExpansion operation blocked by hook:`、理由與原輸入；`-p` 結束碼 0。`additionalContext` 隨展開後的提示送出。

## 驗收條件

`-p`、stub；每個事件的 hook 把 stdin 寫到紀錄檔。

- AC-309-18（FR-309-22）：啟動 `general-purpose` 子代理，hook 回 `additionalContext: MARK-CTX` → 紀錄含 `agent_id`、`agent_type`；子代理的請求含 `MARK-CTX`、主代理第一個請求不含。hook 改為 `exit 2` → 子代理仍啟動。matcher `Explore` → 不執行。
- AC-309-19（FR-309-23）：stub 分別回 429、529、401、404 → `StopFailure` 各一次且 `error` 為上列值、沒有 `Stop` 紀錄。hook `exit 2` → 結束碼與畫面和沒有 hook 時相同。對照：正常回覆 → 只有 `Stop`。
- AC-309-20（FR-309-24）：模型一次呼叫兩個 `Read` → `PostToolBatch` 一次、`tool_calls` 兩筆且 `tool_response` 是字串，順序在兩次 `PostToolUse` 之後；`additionalContext` 出現在第二個請求。
- AC-309-21（FR-309-24）：hook 回 `decision:"block"`、`continue:false`、`exit 2` 各一次 → 模型請求只有 1 次、結束碼 0。對照：無輸出 → 2 次。
- AC-309-22（FR-309-25）：auto 模式、stub 分類器拒絕 → `PermissionDenied` 含 `tool_name`、`tool_input`、`tool_use_id`、`reason`；有判定的拒絕且 hook 回 `retry:true` → 下一個請求多一則可再試的訊息；分類器回無法解析的內容 → 沒有該訊息。對照：`--disallowedTools` 命中同一呼叫 → 沒有 `PermissionDenied`。
- AC-309-23（FR-309-26）：專案命令 `mycmd`，`-p "/mycmd x  y"` → 紀錄依序為 `UserPromptSubmit`、`UserPromptExpansion`（`command_name: mycmd`、`command_args: "x  y"`）。對照：`-p go` 沒有 `UserPromptExpansion`。
- AC-309-24（FR-309-26）：hook 回 `decision:"block"` 或 `exit 2` → 模型請求 0 次、輸出含理由與原輸入、結束碼 0；回 `additionalContext` → 請求同時含展開內容與該文字。
- AC-309-32（FR-309-23，非 HTTP）：base URL 指向沒有監聽的埠、stub 收到請求後直接斷線、stub 不回應直到請求逾時，各一次 → `StopFailure` 一次、`error: server_error`、沒有 `Stop` 紀錄。對照：同一設定改為正常回覆 → 只有 `Stop`。
- AC-309-33（FR-309-23，串流中途）：stub 送出部分文字後（a）送 SSE `error` 事件 → `error: unknown`；（b）不送 `message_stop` 即斷線 → `error: server_error`。兩者各觸發 `StopFailure` 一次、沒有 `Stop`，`last_assistant_message` 不含部分文字。對照：同樣的部分文字後送完 `message_stop` → 只有 `Stop`。
- AC-309-34（FR-309-23，子代理）：子代理的請求回 500、主代理的請求正常 → 依序有 `SubagentStart`、帶同一 `agent_id` 與 `agent_type` 的 `StopFailure`、主回合的 `Stop`；沒有 `SubagentStop`。對照：子代理請求改為正常回覆 → `SubagentStart`、`SubagentStop`、`Stop`，沒有 `StopFailure`。
- AC-309-35（FR-309-23，`-p` 等待 hook）：`StopFailure` hook 先睡 3 秒再寫紀錄，`-p` 主回合收到 500 → 行程結束時紀錄已完整。

AC-309-32～35 用 ommd `-p` 執行，依賴 AC-309-35 的等待行為；AC-309-35 未過時，前三項的「沒有紀錄」不能判定為未觸發。與 CC 對照時，主回合情境用互動模式（CC `-p` 主回合可能在 hook 寫完前結束，見下方補測）。

未實測：互動模式、子代理恢復與 teammate、`mcp_prompt`、`command_source` 的其他值、分類器有判定時的 `reason` 與 `retry`。

**PM 裁決（2026-12-31，SA-413 派工）：**
1. 無人可答的分類器失敗算 `PermissionDenied`，忽略 `retry`。
2. 非 HTTP／串流 API 錯誤、子代理的 API 錯誤不觸發 `StopFailure`；串流中斷且保留部分輸出仍觸發 `Stop`。CC 未實測，sa 補測，不同再改。
3. `PostToolUse` 已回 `continue:false` 時 `PostToolBatch` 仍執行，`additionalContext` 只寫入歷史一次。
4. `command_source` 為 `user`／`project`／`plugin`／`builtin`，`command_name` 用正式名（CC 值未實測）。
5. 第二批事件中 `onFailure:"block"` 只對 `UserPromptExpansion`、`PostToolBatch` 有效。
6. `retry` 訊息用 ommd 自訂英文。

### StopFailure 補測（sa 2026-12-31，CC 2.1.358）

輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-413-sf/out/`（`cc-2.1.358.txt`、`-tui.txt`、`-tui2.txt`、`-sub2.txt`）。主回合用互動模式，子代理用 `-p`；loopback stub、`CLAUDE_CODE_MAX_RETRIES=0`，串流情境另設 `CLAUDE_CODE_DISABLE_NONSTREAMING_FALLBACK=1`（未設者標「回退」）。

**三種都觸發 `StopFailure`，都不觸發 `Stop`。與上列裁決 2 不同。**

**PM 重裁（2026-12-31，取代裁決 2）：** 照 CC。非 HTTP、串流中途（含保留部分輸出）、子代理的 API 錯誤都觸發 `StopFailure`、不觸發 `Stop`；子代理帶 `agent_id`、`agent_type`，不觸發 `SubagentStop`，主回合照常 `Stop`。`error` 依下表；`last_assistant_message` 為錯誤文字，不含部分輸出。`-p` 主回合 ommd 須等 hook 執行完才結束（不比照 CC 的遺漏）。

| 情境 | `StopFailure` | `error` |
|---|---|---|
| 對照：HTTP 500／401 | 觸發 | `server_error`／`authentication_failed` |
| 對照：成功回合 | 只有 `Stop` | — |
| 連線被拒、未回應即斷線、請求逾時 | 觸發 | `server_error` |
| SSE `error` 事件（有、無部分輸出；含回退失敗） | 觸發 | `unknown` |
| 沒有任何事件即斷線（RST） | 觸發 | `unknown` |
| 部分輸出後斷線（RST、正常關閉、停滯逾時），畫面保留部分輸出 | 觸發，**不是 `Stop`** | `server_error` |
| 子代理：HTTP 500／401、斷線、SSE `error`、部分輸出後斷線 | 觸發，帶 `agent_id`、`agent_type`；該子代理沒有 `SubagentStop`，主回合照常 `Stop` | 同上各類 |

- 輸入欄位（共通欄位以外）：`error`、`last_assistant_message`（畫面的錯誤文字，不含部分輸出）；另有 `effort`、`model`、`context_window`，沒有 `permission_mode`、`stop_hook_active`。`error_details` 在上列情境都沒有出現。
- `-p` 主回合失敗時，行程可能在 hook 寫完前結束：以 Python hook 記錄時，500 與非 HTTP／串流情境沒有紀錄、401 有；互動模式全部有。驗收這類情境不可只靠 `-p` 主回合的紀錄。
- 未實測：子代理的請求逾時與連線被拒、互動模式的子代理、背景子代理。

# 第三批事件（SA-414，含 `--maintenance`）

適用共通規則。來源：https://code.claude.com/docs/en/hooks ；CC 2.1.358 `-p` 實測 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-414/out/cc.txt`。ommd 現況：七個事件沒有觸發點；沒有 `--init`、`--init-only`、`--maintenance` 旗標（讀碼）。

| 事件 | 觸發時機 | matcher | 輸入（共通欄位以外） | 可做的事 | 前置 |
|---|---|---|---|---|---|
| `Setup` | `--init-only`，或 `-p` 搭配 `--init`／`--maintenance` | `init`、`maintenance` | `trigger` | 只能做副作用；輸出欄位丟棄 | 三個旗標 |
| `InstructionsLoaded` | 指示檔或規則檔載入上下文 | `load_reason` | `file_path`、`memory_type`、`load_reason`；另依情況 `globs`、`trigger_file_path`、`parent_file_path` | 只供觀察 | 延遲載入的兩種原因需 ommd 有對應載入 |
| `ConfigChange` | 會話中設定或 skill／命令／代理檔改變 | `user_settings`、`project_settings`、`local_settings`、`policy_settings`、`skills` | `source`、`file_path`（有才帶） | 擋下重新載入 | 檔案監看與熱重載 |
| `CwdChanged` | 主對話的 shell 命令改變目前目錄 | 無 | `old_cwd`、`new_cwd` | `watchPaths` | 無 |
| `FileChanged` | 監看中的檔案改變 | 檔名清單（`\|` 分隔） | `file_path`、`event`（`change`／`add`／`unlink`） | `watchPaths` | 檔案監看（CLI 已有 `notify` 相依） |
| `PostCompact` | 壓縮完成後 | `manual`、`auto` | `trigger`、`compact_summary` | 只供觀察 | 摘要式壓縮（REQ-310，已有） |
| `MessageDisplay` | 助理訊息顯示中 | 無 | `turn_id`、`message_id`、`index`、`final`、`delta` | `displayContent` 取代畫面文字 | 無 |

## 功能需求

- **FR-309-27 `Setup` 與旗標：** `--init-only` 執行 `Setup`（`trigger: init`）再執行 `SessionStart`（`startup`）後結束，不發模型請求、成功時無輸出、結束碼 0。`-p --init`、`-p --maintenance` 先執行 `Setup` 再照常會話；沒有 `-p` 時這兩個旗標不觸發。只執行 `command` 類 hook。結束碼與 JSON 輸出都不影響流程；stdout、stderr、結束碼只出現在 `stream-json --verbose` 的 `hook_response`。提供 `CLAUDE_ENV_FILE`。
- **FR-309-28 `InstructionsLoaded`：** 每個載入的檔案一次，`load_reason` 為 `session_start`、`include`（帶 `parent_file_path`）、`nested_traversal`（帶 `trigger_file_path`）、`path_glob_match`（帶 `globs`、`trigger_file_path`）、`compact`。`memory_type` 為 `User`、`Project`、`Local`、`Managed`。非同步執行，不延遲會話；不能阻擋，輸出丟棄。
- **FR-309-29 `ConfigChange`：** `decision:"block"` 或結束碼 2 → 這次不重新載入，不向使用者或模型顯示訊息，只寫 debug log。`policy_settings` 不可阻擋。同一會話內由 ommd 自己的 `/permissions`、`/model`、「不再詢問」寫入的改變不觸發。多個 skill 檔同時改變可合併成一次。
- **FR-309-30 `CwdChanged`：** 目前目錄實際改變時觸發一次，之後的共通欄位 `cwd` 為新目錄。提供 `CLAUDE_ENV_FILE`，寫入的變數保留到下一次 `CwdChanged`。`watchPaths`（絕對路徑）取代動態監看清單，空陣列清空。子代理改變目錄不觸發。
  - SA-432 實測（CC 2.1.358）：以命令結束時的目錄判定。移到允許目錄外（隨後重設回專案）與 `CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR=1` 時仍觸發一次（`new_cwd` 為命令到達的目錄、共通欄位 `cwd` 為重設後目錄），重設本身不另觸發；結束碼非 0 不觸發；子代理內不觸發自己的 `cd`。條件見 REQ-320 FR-320-CD-01～05。
- **FR-309-31 `FileChanged`：** 監看清單＝matcher 的字面檔名（相對工作目錄）加 `watchPaths`；清單為空時不啟動監看。外部行程的改動也要偵測。回傳的 `watchPaths` 取代動態清單。提供 `CLAUDE_ENV_FILE`。不能阻擋。
- **FR-309-32 `PostCompact`：** 手動、自動、閒置壓縮成功後觸發一次；`compact_summary` 是產生的摘要。順序：`PreCompact` → `SessionStart`（`compact`）→ `PostCompact`。壓縮失敗或被 `PreCompact` 擋下不觸發。`systemMessage`、`continue` 丟棄。
- **FR-309-33 `MessageDisplay`：** 只有文字的助理訊息觸發。互動模式每批完整行一次，等 hook 回覆後顯示；`-p` 每則訊息一次（`index: 0`、`final: true`、`delta` 為全文）。`displayContent` 只改畫面；逐字稿、送給模型的內容、verbose 模式保留原文。預設逾時 10 秒；失敗或逾時顯示原文。

## 驗收條件

`-p`、stub，hook 把 stdin 寫到紀錄檔。

- AC-309-25（FR-309-27）：`--init-only` → `Setup`（`init`）在 `SessionStart` 之前、模型請求 0 次、無輸出；`-p --maintenance` → `trigger: maintenance`、照常回覆。對照：`-p` 不帶旗標沒有 `Setup`。hook `exit 2` 不影響結束碼。
- AC-309-26（FR-309-28）：`CLAUDE.md` 含 `@inc.md`，另有 `sub/CLAUDE.md` 與 `paths: ["*.txt"]` 規則，模型讀 `sub/f.txt` → 紀錄依序含 `session_start`、`include`、`nested_traversal`、`path_glob_match` 四種與各自欄位。（ommd 尚無某種延遲載入時，該項隨載入功能驗收。）
- AC-309-27（FR-309-29）：會話中由 Bash 改 `.claude/settings.json` → `ConfigChange` `project_settings` 與 `file_path`。hook 回 `block` 後新的 `deny` 規則在本會話不生效；不擋則生效。
- AC-309-28（FR-309-30）：Bash `cd sub` → `CwdChanged`，`old_cwd`／`new_cwd` 正確。對照：`pwd` 不觸發。（PM 2026-12-31：移到 SA-432 之後驗收。）
- AC-309-29（FR-309-31）：matcher `.envrc|watched.txt`，Bash 依序改、建、刪 → `change`、`add`、`unlink` 各一次。改清單外的檔不觸發。
- AC-309-30（FR-309-32）：`-p --continue "/compact"` → `PostCompact` 一次，`trigger: manual`、`compact_summary` 等於 stub 回的摘要。
- AC-309-31（FR-309-33）：hook 回 `displayContent: MARK-R` → 互動畫面顯示 `MARK-R`；下一個請求與逐字稿含原文、不含 `MARK-R`。hook 失敗 → 顯示原文。

未實測：互動模式的分批、`ConfigChange` 的阻擋與 `skills` 來源、`load_reason: compact`、`watchPaths`。

# 不做
- `async`、`asyncRewake`、`once`、`if`、`terminalSequence`（屬 SA-185）與 `classifierContext`：不在本 REQ。
- 技能與子代理 frontmatter 的 hook：另行處理。
- `watchPaths`、`reloadSkills`：等 `FileChanged` 與技能重新載入。

# 開放問題（PM 已裁決，2026-12-23）
- **裁決：** OQ-1 照 CC 交出原始結果，每次警告。OQ-2 `deny` 優先；與 CC 不同的理由是安全：同一組設定不應隨執行時間改變核准結果。
- **OQ-1：`updatedToolOutput` 結構不符時怎麼辦？** CC 不提示，直接把原始結果交給模型。這個欄位常用於遮蔽敏感內容，靜默改用原始結果會洩漏。建議：仍照 CC 交出原始結果，但每次都警告使用者，指出 hook 與不符的欄位（警告為 ommd 自訂）。另一個做法是改以錯誤訊息取代結果，較安全但與 CC 不同，會讓 CC 上可用的 hook 在 ommd 失去工具結果。
- **OQ-2：多個 `PermissionRequest` hook 的結果衝突時怎麼辦？** CC 由先完成者決定，同一組設定有時執行、有時拒絕。建議 `deny` 優先（FR-309-13），結果固定，且不比 CC 寬。代價是須等所有 hook 完成才能核准；詢問畫面同時存在，使用者仍可先回答。

# 建議里程碑
批次 1～3：開放線 v0.11.0，趕不上時延到 v0.12.0。批次 4～6：v0.12.0。

# 變更紀錄
- 2026-12-31：依 lead 裁決與實測修訂：FR-309-13（`--permission-prompts none`／`denyInsteadOfPrompting`／`auto` 照 CC；多個 `allow` 採最先完成者）、FR-309-20 移除過時的「第一版只支援擋下」、現況與 AC 表。
- 2026-12-23：初版（SA，SA-346）。
- 2026-12-23：PM 採用；裁決 OQ-1、OQ-2，補 FR-309-02 的 matcher 說明、FR-309-12 與 AC-309-07 的預期結果。
- 2026-12-30：依 SA-346 第 2 批 UserPromptSubmit 的 pm 裁決（handoff/SA-346-userpromptsubmit-pm.md Reply）：D1 `continue: false` 擋下時不保留原文，與 `block` 相同；D4 `/goal <條件>` 被擋下時目標不生效；D5 工作中排隊的 `/技能`、`/goal` 取出時才觸發，修訂 FR-309-09；D3 AC-309-04 的「非法 JSON」改為「欄位型別錯誤」，並補一例語法錯誤 → 1 個請求。
- 2026-12-31：依 lead 審查補三處：AC-309-05 改「工作中排入兩則一般訊息在排入時觸發，/技能與 /goal 在取出時才觸發」；FR-309-09 只說 /技能與 /goal 在取出時觸發，一般訊息仍在排入時觸發；FR-309-10 補 sessionTitle 空值與 300 字元上限（loop_/prompt_hook.rs:19 MAX_TITLE），超過忽略並警告，被擋下不改名。
- 2026-12-31：FR-309-13 刪除「採用設定順序中最後一個 `updatedInput`」，只保留「最先完成者」（lead 指示，D-348）。
- 2026-12-31：回填 lead／pm 裁決（handoff/REQ-backfill-20261231-sa.md B 段）：`SessionStart` 紀錄、時機與通知；`SessionEnd` 預算與輸出；`PermissionRequest` 一律詢問類、多個 `updatedInput`、不觸發範圍（與 CC 文件不同處在條文註明）；`PreCompact` 反覆壓縮與重複訊息。修訂現況、FR-309-13、14、17、18、20 與 AC-309-09、12、13、15。
- 2026-12-31：SA-413 第二批五個事件的條文與 AC（FR-309-22～26、AC-309-18～24）。
- 2026-12-31：SA-414 第三批七個事件與 `--maintenance`（FR-309-27～33、AC-309-25～31）。
- 2026-12-31：依 PM 重裁（StopFailure 照 CC）同步 FR-309-23，新增 AC-309-32～35。

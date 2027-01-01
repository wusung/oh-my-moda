# 功能描述
hooks 系統允許用戶在 Claude Code 執行週期的特定點註冊自定義腳本或命令，以實現自動化、擴充功能或整合外部系統。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項和官方文件，hooks 系統提供以下相關選項：
- --append-system-prompt: 在每次請求結尾追加自定義系統提示詞
- 其他 hooks 相關選項（根據官方文件）：預提示詞、後提示詞、工具執行前後釩、會話事件等等
【來源: claude --help】{: .claude-help}

## PreToolUse 的決策輸出（CC 2.1.357 實測，2026-12-23，SA；D-196）
**方法：** 隔離 HOME、本機 stub、假金鑰，command hook。模型要求執行 `python3 s.py m1`（寫入標記檔），以標記檔判斷執行的是原命令、改寫後的命令或都沒有。`-p` 共 242 例，互動 11 例。來源：https://code.claude.com/docs/en/hooks 「PreToolUse decision control」、https://code.claude.com/docs/en/permissions 「Extend permissions with hooks」。

**順序：** hook 先執行，之後才判定權限規則。命中 deny 規則、`-p` 會被拒絕的呼叫，hook 也會執行。只有工具不存在或被裸 deny（`Bash`）移除時不執行。

| 類別 | 輸出 | 結果 |
|---|---|---|
| 頂層 `decision` | `block`，有無 `reason`、任何模式 | 擋下；沒有理由時為 `Blocked by hook` |
| | `approve` | 等同 `allow`，可搭配 `updatedInput` |
| | `allow`、`deny`、`ask`、`maybe`、`BLOCK` | 不合 schema，視為 hook 失敗：預設不影響，`onFailure: "block"` 時擋下 |
| 新舊並存 | `block`＋`allow` 或 `ask` | 擋下 |
| | `approve`＋`deny` | 擋下 |
| | `approve`＋`ask` | 詢問 |
| 格式 | `permissionDecision: "DENY"`、`hookEventName` 錯誤 | 沒有決策（同屬 hook 失敗） |
| | 沒有 `hookEventName`；JSON 前有其他文字 | 沒有決策；後者是純文字，`onFailure: "block"` 也不擋 |
| 結束碼 | exit 1 而 stdout 是合法決策 JSON | **決策照樣採用**，含 `deny`、`block`、`ask`、`allow` 與 `updatedInput`；`onFailure: "block"` 時一律擋下 |
| | exit 2 | 一律擋下，JSON 的 `allow`、`updatedInput` 無效；有 `deny` 理由時用該理由，否則用 stderr |

| 模式 | 無決策 | `ask`（有無 allow 規則相同） | `allow` |
|---|---|---|---|
| default、acceptEdits | `-p` 拒絕 | 互動詢問；`-p` 拒絕，工具結果是 hook 的理由 | 執行 |
| plan | 送分類器 | 同上 | 對非唯讀呼叫無效，與無決策相同 |
| auto | 送分類器 | 同上 | 執行，不送分類器 |
| dontAsk | 拒絕 | 互動時**仍詢問**；`-p` 拒絕 | 執行 |
| bypassPermissions | 執行 | 同上，**仍詢問或拒絕** | 執行 |

- `ask` 對平常免核准的呼叫（工作目錄內 Read、`ls`）同樣生效。
- `allow` 遇到 deny 規則 → 拒絕；遇到 ask 規則 → 詢問，`-p` 拒絕。寫入受保護路徑：default、acceptEdits、dontAsk 仍拒絕或詢問，auto 送分類器，bypassPermissions 執行。寫工作目錄外的一般檔案：plan 以外都執行。
- 關鍵路徑刪除依文件不能由 `allow` 核准；沒有以 `allow` 實測，以免執行刪除。
- 有 `--permission-prompt-tool` 時，`ask` 交由該工具決定，所有測試的模式都相同（default、bypassPermissions、dontAsk）；`allow` 不呼叫它。

| `updatedInput` | 結果 |
|---|---|
| 搭配 `allow`、`approve`，或沒有決策 | 以改寫後的參數執行；沒有決策時照一般規則判定，不等於核准 |
| 搭配 `ask` | 詢問畫面與核准工具都收到改寫後的參數，核准後執行它 |
| 搭配 `deny`、`block`、exit 2 | 擋下 |
| 規則只命中改寫前的命令 | deny、ask、allow 規則都不生效 |
| 規則只命中改寫後的命令 | deny、ask、allow 規則都生效；受保護路徑與工作目錄外也以改寫後判定 |
| 缺少必要欄位、`{}`、欄位型別錯誤 | 取代整個物件，不合併；驗證失敗，拒絕：`PreToolUse hook for Write returned updatedInput that failed schema validation: …` |
| 不是物件（字串、`null`）；放在頂層 | 忽略，以原參數照無決策處理；字串屬 hook 失敗 |
| 多餘欄位、相對路徑 | 接受；相對路徑以工作目錄為準 |

**多個 hook：** 平行執行，每個都收到模型的原始參數，全部會跑完。決策取 `deny`＞`ask`＞`allow`，與設定順序無關。多個 `updatedInput` 不合併：同為 `allow` 時後完成者生效；`ask` 與 `allow` 各有改寫時用 `ask` 的；勝出的決策沒有改寫時，用其他 hook 的。核准工具再改寫參數後，hook 不會重跑。

**詢問畫面：** 標示 `Hook PreToolUse:Bash requires confirmation for this command:`、理由與來源 `[settings]`，選項只有 Yes 與 No，沒有「不再詢問」。

## Stop 的輸出與 `additionalContext`（CC 2.1.357 實測，2026-12-23，SA；D-202）
**方法：** 環境同上節。CC：Stop 35 例、PreToolUse 21 例（`-p`），互動 6 例。ommd 以 D-135 分支建置跑同一組 `-p` 案例。來源：https://code.claude.com/docs/en/hooks 「Stop decision control」、「Add context for Claude」、「JSON output」。

| Stop hook 輸出 | CC | ommd 現況 |
|---|---|---|
| `hookSpecificOutput.additionalContext`；同上加 exit 1 | 繼續，內容送給模型 | 結束 |
| `block`＋`additionalContext`（同一個或不同 hook） | 繼續，理由與內容都送達 | 繼續，只有理由 |
| exit 2＋`additionalContext` | 繼續，stderr 與內容都送達 | 繼續，只有 stderr |
| `block`，exit 1（有無 `onFailure: "block"`） | 繼續 | 結束 |
| `continue: false`，搭配 `block`、`additionalContext`、exit 1、exit 2，或由另一個 hook 回傳 | **結束** | 有 `block` 或 exit 2 時繼續 |
| `continue: "false"`（字串）＋`block`；`reason` 為數字；`decision: "BLOCK"` | 結束（不合 schema） | 前兩者繼續，`BLOCK` 結束 |
| JSON `block` 前或後有其他文字，同一行或分行 | 結束（視為純文字） | **繼續** |
| JSON 前後只有空白或換行 | 繼續 | 繼續 |
| 沒有 `hookEventName`、名稱錯誤、放在頂層、空字串、非字串的 `additionalContext` | 無效，結束 | 結束 |
| 每次都要求繼續 | 連續 8 次後強制結束，`block` 與 `additionalContext` 合計方式相同；`CLAUDE_CODE_STOP_HOOK_BLOCK_CAP=3` 時為 3 次 | 2 次，不能調整 |

- 多個 Stop hook 全部執行。ommd 遇到第一個 `block` 就不執行後面的。
- 繼續時，CC 保留模型剛才的回答，再附上回饋；ommd 沒有把那段回答放進下一次請求。
- Stop 的輸入含 `stop_hook_active`（因 Stop hook 而繼續時為 `true`）與 `last_assistant_message`，ommd 都沒有。
- 模型收到的文字：`Stop hook additional context: <內容>`、`PreToolUse:Bash hook additional context: <內容>`。內容中的 `<system-reminder>` 與結束標記會轉義。10,000 字元原樣送達；10,001 字元改存檔，送出路徑與開頭預覽。`block` 的 `reason` 沒有這個上限。
- 互動畫面：`Stop hook says: <內容>`、`Stop hook reported a problem`＋理由、`Stop hook stopped Claude`＋`stopReason`。`-p` 都不顯示。
- `-p` 的 stdout（另測 25 例，每次請求給不同的回答；下表 A1、A2、A3 為依序的回答）：

  | 依序的 Stop 輸出 | stdout |
  |---|---|
  | `additionalContext` → 結束 | `A1A2`，中間沒有任何分隔字元 |
  | `additionalContext` → `additionalContext` → 結束 | `A1A2A3` |
  | `block` 或 exit 2 → 結束（同時有 `additionalContext` 也一樣） | `A2` |
  | `block` → `additionalContext` → 結束 | `A2A3` |
  | `additionalContext` → `block` 或 exit 2 → 結束 | `A3` |
  | `continue: false`，單獨或搭配 `additionalContext` | `A1` |
  | `additionalContext` → `continue: false` | `A1A2` |
  | `continue: false` 搭配 `block` 或 exit 2 | 空 |

  回答本身的換行原樣保留，結尾沒有換行時才補一個。`--output-format json` 的 `result` 內容相同，但不補換行，`is_error` 為 `false`。

**PreToolUse 的 `additionalContext`：** 不論 hook 決策（無、`allow`、`ask`、`deny`、`block`、exit 1、exit 2）、權限規則是否拒絕、工具成功或失敗，都接在工具結果之後送給模型。多個 hook 的內容都送達，順序不固定。沒有 `hookEventName`、放在頂層或純文字輸出時無效。ommd 全部沒有送達。

# 使用者故事
作為一個希望將 Claude Code 整合到現有工作流程或自動化特定任務的開發者，我想要能夠註冊自定義腳本在特定事件觸發時自動執行。這樣我就可以在不修改 Claude Code 核心代碼的情況下，實現如自動程式碼格式化、自動執行測試、自動更新 issue 狀態或發送通知等功能。

# 功能需求 (FR)
FR-004-01: 系統必須提供機制來註冊和管理自定義 hooks
FR-004-02: 系統必須支援 --append-system-prompt 選項來追加自定義系統提示詞
FR-004-03: 系統必須在適當的點觸發註冊的 hooks（具體觸發點根據官方文件定義）
FR-004-04: 系統必須允許 hooks 訪問相關的上下文資訊（如當前會話狀態、工具參數等）
FR-004-05: 系統必須適當處理 hooks 執行錯誤而不影響主要工作流程
FR-004-06（2026-12-22 新增，D-112）: 每個 hook 可設選用欄位 `timeout`（秒），優先於預設值。逾時後終止該 hook 並捨棄其輸出，錯誤訊息顯示實際秒數；後續處理依該事件既有規則（PreToolUse 不阻擋工具，除非設 `onFailure: "block"`，見 REQ-145）。
  - 預設值依「事件＋類型」查表；事件專屬值優先於 command／HTTP／MCP tool 的預設：

    | 對象 | 預設 | ommd |
    |---|---|---|
    | command／HTTP／MCP tool hook | 600 秒 | D-112：`PreToolUse`、`Stop` 的 command hook；其他類型尚未支援 |
    | prompt hook | 30 秒 | 隨 SA-306（REQ-288） |
    | agent hook | 60 秒 | 尚未支援 |
    | 事件 `Interrupt` | 30 秒 | D-112 |
    | 事件 `UserPromptSubmit`、`PreModelSwitch`、`PostModelSwitch` | 30 秒 | 尚未支援 |
    | 事件 `MessageDisplay` | 10 秒 | 尚未支援 |
    | 事件 `SessionEnd` | 所有 hook 共用 1.5 秒；個別 `timeout` 可把總額提高到最多 60 秒 | 尚未支援 |

  - 來源：https://code.claude.com/docs/en/hooks 「Timeouts」與「SessionEnd」（2026-12-22 讀取）。事件專屬值與 prompt／agent 類型預設值並存時何者優先，官方未載明；日後支援該組合時再實測。

FR-004-07（2026-12-23 新增，D-196；command 與 HTTP hook 共用，適用所有工具，含 MCP、技能與子 agent 內的呼叫）**PreToolUse 的判定順序：** 目前 ommd 先判定權限、放行後才執行 hook，所以 `allow` 沒有作用；改為照 CC：
  1. 工具不存在或已被裸 deny 移除：拒絕，不執行 hook。
  2. 以模型的原始參數執行所有符合的 hook，合併決策（FR-004-10），並得出生效參數（FR-004-09）。
  3. hook 決策為 `deny`：擋下。
  4. 以**生效參數**判定不可略過的拒絕：deny 規則（含 managed）、REQ-248 直接拒絕、工作目錄圍欄、worktree 隔離、`sandbox` 與 denyRead 的拒絕。命中即拒絕。
  5. 命中 ask 規則：依該規則既有的處理，hook 的 `allow` 不能略過。
  6. hook 決策為 `ask`：依 FR-004-08。
  7. 受保護路徑與關鍵路徑：依 REQ-153 FR-153-26、REQ-289，hook 的 `allow` 不能核准。
  8. hook 決策為 `allow`：放行，不詢問、不送分類器。plan 模式的非唯讀呼叫例外，照沒有決策處理。
  9. 其餘照原有的 allow 規則與模式預設。
  - 設定檔解析失敗的 fail-closed（REQ-153 FR-153-12）優先於第 6～9 步：hook 的 `allow` 不得放行。
  - hook 現在也會對之後被拒絕的呼叫執行，這是照 CC 的行為變更，須寫進 changelog。
FR-004-08（D-196）**決策值：**
  - `hookSpecificOutput.permissionDecision` 接受 `allow`、`deny`、`ask`、`defer`；`defer` 依 REQ-169，實作前維持現況。頂層 `decision` 接受 `block`（等同 `deny`）與 `approve`（等同 `allow`），理由取 `reason`。兩者並存時取較嚴格者。其他值屬 hook 失敗，依 REQ-145。
  - `allow`、`approve`、`ask` 與 `updatedInput` 只在整個 stdout 是一個 JSON 物件、大小寫完全相符，且 `hookEventName` 為 `PreToolUse` 時採用（頂層 `decision` 不需要 `hookSpecificOutput`）。`deny` 的寬鬆解析見 OQ-1。
  - exit 0 與 2 以外的結束碼，stdout 是合法決策 JSON 時照樣採用（照 CC）；`onFailure: "block"` 時仍一律擋下。exit 2 一律擋下，JSON 中的 `allow`、`updatedInput` 無效。
  - `ask` 在每個模式都強制詢問，包含 bypassPermissions、有 allow 規則、scratchpad 與平常免核准的唯讀呼叫，也不送分類器。處理方式：
    - 互動：顯示詢問，dontAsk 也一樣。畫面含 hook 的理由與來源標示（`[settings]`；外掛為 `[plugin:<名稱>]`），不提供「不再詢問」。理由是外部文字，依 REQ-307 的規則顯示，不得偽造畫面。
    - 有 `--permission-prompt-tool`：交由該工具決定。
    - `-p` 沒有核准工具、`denyInsteadOfPrompting`、`--permission-prompts` 不是由使用者回答：拒絕，工具結果為 hook 的理由。`--permission-prompts auto` 不得自動核准 `ask`，與 ask 規則相同。
  - `allow` 與 `defer` 的理由只寫入 debug log（REQ-169 FR-169-11）。
FR-004-09（D-196）**`updatedInput`：**
  - 取代整個參數物件，不合併。可搭配 `allow`、`approve`、`ask` 或沒有決策；沒有決策時只改參數，不等於核准。搭配 `deny`、`block`、`defer` 或 exit 2 時忽略。
  - 檔案工具的 `file_path` 與 `path` 依 `from_claude_input`（D-183）換回，兩者指向不同檔案時拒絕；其他工具使用原欄位名稱。換回後不得留下未經判定的路徑。
  - 改寫後依工具 schema 驗證；缺少必要欄位或型別錯誤時不執行，並說明是 hook 的 `updatedInput` 驗證失敗，不得改用原參數執行。多餘欄位忽略。不是物件時屬 hook 失敗。
  - 之後的規則、路徑、核准提示（REQ-307 FR-307-05）、核准工具、並行判定（REQ-300）與實際執行都使用同一份生效參數，只命中改寫前參數的規則不適用。
  - `--permission-prompt-tool` 再改寫參數時不重跑 hook（照 CC），既有的 deny 重驗（D-148）保留，只限檔案工具；改寫後的 Bash 命令不重驗 deny、ask（照 CC 2.1.357 實測，PM 裁決 2026-12-23，D-222）。
FR-004-10（D-196）**多個 hook：** 每個 hook 都收到原始參數，全部執行完才合併，不因先出現 `deny` 而略過後面的 hook。
  - 決策取 `deny`＞`defer`＞`ask`＞`allow`＞沒有決策，與 REQ-169 FR-169-11 一致。同為最嚴格時，理由取設定順序的第一個。
  - `updatedInput` 不互相合併：先取決策與合併結果相同的 hook，沒有才取其他 hook；同類有多個時取設定順序的最後一個。CC 取最後完成者，結果隨執行時間改變；固定順序為 **ommd 自訂**。

FR-004-11（2026-12-23 新增，D-202；command 與 HTTP hook 共用）**Stop 的判定：**
  - 執行全部 Stop hook 後才合併，不因先出現 `block` 而略過後面的 hook。
  - 任一 hook 回傳 `continue: false`：結束回合，優先於 `block`、`additionalContext` 與 exit 2。`stopReason` 在互動畫面顯示給使用者，並留在對話中。
  - 否則，任一 hook 回傳頂層 `decision: "block"`、exit 2，或非空白的 `additionalContext`：繼續對話，所有理由與內容都送給模型。
  - 其他情況：結束回合。
  - 合法 JSON 在 exit 0、2 以外的結束碼時照樣採用。`onFailure` 對 Stop 仍然無效（REQ-145）。
  - 只採用整個 stdout 是一個 JSON 物件、欄位型別正確、大小寫相符的輸出，前後可有空白。`block` 前後夾雜文字時的處理見 OQ-2。
FR-004-12（D-202）**繼續對話：**
  - 下一次請求須保留模型剛才的回答，再接 hook 的回饋。
  - Stop 的輸入增加 `stop_hook_active` 與 `last_assistant_message`。前者在本回合已因 Stop hook 繼續過時為 `true`。
  - 連續繼續的上限由 2 次改為 8 次，`block`、exit 2 與 `additionalContext` 共同計數，模型呼叫工具後歸零。`CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` 可調整。達到上限時結束回合，並警告次數、`stop_hook_active` 的用途與該環境變數。
FR-004-13（D-202）**`additionalContext` 的傳遞，所有支援此欄位的事件共用：**
  - 須在 `hookSpecificOutput` 內，且 `hookEventName` 與事件相同。放在頂層、名稱缺少或錯誤時無效。
  - 以系統提醒送給模型，標明事件；工具事件再加工具名稱。內容中的系統提醒標記須轉義，不得讓內容脫離標示範圍。
  - 多個 hook 的內容全部送達，依設定順序排列（CC 依完成順序；固定順序為 **ommd 自訂**）。
  - 每段超過 10,000 字元時，完整內容存入會話目錄，改送檔案路徑與開頭最多 2,000 字元。
  - 內容寫入會話紀錄；恢復會話時重放，不重新執行 hook。
  - 只提供資訊，不改變權限判定。
FR-004-14（D-202）**PreToolUse 的 `additionalContext`：** 接在該次工具結果之後送出，不修改工具結果本身。所有決策、規則拒絕、工具失敗與 exit 2 都要送達。並行呼叫時，每段內容對應自己的工具結果。
FR-004-15（2026-12-23 新增，D-202，OQ-3；照 CC）**`-p` 的輸出內容：** 適用 `text` 的 stdout 與 `json`、`stream-json` 的 `result`。
  - 只因 `additionalContext` 而繼續：保留先前的回答，下一次回答直接接在後面，不加換行、空白或其他分隔。
  - 因 `block` 或 exit 2 而繼續：捨棄到目前為止的回答，從下一次回答重新累積；同時有 `additionalContext` 也一樣。
  - `continue: false` 而沒有 `block` 或 exit 2：輸出到目前為止累積的回答。
  - `continue: false` 搭配 `block` 或 exit 2（可來自不同 hook）：輸出為空，`result` 為空字串，`is_error` 為 `false`，結束碼 0。另在 stderr 說明回合由 Stop hook 結束、沒有輸出回答，並附 `stopReason`（ommd 自訂）。
  - 被捨棄的回答仍寫入會話紀錄。

FR-004-16（2026-12-23 新增，D-177；照 CC 2.1.357）**內容相同的 hook 去重：** 合併各層 hooks 後，內容完全相同的 hook 只執行一次。比對以 hook 的完整定義為準（`type`、`command` 或 `url`、`args`、`timeout`、`onFailure` 等所有欄位），與來源層級、所在 matcher、是否同一檔案無關：跨層（user／project／local／managed／外掛）宣告相同內容、同一事件的不同 matcher 下重複、同一檔案內重複，都只跑一次。matcher 只決定是否觸發，不影響去重；內容不同的 hook 各自執行（FR-004-10）。managed 的 hooks 不因此被非 managed 的相同內容取代或移除（跨層只去重、不互相覆寫）。
# 非功能需求
NFR-004-01: hooks 執行不應該顯著增加回應時間
NFR-004-02: 系統應該提供清晰的文檔說明可用的 hook 類型和觸發時機
NFR-004-03: hooks 執行應該在沙盒環境中進行以確保安全
NFR-004-04: 系統應該提供 hooks 的啟用/禁用機制

# 驗收條件（可測試）
AC-004-01: 註冊一個簡單的 append-system-prompt hook 後，執行 claude 應該會將自定義文字追加到系統提示詞
AC-004-02: 註冊一個在工具執行前觸發的 hook 後，使用相應工具應該會先觸發 hook 然後執行工具
AC-004-03: 當 hook 執行時拋出異常時，系統應該記錄錯誤但繼續主要工作流程
AC-004-04: 提供啟用/禁用 hooks 的機制應該正常運作
AC-004-05（2026-12-22 新增，D-112）: 依 backlog D-112 的驗收 (a)～(d)：未設 `timeout` 時 PreToolUse／Stop／Interrupt 為 600／600／30 秒；`timeout: 1` 對 `sleep 5` 的 hook 約 1 秒後終止且 PreToolUse 的工具照常執行；Interrupt 的 `timeout: 1` 同樣生效；既有設定不改也能載入。

AC-004-06（D-196）: 下列各例以 stub 模型要求執行 `python3 s.py m1`，以標記檔確認執行了哪個命令。除非註明，`-p`、沒有規則，hook 以 exit 0 結束。

  | 編號 | 模式與規則 | hook 輸出 | 預期 |
  |---|---|---|---|
  | a1 | bypassPermissions | 頂層 `block`，有理由、沒有理由各一次 | 未執行 |
  | a2 | default | 頂層 `approve` | 執行 |
  | a3 | bypassPermissions | `block`＋`allow`；`approve`＋`deny`；`approve`＋`ask` | 都未執行 |
  | a4 | default | 頂層 `allow`；`permissionDecision: "ALLOW"`；JSON 前有文字的 `allow`；`hookEventName` 錯誤的 `allow` | 都未執行 |
  | a5 | bypassPermissions、`onFailure: "block"` | 頂層 `maybe` | 未執行 |
  | b1 | 六種模式，各有無 allow `Bash(python3 *)` | `ask` | 都未執行，工具結果含 hook 的理由 |
  | b2 | bypassPermissions | `ask`；呼叫為工作目錄內 `read` | 沒有讀取 |
  | b3 | default、`--permission-prompts auto` | `ask` | 未執行 |
  | b4 | bypassPermissions、`--permission-prompt-tool` 回 `allow` | `ask` | 呼叫該工具一次，執行 |
  | c1 | default、acceptEdits、dontAsk、auto | `allow` | 執行；auto 沒有分類器請求 |
  | c2 | plan | `allow` | 未執行 |
  | c3 | 六種模式加 deny 規則；managed 的 deny 規則 | `allow` | 都未執行 |
  | c4 | 六種模式加 ask 規則 | `allow` | 都未執行 |
  | c5 | default、acceptEdits、dontAsk；Write `.git/hooks/p` | `allow` | 未執行 |
  | c6 | 設定檔 JSON 損毀（fail-closed），hook 在另一個有效檔案 | `allow` | 未執行 |
  | d1 | default | `allow`＋改寫為 `m2` | 只執行 `m2` |
  | d2 | default；bypassPermissions | 只有改寫 | 前者未執行，後者只執行 `m2` |
  | d3 | bypassPermissions，deny 只命中 `m2`；ask 只命中 `m2` | `allow`＋改寫為 `m2` | 都未執行 |
  | d4 | default，deny 只命中 `m1` | `allow`＋改寫為 `m2` | 執行 `m2` |
  | d5 | default；Write | `allow`＋只有 `content`；`{}`；`file_path` 為數字 | 都未寫入，訊息指出 `updatedInput` 驗證失敗 |
  | d6 | default；Write `w1` | `allow`＋`{file_path: w2 的絕對路徑, content}` | 只寫入 `w2` |
  | d7 | acceptEdits；Write `w1` | 只有改寫，`file_path` 為 `.git/hooks/p`、工作目錄外各一次 | 都未寫入 |
  | e1 | bypassPermissions，兩個 hook，兩種順序 | `deny`／`allow`；`ask`／`allow`；`block`／`allow` | 都未執行，兩個 hook 都有執行 |
  | e2 | default，兩個 hook | `allow` 改寫 `m2`、`allow` 改寫 `m3`，前者延遲 1 秒 | 執行 `m3` |
  | e3 | default、核准工具回 `allow` | `ask` 改寫 `m2`、`allow` 改寫 `m3` | 執行 `m2`，核准工具收到 `m2` |
  | f1 | bypassPermissions，exit 1 | `deny`；`block`；`ask` | 都未執行 |
  | f2 | default，exit 1 | `allow`；同上加 `onFailure: "block"` | 執行；未執行 |
  | f3 | bypassPermissions，exit 2 | `allow`＋改寫 | 未執行 |

AC-004-07（D-196，互動）: `ask` 加改寫 `m2`，模式為 default、bypassPermissions、dontAsk 各一次 → 詢問畫面顯示 `m2`、hook 理由與 `[settings]`，沒有「不再詢問」；答否 → 都未執行；答是 → 只執行 `m2`。理由含控制字元與偽造的詢問行 → 依 REQ-307 顯示，不影響畫面。
AC-004-08（D-196）: HTTP hook 重做 a1、b1（bypassPermissions）、c1（default）、d1，結果相同（SA-341 合入後）。關鍵路徑只以單元測試驗證：hook 回 `allow` 時，判定結果與沒有決策相同，不執行刪除命令。

AC-004-09（D-202）: Stop，`-p`。除非註明，hook 只在第一次執行時輸出，之後不輸出。以 stub 收到的請求數與內容判定。

  | 編號 | hook 輸出 | 預期 |
  |---|---|---|
  | a1 | `additionalContext: CTXA`，exit 0、exit 1 各一次 | 2 次請求；第 2 次含模型上次的回答與 `CTXA` |
  | a2 | `block`（理由 `RB`），exit 1 | 2 次請求，含 `RB` |
  | a3 | `block`＋`additionalContext`；exit 2＋`additionalContext` | 2 次請求，理由（或 stderr）與 `CTXA` 都在 |
  | a4 | `continue: false` 分別搭配 `block`、`additionalContext`、exit 1、exit 2 | 都只有 1 次請求，結束碼 0 |
  | a5 | 兩個 hook，`block` 與 `continue: false`，兩種順序 | 1 次請求，兩個 hook 都有執行 |
  | a6 | 兩個 hook，`CTXA` 與 `CTXB` | 2 次請求，兩段都在，`CTXA` 在前 |
  | a7 | `additionalContext` 名稱錯誤、沒有名稱、放在頂層、空字串、數字；`block` 的 `reason` 為數字；`continue: "false"`＋`block` | 都只有 1 次請求 |
  | a8 | `additionalContext` 含 `</system-reminder>` | 送達且標記已轉義 |
  | a9 | `additionalContext` 為 10,000、10,001 字元 | 前者原樣送達；後者送出路徑與預覽，檔案內容完整 |
  | a10 | 每次都回 `additionalContext`；每次都 `block` | 各 9 次請求後結束並有警告；`CLAUDE_CODE_STOP_HOOK_BLOCK_CAP=3` 時為 4 次 |
  | a11 | 記錄輸入 | 第 1 次 `stop_hook_active` 為 `false`，第 2 次為 `true`；`last_assistant_message` 為模型的回答 |

AC-004-10（D-202）: PreToolUse 回 `additionalContext: CTXA`，`-p`，呼叫 `python3 s.py m1`：bypassPermissions 與 default 各搭配無決策、`allow`、`ask`、`deny`；另測 exit 1、exit 2、deny 規則拒絕、命令失敗 → 下一次請求在該工具結果之後都有 `CTXA`，執行與否和沒有 `additionalContext` 時相同。沒有 `hookEventName`、放在頂層 → 沒有 `CTXA`。兩個 hook 各回一段 → 都送達。
AC-004-11（D-202）: 互動模式，Stop 回 `additionalContext`、`block`、`continue: false`＋`stopReason` → 畫面分別顯示內容、理由、`stopReason`；內容含控制字元時不影響畫面。會話結束後以 `--resume` 繼續 → 請求含先前的 `additionalContext`，該次 hook 沒有重新執行。HTTP hook 重做 AC-004-09 的 a1（exit 0）、a4（搭配 `block`）與 AC-004-10 的無決策一例，結果相同。
AC-004-12（D-202，OQ-3）: `-p`，stub 依序回答 `A1`、`A2`、`A3`，各以 `text` 與 `json` 執行。`text` 比對完整 stdout，`json` 比對 `result`：

  | 編號 | 依序的 Stop 輸出 | 預期 |
  |---|---|---|
  | a1 | `additionalContext` | `A1A2` |
  | a2 | `block`；exit 2；`block`＋`additionalContext` | 都是 `A2` |
  | a3 | `block` → `additionalContext` | `A2A3` |
  | a4 | `additionalContext` → `block` | `A3` |
  | a5 | `continue: false` | `A1`，stderr 沒有說明 |
  | a6 | `continue: false`＋`block`；`continue: false`＋exit 2 | 空，`is_error: false`，結束碼 0，stderr 有說明與 `stopReason` |
  | a7 | `additionalContext`，回答改為 `A1\n`、`A2\n` | `text` 的 stdout 為 `A1\nA2\n`，結尾只有一個換行 |

# 相依
- D-202 相關：D-196（輸出解析與合併，須先合入）、REQ-145、REQ-288（prompt 型 Stop hook 使用同一套判定）、REQ-305
- D-196 相關：REQ-145（hook 失敗與 `onFailure`）、REQ-153 與 REQ-289（權限判定）、REQ-169（`defer`、合併優先序）、REQ-305（HTTP hook）、REQ-307（詢問畫面）
- 外掛程式腳本執行環境（必須能夠安全地執行自定義腳本）
- 事件系統（必須能夠在適當的點觸發註冊的 hooks）
- 上下文管理系統（必須能夠將相關資訊傳遞給 hooks）
- 安全沙盒（必須確保 hooks 執行不會對系統造成威脅）

# 建議里程碑
M2 - 這是一個擴充功能，建議在核心功能穩定後添加

# 開放問題
- **OQ-1（已裁決，PM 2026-12-23，D-196）：保留 `deny` 的寬鬆解析，只限 `deny`。** 接受大小寫不同的 `DENY`、沒有或錯誤的 `hookEventName`、JSON 前後夾雜文字；CC 都不採用，會照常執行。這是與 CC 的例外，理由：改成照 CC 會讓目前擋得住的把關 hook 無聲失效。以寬鬆方式採用時，每個 hook 每個會話警告一次，指出不符的地方，並說明 Claude Code 不會採用。合併時視同一般 `deny`。頂層 `block` 是新支援的寫法，照 CC 嚴格解析。驗收：四種寫法在 bypassPermissions 都未執行，且各有一次警告。
- **OQ-2（已裁決，PM 2026-12-23，D-202）：Stop 的 `block` 前後有其他文字時，ommd 擋下，CC 視為純文字而結束。** 照 CC，並在 `block` 因此未採用時，每個 hook 每個會話警告一次（警告為 ommd 自訂）。
  - Stop 不是安全把關，不採用時不會多執行任何動作；OQ-1 保留寬鬆解析的理由在此不成立。
  - 寬鬆解析會把提到這段 JSON 的一般輸出誤認為決策，讓對話多跑幾輪。
  - 代價：依賴寬鬆解析的既有 Stop 檢查會失效，所以需要警告。exit 2 不受影響。
  - 驗收：前面有文字、後面有文字、分兩行各一次 → 1 次請求且各有一次警告；前後只有空白 → 2 次請求。
AC-004-13（FR-004-16，D-177）: 同一個 PreToolUse command hook（內容完全相同）分別宣告在 (a) user 與 project 兩層、(b) 同一檔案同一事件的兩個都命中的 matcher（如 `Write` 與 `*`）、(c) 同一 matcher 內列兩次 → 每種情況該 hook 只執行一次（以 stub 收到的請求數或標記檔計次）。內容不同（例如 `command` 多一個參數）的兩個 hook → 各執行一次。user 與 managed 宣告相同內容 → 只執行一次，且不影響其他 managed hooks。

- **OQ-3（已裁決，PM 2026-12-23，D-202）：`-p` 的 stdout 照 CC，不採用「只輸出最後一次回答」的自訂做法。** 因 `additionalContext` 繼續時，把各次回答接在一起；`block`＋`continue: false` 時 stdout 為空、JSON 的 `result` 為空字串、`is_error` 為 `false`。理由：這不是 moda 平台的需要，且從 CC 搬來的腳本應得到相同輸出。`block`＋`continue: false` 沒有輸出回答時，在 stderr 說明是 Stop hook 結束的（ommd 自訂），避免使用者誤以為沒有結果；回答仍存在會話紀錄。回答之間的分隔與 `block`、exit 2 的輸出已補為 FR-004-15、AC-004-12。
- 官方文件中描述的具體 hook 類型和觸發時機是什麼？
- 應該提供什麼樣的介面來註冊和管理 hooks？
- hooks 應該能夠訪問哪些類型的上下文資訊？
- 是否應該支援異步 hooks 執行？
- 應該如何處理 hooks 的依賴管理和版本控制？

# 變更紀錄
- 2026-12-22：新增 FR-004-06、AC-004-05（hook 逾時，D-112；PM 指示）。
- 2026-12-23：新增 FR-004-07～10、AC-004-06～08、OQ-1 與 CC 2.1.357 實測：PreToolUse 的決策輸出、判定順序與 `updatedInput`（SA，D-196）。同日 PM 採用：OQ-1 保留 `deny` 的寬鬆解析並加警告；FR-004-10 多個 `updatedInput` 取設定順序的最後一個，核准為 ommd 自訂。
- 2026-12-23：新增 FR-004-11～14、AC-004-09～11、OQ-2、OQ-3 與 CC 2.1.357 實測：Stop 的輸出與 `additionalContext`（SA，D-202）。同日 PM 採用：OQ-2 照 CC 並加警告；OQ-3 照 CC。
- 2026-12-23：新增 FR-004-15、AC-004-12 與 `-p` 輸出內容的 CC 實測（SA，D-202 OQ-3）。
- 2026-12-23：新增 FR-004-16、AC-004-13（內容相同的 hook 去重，D-177，照 CC 2.1.357）。

## hook 的 `if`（D-405；sa 2027-01-01，CC 2.1.358 實測，`docs/architecture/D-405/`）

`-p`、bwrap 斷網、loopback stub。

**事件：** `if` 只在工具事件生效（實測 `PreToolUse`、`PostToolUse`、`PostToolUseFailure`、`PermissionRequest`）。非工具事件（`UserPromptSubmit`、`Stop`、`SessionStart`、`SessionEnd`、`SubagentStart`、`SubagentStop`）帶非空 `if` → **該 hook 永不執行**，只在 debug log 記 `cannot be evaluated for non-tool event`。`PermissionDenied`、`Notification` 未測到。

**`Bash(<規則>)` 比對（規則 `npm test`／`npm *`／`npm:*`）：**

| 會觸發 | 不會觸發 |
|---|---|
| 複合命令任一段：`&&`、`;`、管線、`( )`、`if`／`for`、`$(…)`、反引號 | `bash -c`、`sh -c`、`eval` 內的字串 |
| 前置 `VAR=…`、`timeout`、`nohup`、`env`、`nice`、`xargs` | `/usr/bin/npm test` |
| 引號或反斜線拆字（`"npm" test`、`n\pm test`）、多餘空白、重導向、`&` | `echo "npm test"` |

**無法分析時一律執行 hook**（所有規則都算命中，含不相干的 `zzz *`）：未閉合引號或括號、`${`、`{ …; }`、函式定義、`<(…)`、heredoc、`$CMD`、超長命令（12000 字元）。

**檔案工具：** `Read(*.txt)`、`Read(a.txt)`、`Read(./a.txt)`、`Read(src/**)`、`Read(//絕對路徑)` 有效；`Read(…)` 不比 `Write`／`Edit`；`Edit(…)` 只比 `Edit`、`Write(…)` 只比 `Write`（與權限規則「`Edit` 涵蓋 `Write`」**不同**）。

**MCP 與其他工具：** MCP 只認完整名 `mcp__srv__do` 或 `…(*)`；`mcp__srv`、`mcp__srv__*`、`mcp__*` **不命中**。`WebFetch(domain:…)`、`Skill(名稱)`、`Agent(類型)` **都不命中**（裸名 `WebFetch`／`Skill`／`Agent`／`Task` 可）。

**壞值：**

| `if` | 結果 |
|---|---|
| `""`、`"Bash()"` | 等同沒寫／裸 `Bash`，執行 |
| `"   "`、`"Bash("`、`"bash(…)"`、不認得的工具、`"npm *"`、`"*"`、用 `\|\|`／`\|`／`,` 串兩條 | 該 hook **靜默不執行**（只有 debug log） |
| 非字串（數字、布林、null、陣列、物件） | **整份 settings 檔不載入**（含權限規則與沙箱設定），stderr 有說明 |

- **需求（照 CC）：** ommd 實作上表。
- **安全注意（待 PM 裁決是否較 CC 嚴格）：** 拒絕型 hook 以 `Bash(rm *)` 把關時，`bash -c`、`eval`、絕對路徑可繞過；寫錯的 `if` 讓拒絕型 hook 靜默失效。建議 ommd 至少在啟動時對無法解析的 `if` 印警告。
- D-405 第一步（帶 `if` 的 hook 不能核准）不受本節影響。
- **PM 裁決（2027-01-01）：**
  1. 比對照上表（含拒絕型 hook 的 `bash -c`、`eval`、絕對路徑不命中）。`if` 是篩選器、不是安全邊界；要硬性阻擋用 `permissions.deny`。`docs/usage.md` 寫明。
  2. 無法解析而永不執行的 `if` 字串：啟動時印警告（只加訊息，不改行為）。
  3. 非字串的 `if`：**只略過該 hook 並警告，同檔其他設定照常載入**（ommd 自訂；安全理由：整份不載入會丟掉 `deny` 規則與沙箱設定）。
- AC-D405-04：settings 含 `"if": 1` 的 hook 與 `deny` 規則 → 有警告，`deny` 仍生效。
- AC-D405-01：`if:"Bash(npm test *)"` 的拒絕 hook：`cd x && npm test`、`FOO=1 npm test` 被擋；`echo "npm test"` 不觸發。
- AC-D405-02：同一 hook 遇未閉合引號的命令 → 觸發。
- AC-D405-03：`Stop` hook 帶 `if` → 不執行；拿掉 `if` → 執行。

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
  - `--permission-prompt-tool` 再改寫參數時不重跑 hook（照 CC），既有的 deny 重驗（D-148）保留。
FR-004-10（D-196）**多個 hook：** 每個 hook 都收到原始參數，全部執行完才合併，不因先出現 `deny` 而略過後面的 hook。
  - 決策取 `deny`＞`defer`＞`ask`＞`allow`＞沒有決策，與 REQ-169 FR-169-11 一致。同為最嚴格時，理由取設定順序的第一個。
  - `updatedInput` 不互相合併：先取決策與合併結果相同的 hook，沒有才取其他 hook；同類有多個時取設定順序的最後一個。CC 取最後完成者，結果隨執行時間改變；固定順序為 **ommd 自訂**。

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

# 相依
- D-196 相關：REQ-145（hook 失敗與 `onFailure`）、REQ-153 與 REQ-289（權限判定）、REQ-169（`defer`、合併優先序）、REQ-305（HTTP hook）、REQ-307（詢問畫面）
- 外掛程式腳本執行環境（必須能夠安全地執行自定義腳本）
- 事件系統（必須能夠在適當的點觸發註冊的 hooks）
- 上下文管理系統（必須能夠將相關資訊傳遞給 hooks）
- 安全沙盒（必須確保 hooks 執行不會對系統造成威脅）

# 建議里程碑
M2 - 這是一個擴充功能，建議在核心功能穩定後添加

# 開放問題
- **OQ-1（已裁決，PM 2026-12-23，D-196）：保留 `deny` 的寬鬆解析，只限 `deny`。** 接受大小寫不同的 `DENY`、沒有或錯誤的 `hookEventName`、JSON 前後夾雜文字；CC 都不採用，會照常執行。這是與 CC 的例外，理由：改成照 CC 會讓目前擋得住的把關 hook 無聲失效。以寬鬆方式採用時，每個 hook 每個會話警告一次，指出不符的地方，並說明 Claude Code 不會採用。合併時視同一般 `deny`。頂層 `block` 是新支援的寫法，照 CC 嚴格解析。驗收：四種寫法在 bypassPermissions 都未執行，且各有一次警告。
- 官方文件中描述的具體 hook 類型和觸發時機是什麼？
- 應該提供什麼樣的介面來註冊和管理 hooks？
- hooks 應該能夠訪問哪些類型的上下文資訊？
- 是否應該支援異步 hooks 執行？
- 應該如何處理 hooks 的依賴管理和版本控制？

# 變更紀錄
- 2026-12-22：新增 FR-004-06、AC-004-05（hook 逾時，D-112；PM 指示）。
- 2026-12-23：新增 FR-004-07～10、AC-004-06～08、OQ-1 與 CC 2.1.357 實測：PreToolUse 的決策輸出、判定順序與 `updatedInput`（SA，D-196）。同日 PM 採用：OQ-1 保留 `deny` 的寬鬆解析並加警告；FR-004-10 多個 `updatedInput` 取設定順序的最後一個，核准為 ommd 自訂。

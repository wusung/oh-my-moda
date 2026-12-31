# 權限與政策判斷入口盤點

架構師，2027-01-01。實測用部署版 `b696c428b`，在斷網的 bwrap 沙盒內以假家目錄、假金鑰與本機 stub 執行。

- 工具端：`probe.py`、`probe2.py`、`run.sh`，輸出在 `out-main.gb696c428b/`。
- 模型與 managed 端：`model/`。
- 「已重現」表示有只差一個條件的對照；「讀碼」表示沒有執行。
- 程式路徑省略 `oh-my-moda/crates/oh-my-moda-` 與 `src/`。

## 1. 結論

**模型呼叫工具的路徑大致健全。** 主對話、子代理、背景命令、hook 核准、`--resume`、MCP 都走同一個判斷 `gate_target`／`gate_sync`（`agent/loop_/tool_permission.rs`）。

**缺口集中在三類：**

1. **使用者輸入、不經模型的執行：** 技能腳本、`/run`、狀態列命令，各自直接啟動程式。
2. **模型名稱在多處各自決定：** 有的查政策，有的不查，有的查了沒有正規化的名稱。
3. **managed 檔讀不到時：** 只有權限與 MCP 會收緊，hook 與模型政策反而放寬。

| # | 缺口 | 嚴重度 | 證據 | 狀態 |
|---|---|---|---|---|
| A1 | 附腳本的技能不經任何判斷就執行 | 高 | 已重現 | 已通知，pm 立案中 |
| A2 | managed 檔損毀時 `allowManagedHooksOnly`、`deniedModels` 失效 | 高 | 已重現 | 已通知，pm 立案中 |
| A3 | 取不到模型清單時，代理檔的模型不受政策限制 | 高 | 已重現 | D-411 已列；**`availableModels` 也被繞過，D-411 沒有涵蓋** |
| B1 | 代理定義刪除後，`--continue` 還原的模型不查政策 | 中 | 已重現 | 同 A3 |
| B2 | `auto-mode critique` 不查政策 | 中 | 已重現 | **新** |
| B3 | `--remote-control` 伺服器不查政策 | 中 | 已重現 | **新** |
| B4 | Agent 工具 `model: "opus"` 以別名比對，`deniedModels` 擋不住實際的模型 | 中 | 已重現 | **新** |
| B5 | `fallbackModel: ["moda/m1"]` 繞過 `deniedModels` | 中 | 已重現 | 與 D-411 的 `moda/` 前綴同一根因 |
| B6 | 狀態列命令不受 `disableAllHooks`、`allowManagedHooksOnly` 限制 | 中 | 已重現 | **新** |
| B7 | `/run` 不受 `deny` 與沙箱限制 | 中 | 已重現 | **新**，需 pm 決定 |
| V1 | `OMMD_MODEL` 不受 `availableModels` 限制 | 中 | 已重現 | **新**，需 pm 決定，見 `docs/architecture/MODEL-ALLOWLIST/design.md` |
| V2 | 使用者的別名變數可擴大 `availableModels` 的家族條目 | 中 | 已重現 | **新**，同上 |
| C1 | `/goal` 評估器與安全機制的替代模型不查政策 | 低 | 讀碼 | 後者已在 D-411 |
| C2 | managed 寫了未實作的鍵，沒有任何提示 | 低 | 已重現 | **新** |
| C3 | `deny` 寫 `mcp__<伺服器>` 時，MCP 資源工具可能仍能讀該伺服器 | 低 | 讀碼，未查 CC | **新** |

## 2. 工具執行路徑

### 2.1 實測矩陣

設定為 `allow: ["Bash"]`、`deny: ["Bash(touch *)"]`，以 `-p` 執行；標「不設 allow」的列由 hook 或核准工具放行。

| 路徑 | 一般命令（對照） | `deny` | 寫受保護路徑 | 刪除家目錄 |
|---|---|---|---|---|
| 主對話 | 執行 | 擋 | 擋 | 擋 |
| 主對話，bypass | 執行 | 擋 | 執行（規定如此） | 擋 |
| 子代理 | 執行 | 擋 | 擋 | 擋 |
| 背景命令 | 執行 | 擋 | 擋 | 擋 |
| `PreToolUse` 核准（不設 allow） | 執行 | 擋 | 擋 | 擋 |
| `PreToolUse` 改寫命令 | 執行 | 擋 | 擋 | 擋 |
| `PermissionRequest` 核准（不設 allow） | 執行 | 擋 | 執行（規定如此） | 擋 |
| `PermissionRequest` 改寫命令（不設 allow） | 執行 | 擋 | 執行（規定如此） | 擋 |
| `--permission-prompts auto`（不設 allow） | 執行 | 擋 | 執行 | 擋（註 1） |
| 同上，managed 停用 bypass | 擋 | 擋 | 擋 | 擋 |
| 技能內嵌命令，使用者輸入 | 執行 | 擋 | 擋 | 擋 |
| 技能內嵌命令，模型呼叫 | 執行 | 擋 | 擋 | 擋 |
| `--permission-prompt-tool` 改寫命令（不設 allow） | 執行 | 執行（註 2） | 執行（註 2） | 擋（註 1） |
| **附腳本的技能** | 執行 | **執行** | **執行** | 擋（註 1） |

註 1：核准工具與 `auto` 兩列已確認是執行時的 `rm` 防護（REQ-328）擋下，不是權限判斷；技能腳本那一列沒有確認由哪一層擋下。`auto` 核准刪除工作目錄是 D-387。

註 2：sa 先前實測 Claude Code 的結果相同，屬既定行為（D-222），不是缺口。

### 2.2 各入口

| 入口 | 判斷位置 | 經過共同判斷 | 缺口 |
|---|---|---|---|
| 主對話、子代理、背景命令 | `agent/loop_/tool_call.rs` → `registered_target_gate` | 是 | 無 |
| 串流時的提早判斷 | `agent/loop_/streaming.rs` → `prepared_gate` | 是，同一個函式 | 無（讀碼） |
| `PreToolUse` hook | 改寫後的參數才判斷；核准不能放寬 `deny` 與受保護路徑 | 是 | `if` 見 D-405，`defer` 見 D-406 |
| `PermissionRequest` hook | `agent/loop_/permission_request.rs`，改寫後重新判斷 | 是 | 無 |
| `--permission-prompt-tool` | `agent/loop_/file_gate.rs` `check_before_run` | 部分：改寫後的檔案工具重驗 `deny`，Bash 不重驗 | **既定裁決 D-222（照 CC）**，不列缺口 |
| 技能內嵌命令 | `agent/loop_/skill_shell.rs` `shell_refusal` → `gate_sync` | 是，不詢問 | 無 |
| **附腳本的技能** | 無（`agent/skills.rs` `execute_skill`） | **否** | **A1** |
| **`/run`** | 無（`agent/slash_commands.rs` `handle_run`） | **否** | **B7** |
| MCP 工具 | 同主對話；完全 `deny` 的工具不提供給模型 | 是（已實測） | C3 |
| `--resume` | 重新載入設定；不還原先前的權限模式 | 是（已實測：新增的 `deny` 有效，原會話的 bypass 不沿用） | 背景會話 `attach` 見 D-397 |
| `@檔案`、指示檔的 `@` 匯入 | `agent/mentions/access.rs` | 套用 `Read` 的 `deny`，連結也擋（已實測） | 無 |
| 遠端控制的工具 | `cli/remote_control/host_tools.rs` `only_ask`，清空 allow，逐次由本機核准 | 是 | 無（讀碼） |
| 遠端控制的斜線命令 | `cli/remote_control/slash.rs` 白名單 | 不執行程式 | 無（讀碼） |
| **狀態列命令** | 只有資料夾信任 | **沒有 hook 政策** | **B6** |
| 外掛安裝命令 | `cli/commands/plugin/install.rs` `run_install_command`，由使用者執行 `plugin install` 觸發 | 否 | 照 REQ-121；執行前沒有顯示命令，列為觀察 |
| 設定檔與外掛的 hook | `config/settings/hook_policy.rs` | 不是工具，經 hook 政策 | A2 |

## 3. 決定模型的路徑

共同判斷是 `Settings::model_allowed`（`config/settings/provider/policy.rs:16`）。

| 入口 | 判斷位置 | 經過共同判斷 | 缺口 |
|---|---|---|---|
| `--model`、別名 | `cli/app.rs:317` | 是 | `moda/` 前綴（D-411） |
| `OMMD_MODEL`、`ANTHROPIC_MODEL`、使用者 `env` | `config/model_policy.rs:212` | 否 | D-409 |
| 設定 `model` | `config/settings/model_settings.rs:162` | 是 | 無 |
| `modelOverrides` | 無 | 否 | D-411 |
| `/model` | `cli/interactive/model_command.rs:22` | 是 | 同 `moda/` 前綴（讀碼） |
| `--fallback-model`、`fallbackModel` | `cli/setup.rs:285`、`agent/loop_/generate.rs:150` | 是，但比對未正規化的名稱 | **B5** |
| `--agent`、設定 `agent` | `cli/session_agent.rs:197` | 取得模型清單後才查 | **A3** |
| `--resume`／`--continue`，代理已刪除 | `cli/session_agent.rs:128` | 否 | **B1** |
| 子代理定義的 `model` | `agent/tool/agent/child_model.rs:47` | 是（已實測） | 無 |
| Agent 工具的 `model` 參數 | 同上 | 比對未展開的別名 | **B4** |
| 權限分類器、沙箱網路判定 | `agent/classifier.rs:123`、`agent/loop_/block_gate.rs:99` | 否 | D-411；後者為讀碼 |
| `/goal` 評估器 | `agent/goal/evaluator.rs:30` | 否 | C1；實測沒有觸發評估器 |
| 安全機制的替代模型 | `agent/loop_/generate.rs:228` | 否 | C1 |
| `auto-mode critique` | 無（`cli/commands/auto_mode/critique.rs:19`） | 否 | **B2** |
| `--remote-control` | 無（`cli/remote_control/host_tools.rs:47`） | 否 | **B3** |
| `--bg`、`respawn`、`attach` | 重新啟動 ommd，走啟動檢查 | 是（讀碼） | 無 |
| 壓縮、`/code-review` | 沿用會話模型 | 隨會話（讀碼） | 無 |
| 技能 `model`、串流的 `set_model`、prompt 型 hook、子代理模型環境變數 | 沒有實作 | — | 實作時要接共同判斷 |

## 4. 供應商、端點與 managed 設定

**供應商與端點沒有發現缺口（全部是讀碼）。** 端點與憑證各由單一函式決定；專案層不能定義供應商，不能以 `model`、`fallbackModel` 或代理檔更換供應商；未信任的資料夾指定端點時不送金鑰。

| managed 項目 | 讀取位置 | 結論 |
|---|---|---|
| 檔案位置 | `config/managed_path.rs:19` | 單一函式；系統檔存在時忽略環境變數 |
| 各種載入方式、`--safe-mode`、`--bare` | `config/settings.rs:259`～`270` | 都會載入 managed（讀碼） |
| `disableBypassPermissionsMode`、`disableAutoMode` | `config/permission_gate.rs`，啟動與每次判斷都套用 | 旗標不能繞過（`--permission-prompts auto` 已實測） |
| MCP 允許與封鎖 | `config/denied_mcp.rs` 等三處 | 都經過；檔案損毀時不啟動 MCP（已實測） |
| hook 政策 | `config/settings/hook_policy.rs` | 損毀時失效（**A2**）；狀態列不受限（**B6**） |
| 模型政策 | `config/settings/merge.rs:57` | 損毀時失效（**A2**） |
| `allowManagedPermissionRulesOnly`、`strictKnownMarketplaces` | 沒有實作 | 沒有提示（**C2**） |

## 5. 缺口的重現與修法建議

### A1 附腳本的技能

- **重現：** 專案設定 `skills.paths: ["<專案>/sk"]`，`sk/sc/` 內有 `SKILL.md` 與 `run.sh`。執行 `ommd -p "/sc"`，腳本執行。managed 設 `disableSkillShellExecution`、`deny: ["Bash"]` 或「沙箱必須可用」都擋不住；同樣設定下，內嵌命令的技能三種都擋下。
- **限制條件：** 要由使用者輸入技能名稱；模型的 `Skill` 工具只載入文字，不執行腳本。互動模式要先信任資料夾，`-p` 不需要。
- `deny: ["Skill"]` 對兩種技能都無效；它只限制模型呼叫，不列為缺口。
- **修法建議：** 照內嵌命令的規則執行：套用同一個 `shell_not_run`，再以腳本路徑走 `shell_refusal`，並在 `invoke_fenced` 內執行，才有沙箱。
- **替代方案：** 移除腳本執行，只載入文字；`.claude/skills` 的技能已經是這樣。做法較簡單，但會影響使用這項功能的外掛，由 pm 決定。

### A2 managed 檔損毀

- **重現：** managed 檔含 `allowManagedHooksOnly` 與 `deniedModels: ["m1"]`，把檔尾截斷。只印警告，`m1` 送出，使用者的 `UserPromptSubmit` hook 執行。完整的檔兩者都擋下。
- **修法：** 啟動中止、結束碼 1，指出檔案路徑。REQ-167 OQ-1 已這樣裁決，CC 也是。
- **要一併修訂 REQ-115：** 它把「ommd 可啟動但沒有 MCP」記為與 CC 的已知差異，兩份條文互相矛盾。
- `deniedModels` 寫成字串時視為沒設，是 FR-175-01 的現行規定。建議 pm 一併檢討。

### A3、B1～B5 模型政策

**D-411 的「送出前單一把關、只查封鎖」方向正確，但有兩點要補：**

1. **允許清單也要有單一把關。** A3、B1、B2 連 `availableModels` 都繞過，只查封鎖修不到。但送出前不能直接套用允許清單，因為未開 `enforceAvailableModels` 時，預設模型不在清單內仍可使用（FR-175-07）。
2. **把關必須放在所有請求都會經過的模型用戶端**，不可放在主迴圈，否則 B2 與分類器仍在外面。

建議由一個函式把「名稱與來源」換成「可送出的模型」，來源分為預設、明確指定、代理、備援、內部用途；允許清單依來源判斷，封鎖一律判斷。建立模型用戶端只接受這個結果的型別，漏查的入口就無法編譯。

### B6 狀態列

- **重現：** 專案層 `statusLine` 執行 `touch`；managed 設 `disableAllHooks` 或 `allowManagedHooksOnly`，命令仍執行。信任詢問回答前不會執行。
- **修法：** 照 REQ-167 記錄的 CC 行為，只採用 managed 的 `statusLine`。該 REQ 的 OQ-3 當時因 ommd 沒有狀態列而延後，現在條件已成立，需要補條文。

### B7 `/run`

- **重現：** managed 設 `deny: ["Bash"]` 或「沙箱必須可用」，互動模式輸入 `/run touch ran`，命令執行。
- **判斷：** 命令由使用者自己輸入，使用者也能在另一個終端機執行，所以不是提權。但管理者會預期「沙箱必須可用」對 ommd 執行的所有命令有效。
- **修法建議：** `deny` 與沙箱照套，不詢問。CC 沒有 `/run`，對應的是 `!` 模式；**CC 的 `!` 如何處理沒有實測，請 sa 先查。**

### C2、C3

- **C2：** managed 含未實作的已知鍵時，啟動印一行警告，`doctor` 也列出。
- **C3：** `ReadMcpResourceTool`、`ListMcpResourcesTool` 以自己的名稱判斷，讀碼沒有看到比對伺服器的 `deny`。請 sa 實測 CC 後再決定。

## 6. 防止再發生

近日的缺陷都是新入口忘記呼叫共同判斷。靠審查不容易發現，建議加機械檢查，擴充既有的 `module_lint.py`，以白名單列出允許的呼叫位置：

| 呼叫 | 目前合法的位置 |
|---|---|
| 工具的 `invoke`、`invoke_approved` | `file_gate.rs`、`skill_shell.rs`、`file_access.rs` 與工具本身 |
| 啟動子行程（`sensitive_command`、`sensitive_tokio_command`、`Command::new`） | 現有位置逐檔列出，並寫明理由 |
| `Settings::load*` | `setup.rs` 與只讀的子命令 |
| 建立模型用戶端 | `build_model` 與第 5 節的單一函式 |

新增位置時必須修改白名單，審查者就會看到。再把 `probe.py` 的矩陣改寫成整合測試：每條路徑都跑「對照、`deny`、受保護路徑、關鍵刪除」。新增執行路徑時加一列即可。

具體規則、初始清單與測試設計見 `callsites.md`。

## 7. 沒有驗證的部分

- 矩陣只測 Bash；檔案工具只測了 `@` 引用。`Write`、`Edit`、`NotebookEdit` 是讀碼。
- `ommd agent-prompt`、遠端控制的工具、背景會話、`/model` 是讀碼。
- `auto` 模式的分類器放行、`acceptEdits`、worktree 隔離沒有列入矩陣。
- 刪除只測了家目錄；工作目錄見 D-387、D-388。
- macOS 與 Windows 沒有測。
- 部署版之後，main 在本報告重點檔案的改動只有 `SessionEnd` hook 的兩個檔。

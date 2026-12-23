# 功能說明
**狀態：** 2026-12-24 SA 巡檢修訂，增列 FR-076-08～10、AC-076-07～13，PM 已採用（fd41b3b76）。

Status line 是 Claude Code 提示框下方的一行（或多行）自訂狀態列。使用者提供一個 shell 命令/腳本；Claude Code 以 JSON（stdin）傳入會話狀態，腳本的 stdout 即顯示內容。用於持續展示 context 用量、成本、git 狀態、模型、限額等資訊。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/statusline（2026-12 擷取）：
- 設定方式：`~/.claude/settings.json` 或專案 `.claude/settings.json` 的 `statusLine` 欄位：`{ "type": "command", "command": "<script 或 inline 命令>", "padding": 2, "refreshInterval": N, "hideVimModeIndicator": true }`；`padding`（額外水平間距，預設 0）；`refreshInterval`（除事件觸發外每 N 秒重跑，最小 1；未設定則僅事件觸發）；`hideVimModeIndicator` 隱藏內建 `-- INSERT --`。{: .doc}
- `/statusline <自然語言描述>`：自動產生腳本至 `~/.claude/` 並更新設定；`/statusline delete|clear|remove` 可移除。{: .doc}
- 腳本於本機執行、不消耗 API token；輸出可多行、可含 ANSI 色碼與 OSC 8 超連結；不支援的終端機退回純文字。終端寬度由環境變數 `COLUMNS` / `LINES` 傳入（建議保留 4 欄+ padding 避免被 `…` 截斷）。{: .doc}
- 觸發時機：會話開始（含 resume）、新 assistant 訊息、`/compact` 完成、permission mode 變更、vim mode 切換、設定中 `command` 變更（立即、跳過 debounce）、`refreshInterval` 到期、rate-limit 視窗 `resets_at` 到點、prompt cache `expires_at` 到點。更新以 300ms debounce 合併；新事件在腳本執行中時取消舊執行。{: .doc}
- stdin JSON 頂層欄位（節錄）：`model.id`/`model.display_name`、`cwd` 與 `workspace.current_dir`（偏好後者）、`workspace.project_dir`、`workspace.added_dirs[]`、`workspace.git_worktree`、`workspace.repo.{host,owner,name}`、`cost.total_cost_usd`、`cost.total_duration_ms`、`cost.total_api_duration_ms`、`cost.total_lines_added/removed`、`context_window.{total_input_tokens,total_output_tokens,context_window_size,used_percentage,remaining_percentage,current_usage}`、`exceeds_200k_tokens`、`effort.level`、`thinking.enabled`、`rate_limits.five_hour.*`、`rate_limits.seven_day.*`、`rate_limits.spend_limit.*`（需 gateway）、`prompt_cache.*`、`fast_mode`、`session_id`、`session_name`、`prompt_id`、`transcript_path`、`version`、`output_style.name`、`vim.mode`、`agent.name`、`pr.number`/`pr.url`/`pr.review_state`/`pr.kind`、`worktree.{name,path,branch,original_cwd,original_branch}`。{: .doc}
- 停用方式：`/statusline`（請其清除）或手動刪除 `statusLine` 欄位。{: .doc}

# 現況（2026-12-24 核對）
兩輪對話，stub 每輪回報 `input_tokens` 1000、`cache_creation_input_tokens` 200、`cache_read_input_tokens` 500、`output_tokens` 20。輸出存於 `sa-tmp/patrol-1224/p1-cc.txt`、`p1-om.txt`：

| 項目 | CC 2.1.357 | ommd 0.10.0-rc.6 |
|---|---|---|
| 第 1、2 輪後的 `total_input_tokens` | 1700、1700 | 5、10 |
| 第一次回應前的 `used_percentage`、`remaining_percentage` | `null`、`null` | 0、100 |
| `prompt_id`、`effort`、`thinking`、`fast_mode`、`prompt_cache`、`workspace.repo` | 有 | 沒有 |
| 沒有會話名稱時的 `session_name` | 省略 | `null` |
| `hook_event_name` | 沒有 | `Status` |

- **token 數是累加的，不是目前的上下文用量。** main 已由 D-081 改用 API 回報值（aa1b6454d），但 `crates/oh-my-moda-cli/src/statusline/payload.rs` 的 `count_history` 仍把每輪相加。API 的 `input_tokens` 本來就包含先前的對話，因此輪數愈多，高估愈多，`used_percentage` 會提早到 100，`exceeds_200k_tokens` 也會誤報。
- `workspace.added_dirs` 固定為空陣列。快取 token 固定為 0：`oh_my_moda_model::traits::Usage` 沒有這兩個欄位。
- `cost.total_lines_*` 固定為 0，已由 D-090 處理。

# 使用者故事
作為開發者，我希望在終端機常駐顯示目前模型、context 用量、成本與 git 分支，隨手掌握會話狀態，而不必切換視窗或打斷工作。

# 功能需求 (FR)
- FR-076-01：系統必須支援 `statusLine` 設定（type=`command`、command、padding、refreshInterval、hideVimModeIndicator），於使用者級與專案級 settings 生效。
- FR-076-02：系統必須以 JSON 經 stdin 將完整會話狀態傳給 statusLine 命令，欄位如上；缺值欄位以 `null`/缺席表示，腳本不得因此崩潰。
- FR-076-03：脚本 stdout 必須原樣渲染於專屬列（支援多行、ANSI 顏色、OSC 8 連結）；stderr 不顯示於狀態列、僅留作偵錯。
- FR-076-04：更新觸發必須包含：會話開始、新 assistant 訊息、compact 完成、permission/vim mode 變更、command 變更（立即）、refreshInterval 到期、rate-limit `resets_at` 到點、cache `expires_at` 到點；且以 300ms debounce 合併，執行中再次觸發則取消舊執行。
- FR-076-05：`/statusline <描述>` 必須能產生腳本並寫入設定；`/statusline delete|clear|remove` 必須移除 `statusLine` 設定。
- FR-076-06：statusLine 命令不得在請求路徑上同步阻塞 API 呼叫；執行逾時（建議 5 秒）須終止並保留上一次輸出。
- FR-076-07：`COLUMNS`/`LINES` 必須注入執行環境，且每次執行更新。

- **FR-076-08 上下文用量：** `context_window` 以主對話**最近一次** API 回應計算，不累加，不含子代理。
  - `total_input_tokens` = `input_tokens` + `cache_creation_input_tokens` + `cache_read_input_tokens`。`total_output_tokens` 為該次回應的輸出。`current_usage` 為四個原始欄位。
  - `used_percentage` = `total_input_tokens` 除以自動壓縮視窗（REQ-310、REQ-094 的訂正）；自動壓縮關閉時除以 `context_window_size`。`remaining_percentage` = 100 − `used_percentage`。（文件）
  - 第一次回應前：兩個 total 為 0，`current_usage` 與兩個百分比為 `null`。`/compact` 後到下一次回應前，`current_usage` 為 `null`。
  - `exceeds_200k_tokens` 以同一次回應的輸入、快取與輸出總和判斷。
  - 端點沒有回報 usage 時才用本地估算。
  - `cost.*` 維持整個會話的累計，不受本條影響。
- **FR-076-09 欄位與省略規則：** 沒有值的欄位一律**省略**，不送 `null`；`null` 只用於 FR-076-08、`prompt_cache` 中文件規定的欄位。不送 `hook_event_name`。

  | 欄位 | 內容 | 何時省略 |
  |---|---|---|
  | `session_name` | `--name`、`/rename` 或自動產生的標題 | 都沒有時 |
  | `prompt_id` | 目前訊息的 UUID，與 hooks 的 `prompt_id` 相同（REQ-309） | 第一則訊息前 |
  | `workspace.added_dirs` | `--add-dir` 等實際加入的目錄 | 不省略，沒有時為 `[]` |
  | `workspace.git_worktree` | 目前目錄所在的 linked worktree 名稱 | 主要工作樹、非 git 目錄 |
  | `workspace.repo` | 由 `origin` 解析的 `host`、`owner`、`name`；GitLab 子群組的 `owner` 含斜線。不含網址中的帳號密碼 | 沒有 `origin` |
  | `effort.level` | 會話的 effort，不含技能與子代理的暫時值 | 模型不支援 effort |
  | `thinking.enabled` | 是否啟用 thinking | 不省略 |
  | `fast_mode` | 是否啟用 fast mode；尚未支援時為 `false` | 不省略 |
  | `vim.mode` | `NORMAL`、`INSERT`、`VISUAL`、`VISUAL LINE` | 沒有啟用 vim |
  | `agent.name` | `--agent` 或設定指定的代理 | 沒有指定 |
  | `worktree.*` | `name`、`path`、`branch`、`original_cwd`、`original_branch` | 不在 worktree 會話；hook 建立的 worktree 沒有兩個分支欄位 |
  | `pr.*` | 目前分支的開啟中 PR | 沒有 PR 資料來源時 |
  | `prompt_cache` | 依 REQ-156 FR-156-13 的資料 | 第一次回應前；SA-156 合入前整個省略 |
  | `rate_limits` | 端點提供的額度 | 端點沒有提供（moda 目前屬此類） |

- **FR-076-10 取得成本：** git 與 PR 資料不得阻塞輸入或模型請求，可快取。逾時或失敗時省略該欄位。git 呼叫須遵守 D-153 的金鑰移除規則。

# 非功能需求 (NFR)
- NFR-076-01：statusLine 執行不得消耗 API token，也不得寫入會話 transcript。
- NFR-076-02：單次執行 CPU/記憶體有界（建議 timeout 5s、輸出 64KB 上限）；超限截斷並保留上次輸出，不影響 UI。
- NFR-076-03：腳本輸出含非法控制碼時必須消毒（僅允許 ANSI SGR 與 OSC 8），防止終端機注入。
- NFR-076-04：refreshInterval 的最小值為 1（秒）；小於 1 視為 1。

# 驗收條件（可測試）
- AC-076-01：設定 `statusLine.command` 為 `echo "[test]"`，啟動會話後狀態列顯示 `[test]`。
- AC-076-02：腳本 `cat` stdin 到檔案，驗證 JSON 含 `model.display_name`、`context_window.used_percentage`、`workspace.current_dir`、`session_id`、`version`。
- AC-076-03：`refreshInterval: 1` 的腳本每秒至少執行一次（以計數檔驗證）；event 觸發多次在 300ms 內合併為一次執行。
- AC-076-04：腳本 `sleep 30` 時，T+5s 後狀態列仍顯示上次輸出且 UI 不卡頓；腳本被終止。
- AC-076-05：輸出含惡意控制序列（如 OSC 52 剪貼簿寫入以外的 C0/C1）時，終端不執行該序列（被過濾）。
- AC-076-06：`/statusline delete` 後 settings 中 `statusLine` 欄位消失，狀態列恢復預設。

- AC-076-07（FR-08）：以上方「現況」的 stub 執行兩輪 → 兩輪後 `total_input_tokens` 都是 1700、`total_output_tokens` 都是 20，`current_usage` 四個欄位與 stub 相同；`cost` 為兩輪累計。
- AC-076-08（FR-08）：端點通告上下文 400,000，回報輸入總計 100,000。自動壓縮視窗 `200000` → `used_percentage` 50；關閉自動壓縮 → 25。第一次回應前兩個百分比為 `null`。
- AC-076-09（FR-08）：每輪回報輸入 90,000，共三輪 → `exceeds_200k_tokens` 為 `false`；單次回報 200,001 → `true`。`/compact` 後、下一次回應前，`current_usage` 為 `null`。子代理的請求不改變 `context_window`。
- AC-076-10（FR-09）：沒有 `--name`、不在 git 目錄、沒有 vim 與 `--agent` → JSON 沒有 `session_name`、`workspace.repo`、`workspace.git_worktree`、`vim`、`agent`、`worktree`、`pr`、`rate_limits`、`hook_event_name` 這些鍵。
- AC-076-11（FR-09）：`origin` 為 `https://user:tok@github.com/ex/repo.git` → `repo` 為 `github.com`、`ex`、`repo`，整份 JSON 不含 `tok`。`git@gitlab.com:g/sub/r.git` → `owner` 為 `g/sub`。
- AC-076-12（FR-09）：在 linked worktree 啟動 → 有 `git_worktree`，沒有 `worktree`；`--add-dir` 指定的目錄出現在 `added_dirs`；`--worktree` 會話 → 有 `worktree.*`。同一輪的 `prompt_id` 與 `UserPromptSubmit` hook 收到的相同。
- AC-076-13（FR-10）：`PATH` 中的 `git` 換成睡 10 秒的程式 → 提示框照常出現，送出訊息不延遲，JSON 沒有 git 相關欄位。

# 分批建議
| 批 | 內容 |
|---|---|
| 1 | FR-076-08、FR-076-09 的省略規則、`added_dirs`、`prompt_id`、`thinking`、`fast_mode`、`agent`、`vim`。累加錯誤建議列為缺陷，優先處理 |
| 2 | `git_worktree`、`repo`、`worktree`、FR-076-10 |
| 3 | `effort`（隨 REQ-086）、`prompt_cache`（隨 SA-156）、`pr`（ommd 有 PR 資料來源後） |

# 相依
- REQ-011-config-layers（settings.json 讀取與層級）。
- REQ-003-slash-commands（`/statusline` 作為內建指令）。
- REQ-015-add-dir（`workspace.added_dirs` 來源）。
- REQ-009-context-compaction（`/compact` 觸發更新）。
- REQ-075-output-style（`output_style.name` 欄位來源）。

# 建議里程碑
M2 — 低風險高價值的可觀測性功能；可獨立於核心 agent 迴圈實作與驗證。

# 開放問題
- ommd 是否採用與 Claude Code 相同的欄位名（相容現有使用者腳本），或加 `ommd.*` 命名空間？建議原樣相容。
- 腳本失敗時是否在 UI 顯示簡短錯誤徽章（如 `!`），或靜默保留舊輸出？
- Windows 支援：文件以 shell 為主，PowerShell/Git Bash 的語意差異需明定。

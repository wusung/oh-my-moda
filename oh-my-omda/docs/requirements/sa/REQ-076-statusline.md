# 功能說明
Status line 是 Claude Code 提示框下方的一行（或多行）自訂狀態列。使用者提供一個 shell 命令/腳本；Claude Code 以 JSON（stdin）傳入會話狀態，腳本的 stdout 即顯示內容。用於持續展示 context 用量、成本、git 狀態、模型、限額等資訊。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/statusline（2026-12 擷取）：
- 設定方式：`~/.claude/settings.json` 或專案 `.claude/settings.json` 的 `statusLine` 欄位：`{ "type": "command", "command": "<script 或 inline 命令>", "padding": 2, "refreshInterval": N, "hideVimModeIndicator": true }`；`padding`（額外水平間距，預設 0）；`refreshInterval`（除事件觸發外每 N 秒重跑，最小 1；未設定則僅事件觸發）；`hideVimModeIndicator` 隱藏內建 `-- INSERT --`。{: .doc}
- `/statusline <自然語言描述>`：自動產生腳本至 `~/.claude/` 並更新設定；`/statusline delete|clear|remove` 可移除。{: .doc}
- 腳本於本機執行、不消耗 API token；輸出可多行、可含 ANSI 色碼與 OSC 8 超連結；不支援的終端機退回純文字。終端寬度由環境變數 `COLUMNS` / `LINES` 傳入（建議保留 4 欄+ padding 避免被 `…` 截斷）。{: .doc}
- 觸發時機：會話開始（含 resume）、新 assistant 訊息、`/compact` 完成、permission mode 變更、vim mode 切換、設定中 `command` 變更（立即、跳過 debounce）、`refreshInterval` 到期、rate-limit 視窗 `resets_at` 到點、prompt cache `expires_at` 到點。更新以 300ms debounce 合併；新事件在腳本執行中時取消舊執行。{: .doc}
- stdin JSON 頂層欄位（節錄）：`model.id`/`model.display_name`、`cwd` 與 `workspace.current_dir`（偏好後者）、`workspace.project_dir`、`workspace.added_dirs[]`、`workspace.git_worktree`、`workspace.repo.{host,owner,name}`、`cost.total_cost_usd`、`cost.total_duration_ms`、`cost.total_api_duration_ms`、`cost.total_lines_added/removed`、`context_window.{total_input_tokens,total_output_tokens,context_window_size,used_percentage,remaining_percentage,current_usage}`、`exceeds_200k_tokens`、`effort.level`、`thinking.enabled`、`rate_limits.five_hour.*`、`rate_limits.seven_day.*`、`rate_limits.spend_limit.*`（需 gateway）、`prompt_cache.*`、`fast_mode`、`session_id`、`session_name`、`prompt_id`、`transcript_path`、`version`、`output_style.name`、`vim.mode`、`agent.name`、`pr.number`/`pr.url`/`pr.review_state`/`pr.kind`、`worktree.{name,path,branch,original_cwd,original_branch}`。{: .doc}
- 停用方式：`/statusline`（請其清除）或手動刪除 `statusLine` 欄位。{: .doc}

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

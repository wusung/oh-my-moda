# 功能說明
Agent view（`claude agents`）是管理背景會話（background sessions）的終端機介面：單畫面列出所有背景會話及其狀態（執行中／等待輸入／已完成），支援派發新任務、查看輸出、附加、釘選、重新命名、篩選與群組切換。與 CLI 子命令（`claude agents|attach|logs|stop|rm|respawn`，見 REQ-062）互補：本 REQ 規範互動式 TUI 與會話生命週期，REQ-062 規範指令列介面。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/agent-view（2026-12 擷取）：
- 開啟方式：終端機執行 `claude agents`（該目錄需已取得 workspace trust）；會話內按 `←`（空提示時）將當前會話背景化並開啟 agent view；或 `/config defaultToAgentsView=true` 後裸 `claude` 直接進入；`Esc` 回到 shell。{: .doc}
- 列表欄位：狀態圖示（如 `✽` 執行中／`✻` 等待輸入）、名稱（可 `Ctrl+R` 改名）、模型產生的任務摘要、建立時間、連結的 PR/MR（`#1234` GitHub、`!1234` GitLab）。{: .doc}
- 分組：`Pinned`、`Ready for review`、`Needs input`、`Working`、`Completed`（過多時摺疊）；`Ctrl+S` 在「依狀態」與「依目錄」間切換分組。{: .doc}
- 操作鍵：`Enter` 派發／附加、`Space` peek（不附加查看最近輸出）、`Ctrl+T` 釘選（idle 不停止）、`Ctrl+R` 改名、`Ctrl+X` 停止（2 秒內再按刪除）、篩選語法 `a:`/`s:`/`n:`（如 `s:blocked`）。{: .doc}
- 進階鍵位（keybindings 的 Agents context）：`Ctrl+S` 切換分組、`Ctrl+T` pin、`Ctrl+F` 依名稱尋找（v2.1.288+）、`Ctrl+R` rename、`Ctrl+↑`/`Ctrl+↓` 跳群組標題（v2.1.288+）。{: .doc}
- 背景會話由 supervisor 行程管理，重啟後自動重連；閒置約 1 小時後自動停止（除非 pinned）；預設在隔離的 git worktree 中編輯檔案（可用 `worktree.bgIsolation: "none"` 停用）。{: .doc}
- `claude agents` 旗標：`--cwd <path>`、`--json`、`--permission-mode <mode>`、`--model <name>`、`--effort <level>`、`--agent <name>`。`--json` 供腳本消費。{: .doc}
- 通知：會話需要輸入或完成時，終端機發出通知。{: .doc}
- `/config defaultToAgentsView=true` 可設為預設進入 agent view。{: .doc}
- Attach 後 detach：`←` 或 `Ctrl+Z`。{: .doc}

# 使用者故事
作為同時推進多個任務的開發者，我希望在單一畫面派發與監看多個背景會話（bug 修復、PR review、除錯），有輸入時被通知、能 peek 輸出、能釘選重要會話，而不是自己開多個終端機輪詢。

# 功能需求 (FR)
- FR-084-01：系統必須實作 `claude agents` TUI：列出所有背景會話並依狀態分組（pinned/review/needs input/working/completed，completed 過多時摺疊），並顯示名稱、狀態圖示、摘要、時長、PR/MR 連結。
- FR-084-02：輸入框派發：在 agent view 輸入文字並按 `Enter` 必須建立新背景會話（預設模型與當前設定/`--model`/`--permission-mode`/`--effort`/`--agent`），並出現在清單中。
- FR-084-03：`Enter`/`→` 附加至會話；`←`/`Ctrl+Z` 卸離並回到 agent view；附加期間可完整互動（如 `/model`）。
- FR-084-04：`Space` peek：顯示最近輸出而不附加；`Ctrl+T` 釘選切換（釘選會話閒置不自動停止）；`Ctrl+R` 改名（名稱持久化）。
- FR-084-05：`Ctrl+X` 停止選中會話；2 秒內再按 `Ctrl+X` 刪除會話（含其 worktree？否——worktree 清理由 rm 語義處理，見 REQ-062）。
- FR-084-06：篩選：`a:`／`s:`／`n:` 前綴過濾；`Ctrl+S` 切換依狀態/依目錄分組；`Ctrl+F` 依名稱尋找（v2.1.288+ 行為）。
- FR-084-07：`--json` 必須輸出機器可讀的會話清單（id、name、status、cwd、created、PR 連結），供腳本消費；`--cwd` 限定範圍；`--permission-mode`/`--model`/`--effort`/`--agent` 設定新背景會話預設值。
- FR-084-08：背景行程的常駐、等待核准、狀態、接回與閒置停止，以 REQ-036 FR-036-11～20 為正本（D-120）；本條只新增 worktree、釘選與跨重啟重連。背景會話預設在隔離 worktree 中工作；`worktree.bgIsolation: "none"` 可停用；會話跨程序重啟存活（supervisor 重連），閒置逾時（約 1 小時）自動停止，pinned 除外。
- FR-084-09：會話需要輸入或完成時必須發出終端機通知；`←`（空提示）必須能從會話內直接進入 agent view。
- FR-084-10：`/config defaultToAgentsView=true` 時，裸 `claude` 直接進入 agent view。

# 非功能需求 (NFR)
- NFR-084-01：會話數 ≥ 50 時，列表渲染與篩選延遲 < 100ms；`--json` 輸出必須為合法 JSON（禁止混入 UI 裝飾）。
- NFR-084-02：背景會話不得因 TUI 關閉而終止；supervisor 崩潰時新啟動的 `claude agents` 必須能重建狀態（以持久化的會話記錄為準）。
- NFR-084-03：刪除會話必須二次確認（雙 `Ctrl+X`），且不得刪除未確認的會話資料。
- NFR-084-04：agent view 不得改變既有會話的 context 或權限狀態；附加僅是顯示/輸入轉發。

# 驗收條件（可測試）
- AC-084-01：`claude agents --json` 輸出可被 `jq` 解析，含至少 id/name/status/cwd 欄位；啟動兩個 `claude --bg "task"` 後清單含兩者。
- AC-084-02：agent view 中輸入 `fix tests` + Enter 後，新會話出現在 Working 群組且開始執行。
- AC-084-03：對某會話按 `Ctrl+T` 後 kill 其 idle 計時器（模擬），超過 1 小時不被自動停止；未 pin 者被停止。
- AC-084-04：`Ctrl+R` 改名後，重啟 `claude agents`，名稱保留。
- AC-084-05：`Ctrl+X` 一次顯示停止提示，2 秒內再按一次後會話自清單消失且進程終止。
- AC-084-06：`/config defaultToAgentsView=true` 後裸 `claude` 直接進入 agent view；`Esc` 回到 shell。
- AC-084-07：會話需要權限確認時，未附加的使用者在終端機收到通知；`Space` peek 顯示等待內容。

# 相依
- REQ-036-background（背景行程生命週期、狀態與接回機制的正本；本 REQ 是其上的介面）。
- REQ-062-background-session-commands（`agents/attach/logs/stop/rm/respawn` 指令面；本 REQ 為其 TUI 對應物，行為須一致）。
- REQ-006-subagents、REQ-061-fork-session（背景會話的 fork 語義）、REQ-040-from-pr（PR/MR 連結資料源）。
- REQ-011-config-layers（`defaultToAgentsView`、`worktree.bgIsolation`）。
- REQ-038-fork-session / worktree 機制（背景隔離）。
- REQ-078-keybindings（Agents context 的按鍵自訂）。

# 建議里程碑
M2 — 多代理並行是 oh-my-moda 核心場景之一；建議與 REQ-062、worktree 隔離同批交付，共享 supervisor 實作。

# 開放問題
- ommd 的「背景會話」儲存位置與清理策略（沿用 Claude Code 預設 ~/.claude 還是獨立目錄）？
- supervisor 常駐程序的生命週期管理（誰啟動、如何升級、與 ommd 更新的互動）？
- 與 Herdr 的 pane/tab 模型如何對齊（agent view 列出 ommd 背景會話 vs Herdr 管理的 moda 會話，兩套會話是否互通）？
- `claude --bg` 的 flag 面（`--bg` 本身）不在本 REQ。——已解決：正本為 REQ-036（D-118）。

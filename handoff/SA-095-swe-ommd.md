*** Begin File ***
**Task ID:** SA-095-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-094 (REQ-074 checkpointing/rewind) 試跑閒置超過 10 分鐘，ommd 僅讀取原始碼探索，未改任何檔案、未產出 AC 對照結論（git log main..HEAD 無輸出、status 無變更）。接續派下一個 Pending 任務 SA-095（REQ-075 output style）給 swe-ommd 試跑驗證。
**Scope:** ommd output style 功能：內建 Proactive、Concise、Explanatory、Learning 四種風格＋Default、`/output-style [style]` 指令、自訂風格檔載入（~/.claude/output-styles/、專案 .claude/output-styles/、managed policy、plugin output-styles/）、frontmatter 欄位（name/description/keep-coding-instructions/force-for-plugin）、outputStyle 設定欄位、風格切換範圍（主對話＋fork，不影響 subagent）。
**REQ:** docs/requirements/sa/REQ-075-output-style.md（FR-075-01~07、NFR-075-01~03、AC-075-01~06）
**Acceptance Criteria:** AC-075-01~06（見 REQ-075）：/output-style concise 後下一則回應 ≤3 句且無前言，outputStyle 寫入 .claude/settings.local.json；outputStyle 值不符時退回 Default；自訂風格 terse.md 在 /output-style 列表出現；frontmatter 未知欄位靜默忽略、YAML 語法錯誤仍能載入；切換到 Explanatory 後權限提示行為不變；keep-coding-instructions false 時不含內建 SWE 指令約束，true 時保留。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-095-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-095-swe-ommd.md
*** End File ***

*** Begin File ***
**Task ID:** SA-098-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-097（REQ-077 Vim mode）試跑閒置超過 10 分鐘，ommd 僅新增 settings 欄位與 vim.rs 模組但未 commit、未產出 AC 對照結論（git log main..HEAD 無輸出），試跑無結論。接續派下一個 Pending 任務 SA-098（REQ-078 Keybindings）給 swe-ommd 試跑驗證。
**Scope:** ommd keybindings 功能：`~/.claude/keybindings.json`（{ bindings: [{ context, bindings }] } + $schema/$docs）、`/keybindings` 指令產生/開啟檔案、全部 Context 與 namespace:action 動作（含 command:<name> 動態綁定 slash 指令）、null 解除綁定、保留鍵（Ctrl+C/D/M/[/I/H、Caps Lock）不可綁定並回報、熱載入（儲存後即生效，語法/語意錯誤逐條列出且僅略過該 binding）、chords（空白分隔、3 秒間隔）、文字欄位聚焦時無修飾鍵可列印字元進入文字。
**REQ:** docs/requirements/sa/REQ-078-keybindings.md（FR-078-01~08、NFR-078-01~03、AC-078-01~07）
**Acceptance Criteria:** AC-078-01~07（見 REQ-078）：綁定 ctrl+e→chat:externalEditor 後按 Ctrl+E 開啟外部編輯器不需重啟；ctrl+s→null 後 Ctrl+S 不再觸發 chat:stash；chord ctrl+k ctrl+x 在 3 秒內觸發、超過 3 秒顯示取消提示；綁定 ctrl+c→chat:submit 時啟動/解析輸出含 reserved 警告且 Ctrl+C 仍為中斷；綁定含未知 context 時該區塊略過、其餘生效、debug 輸出錯誤；ctl+k 拼錯被忽略且有警告；ctrl+ k 被解析為 chord 並警告；文字欄位聚焦時按 y 輸入字母 y 不觸發 confirm:yes、Ctrl+E 仍觸發。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-098-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-098-swe-ommd.md
*** End File *

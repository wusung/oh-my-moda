*** Begin File ***
**Task ID:** SA-097-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-096（REQ-076 Status line）試跑完成並 commit 到分支 SA-096-swe-ommd（e8c62973），cargo check 與 cargo test 無錯誤，AC-076-01~06 皆通過。接續派下一個 Pending 任務 SA-097（REQ-077 Vim mode）給 swe-ommd 試跑驗證。
**Scope:** ommd Vim 編輯模式：`editorMode: "vim"` 設定與 `/config` Editor mode 切換、INSERT/NORMAL/VISUAL 三模式切換、NORMAL 導航鍵（hjkl、w/e/b、f/t、%、gg/G 等）、編輯命令（d/c/y/s/x/dd/D/yy/Y/p/P 等）、文字物件（iw/aw 等）、VISUAL 模式操作（d/y/c/s/p/r/~/>/</J/o 等）、`vimInsertModeRemaps`（僅使用者層讀取、專案層忽略、兩字元→<Esc>、1秒判定窗口）、NORMAL 模式游標在輸入端點時 j/k/↑/↓ 瀏覽歷史、Ctrl+C 中斷不受攔截。
**REQ:** docs/requirements/sa/REQ-077-vim-mode.md（FR-077-01~08、NFR-077-01~03、AC-077-01~06）
**Acceptance Criteria:** AC-077-01~06（見 REQ-077）：設定 editorMode: vim 後 i 進 INSERT、Esc 回 NORMAL、h/j/k/l 可移動；dw/dd/ci"/viw+y 行為符合文件；vimInsertModeRemaps jj=<Esc> 生效且不殘留字元、超過 1 秒保留 jj；專案 .claude/settings.json 含 vimInsertModeRemaps 時重啟後不生效；VISUAL V 選行後 d 刪除整行、~ 切換大小寫；NORMAL 行尾按 j 瀏覽歷史、Ctrl+C 仍中斷。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-097-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-097-swe-ommd.md
*** End File *

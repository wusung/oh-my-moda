**Task ID:** SA-097
**From:** lead (wD:pT)
**To:** lead (wD:pT)
**Assignee:** lead (wD:pT)
**Background:** REQ-077-vim-mode.md（vim 編輯模式：/config Editor mode 或 editorMode:"vim"；NORMAL/INSERT/VISUAL（字元/行，無 block-wise）；導航 h/j/k/l、w/e/b、f/F/t/T、%、gg/G；編輯命令 x/dd/D/d{motion}/c{motion}/cc/s/yy/p/>>/J/u/.；文字物件 i/a+w/W/引號/括號；vimInsertModeRemaps 兩字元→Esc、1 秒窗口、僅使用者/`--settings`/managed 層、專案層忽略；j/k 在輸入端點改瀏覽歷史；FR-077-01~08、NFR-077-01~03、AC-077-01~06）已加入 `docs/requirements/sa/`，commit 1fdbf17。
**Scope:** 確認檔案存在；SA-097 已加入 backlog（Pending）。
**Acceptance Criteria:** `docs/requirements/sa/REQ-077-vim-mode.md` 存在，且 commit 1fdbf17 在 main 上。
**注意：** 相依 REQ-011-config-layers（專案層 vimInsertModeRemaps 忽略需驗證）、REQ-003-slash-commands（/config）、REQ-076-statusline（vim.mode 顯示協同）；建議 M2；vim 未啟用時不得有可測量開銷；不得攔截 Ctrl+C/Ctrl+D 等全域鍵；檔內不含 keybindings.json（另案）。
**Artifact Location:** handoff/SA-097-req-addition.md

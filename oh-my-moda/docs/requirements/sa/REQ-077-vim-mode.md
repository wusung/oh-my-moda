# 功能說明
Vim 編輯模式讓提示輸入框支援 vi 風格編輯：NORMAL/INSERT/VISUAL 模式、動作鍵（hjkl、w/e/b、f/t、%、gg/G 等）、編輯命令（d/c/y/s/x…）、文字物件（iw/aw、引號、括號）、以及 visual 選取。以 `/config` → Editor mode 或設定檔 `editorMode: "vim"` 啟用，並可用 `vimInsertModeRemaps` 將雙鍵序列對應到 Esc。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/interactive-mode#vim-editor-mode（2026-12 擷取）：
- 啟用：`/config` → Editor mode，或設定 `"editorMode": "vim"`（使用者層；設定位置見 settings 文件）。{: .doc}
- 模式切換：`Esc` 或 `Ctrl+[` 進 NORMAL；`i/I/a/A/o/O` 進 INSERT；`v` 逐字 VISUAL、`V` 逐行 VISUAL；不支援 block-wise visual（Ctrl+V）。{: .doc}
- NORMAL 導航：`h/j/k/l`、`Space`（右移）、`w/e/b`、`0/^/$`、`gg`/`G`、`f/F/t/T` 與 `;`/`,`、`%`（括號配對，需 v2.1.301+）、`/` 開啟反向歷史搜尋（同 Ctrl+R）。{: .doc}
- 編輯命令：`x`、`r`、`dd`/`D`、`dw/de/db`、`df{char}`/`dt{char}`、`dj/dk`、`dgg/dG`、`d0/c0/y0`（v2.1.281+）、`d%`（v2.1.301+）、`cc`/`C`、`cw/ce/cb`、`s`/`S`、`yy/Y`、`yw/ye/yb`、`p/P`、`>>`/`<<`、`J`、`u`、`.`。{: .doc}
- 文字物件：`iw/aw`、`iW/aW`、`i"/a"`、`i'/a'`、`i(/a(`、`i[/a[`、`i{/a{`，可與 d/c/y 組合。{: .doc}
- VISUAL 模式：`d/x` 刪除、`y` yank、`c/s` 變更、`p/P` 以 register 內容取代、`r{char}` 全取代、`~/u/U` 大小寫、`>/<` 縮排、`J` 連接、`o` 交換游標與錨點、`v/V` 切換字元/行模式或離開。{: .doc}
- `vimInsertModeRemaps`：把「兩個可列印字元」的序列對應到 `<Esc>`（如 `jj`）；`"<Esc>"` 為唯一支援目標；長度不符或目標不符的項目會被忽略；一秒內雙鍵視為映射，否則作為普通輸入；此設定僅從使用者 settings、`--settings`、managed settings 讀取，**專案層 `.claude/settings.json`／`settings.local.json` 被忽略**（防止已 checkout 的 repo 重映射按鍵）。{: .doc}
- NORMAL 模式中若游標已到輸入最前/最末端，`j/k` 與 `↑/↓` 改為瀏覽命令歷史；空提示按 `←` 可開 agent view。{: .doc}
- 提問（AskUserQuestion）的自訂答案中，`Esc` 兩次取消該問題；可用 keybindings 綁定單鍵取消。{: .doc}

# 使用者故事
作為 Vim 使用者，我希望在輸入框中以熟悉的模態編輯方式操作提示與草稿，而不必退回原始 Emacs 式快捷鍵或系統剪貼簿。

# 功能需求 (FR)
- FR-077-01：系統必須支援 `editorMode: "vim"` 設定與 `/config` Editor mode 切換；未設定時維持預設編輯器行為。
- FR-077-02：INSERT/NORMAL/VISUAL（字元與行）三模式必須如文件定義切換；不支援 block-wise（Ctrl+V）時不得誤啟用。
- FR-077-03：NORMAL 模式必須實作文件所列導航鍵（含 `%` 括號配對、`f/F/t/T` 與 `;`/`,`）。
- FR-077-04：NORMAL 模式必須實作文件所列編輯命令（`x r dd D d{motion} c{motion} cc C s S yy yw p P >> << J u .` 等）與文字物件（`i/a` + w/W/引號/括號）。
- FR-077-05：VISUAL 模式必須支援選取後 `d/y/c/s/p/r/~/>/</J` 操作與 `o` 交換游標/錨點。
- FR-077-06：`vimInsertModeRemaps` 必須僅從使用者層/`--settings`/managed 設定讀取；專案層設定必須被忽略；僅接受兩字元→`<Esc>` 映射。
- FR-077-07：雙鍵序列判定窗口為 1 秒；逾時或後接其他鍵時兩字元按原意輸入。
- FR-077-08：NORMAL 模式游標在輸入端點時，`j/k`/`↑/↓` 必須改為瀏覽歷史而非移動游標。

# 非功能需求 (NFR)
- NFR-077-01：模式狀態變更（如插入 `-- INSERT --` 指示）延遲 <50ms，不得閃爍全螢幕重繪。
- NFR-077-02：vim 層不得攔截非編輯用途的全域快捷鍵（如 Ctrl+C 中斷、Ctrl+D 退出）。
- NFR-077-03：未啟用 vim 模式時，程式碼路徑不得有可測量的額外開銷。

# 驗收條件（可測試）
- AC-077-01：設定 `"editorMode": "vim"` 後啟動，輸入 `i` 出現游標進入 INSERT，按 `Esc` 回 NORMAL；`h/j/k/l` 可移動。
- AC-077-02：`dw` 刪除一個字、`dd` 刪除一行、`ci"` 改變引號內容、`viw`+`y` 複製一個字，行為均符合文件表格。（需上層 CLI/設定層整合 NORMAL 模式 `d`/`c`/`y` 與動作鍵緩衝；本 REQ domain 引擎僅回傳 `Action::None`，上層整合為前置條件。）
- AC-077-03：`vimInsertModeRemaps: {"jj": "<Esc>"}` 時，INSERT 中輸入 `jj` 回到 NORMAL 且輸入框不殘留字元；超過 1 秒輸入仍在字元中保留 `jj`。
- AC-077-04：專案 `.claude/settings.json` 含 `vimInsertModeRemaps` 時，重啟後該映射不生效（僅使用者層生效）。
- AC-077-05：VISUAL 模式 `V` 選行後 `d` 刪除整行；`~` 切換大小寫。（需上層 CLI/設定層整合 VISUAL 行操作；本 REQ domain 引擎已實作 `visual_delete`/`visual_toggle_case`，上層整合為前置條件。）
- AC-077-06：NORMAL 且游標在行尾時按 `j` 瀏覽歷史而非停住；啟用 vim 時 Ctrl+C 仍中斷執行中操作。

# 相依
- REQ-011-config-layers（設定讀取層級；本 REQ 加入「專案層 vimInsertModeRemaps 被忽略」的驗證）。
- REQ-003-slash-commands（`/config` 選單）。
- REQ-076-statusline（狀態列可顯示 `vim.mode`，兩者協同）。

# 範圍釐清（SA-097 / PR #314 review FAIL 後補）

PR #314（head f0dbacc0）的 `vim_mode.rs` 為純 domain 引擎（oh-my-moda-ui crate）：不碰終端、不讀設定檔、無副作用。NORMAL 模式的 `d`/`r`/`y`/`c` 均回傳 `Action::None`，註解標註「需上層緩衝動作鍵」（PR.diff:340～343），完整的 `dw`/`dd`/`ci"`/`viw`+`y` 行為需由上層 CLI/設定層緩衝動作鍵並執行緩衝變動。VISUAL 行操作（`V` 選行後 `d`、`~` 切換大小寫）同樣需上層整合。

上層 CLI/設定層（`oh-my-moda-cli/src/commands/vim.rs`、`oh-my-moda-config/src/settings/vim.rs`）僅提供設定查詢與 `editorMode` 切換，**未提供** NORMAL/VISUAL 按鍵編輯行為整合。

裁決（方案 a）：本 REQ 保留 AC-077-02／AC-077-05，但明確標記為「需上層 CLI/設定層整合」。上層整合作為獨立相依任務（新 REQ），由 lead 排程；本 REQ 的 domain 引擎層可獨立驗收。

# 建議里程碑
M2 — 互動體驗向功能，與 terminal UI 層一同落地；可獨立於 agent 核心交付。

# 開放問題
- 是否需要 ex 命令（`:w`、`:q`、`:wq`）？文件未提及，預設不實作。
- `Ctrl+R` 反向搜尋在 fullscreen rendering 下的 UI 與一般模式差異如何測試？
- `d%`／`%` 需 v2.1.301+，ommd 的版本門檻策略為何？
- keybindings.json（自訂按鍵）是否一併納入本 REQ，或獨立 REQ？（文件位於 keybindings.md，本 REQ 不含）

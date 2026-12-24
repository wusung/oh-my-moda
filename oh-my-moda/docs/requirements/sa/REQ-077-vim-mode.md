# 功能說明
**狀態：** SA-097 已改判 FAIL（PM 2026-12-24），等 SA-303 合入。2026-12-24 增列現況、FR-077-09～11、AC-077-07～10 與驗收方式，PM 已採用（27f9242e6）。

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

# 現況（2026-12-24 核對）
**Vim 模式對輸入列沒有作用。** 以 PTY 送出相同按鍵，輸出存於 `sa-tmp/patrol-1224/vim-*.txt`，測試程式為 `vim.py`：

| 操作 | CC 2.1.357 | ommd 0.10.0-rc.6 |
|---|---|---|
| 啟動後的底部 | 顯示 `-- INSERT --` | 沒有 |
| `hello world`、Esc、`0`、`dw`、Enter | 送出 `world` | 送出 `hello world0dw` |
| `i`、`ab`、`jj`（使用者層對應到 `<Esc>`） | 剩 `ab`，進入 NORMAL；再按 `x` 剩 `a` | 送出 `iabjjx` |
| 對應只寫在專案層 | 不生效，`jj` 照常輸入 | 無法判定，Vim 模式沒有作用 |

- 編輯引擎 `crates/oh-my-moda-ui/src/vim_mode.rs` 沒有任何呼叫端（main，31adb4c63），且 `d`、`c`、`y`、`r`、`g` 開頭的命令只回傳 `Action::None`。
- **ommd 不讀 CC 格式的頂層 `editorMode`**，只讀自訂的 `vim.editorMode`（`vim-query.txt`）。
- `ommd vim --enable` 顯示「已啟用（本會話）」，但該命令執行完就結束，沒有改變任何會話。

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

- **FR-077-09 接上輸入：** 互動模式的主要輸入列與詢問的自訂答案欄位都使用同一個 Vim 引擎。引擎自行處理多鍵命令（運算子加移動、文字物件、`f{char}`、`gg` 等），不留給呼叫端緩衝。啟動時為 INSERT；送出訊息後維持送出前的模式，從 NORMAL 送出後仍是 NORMAL，從 INSERT 送出後仍是 INSERT（實測，`vim-cc-user.txt`）。詢問的自訂答案欄位每次取得焦點時為 INSERT（文件）。非互動模式不套用。
- **FR-077-10 設定名稱：** 讀取頂層的 `editorMode` 與 `vimInsertModeRemaps`。既有的 `vim.editorMode`、`vim.vimInsertModeRemaps` 保留為後備，同一層兩者都有時以頂層為準；FR-077-06 的來源限制對兩種寫法都適用。
- **FR-077-11 顯示：** INSERT 模式在提示框下方顯示 `-- INSERT --`，`statusLine.hideVimModeIndicator` 為 `true` 時不顯示。`ommd vim --enable`、`--disable` 不得宣稱已改變會話；改為說明設定方式。（ommd 自訂：CC 沒有這個子命令）

# 非功能需求 (NFR)
- NFR-077-01：模式狀態變更（如插入 `-- INSERT --` 指示）延遲 <50ms，不得閃爍全螢幕重繪。
- NFR-077-02：vim 層不得攔截非編輯用途的全域快捷鍵（如 Ctrl+C 中斷、Ctrl+D 退出）。
- NFR-077-03：未啟用 vim 模式時，程式碼路徑不得有可測量的額外開銷。

# 驗收條件（可測試）
- AC-077-01：設定 `"editorMode": "vim"` 後啟動，輸入 `i` 出現游標進入 INSERT，按 `Esc` 回 NORMAL；`h/j/k/l` 可移動。
- AC-077-02：`dw` 刪除一個字、`dd` 刪除一行、`ci"` 改變引號內容、`viw`+`y` 複製一個字，行為均符合文件表格。
- AC-077-03：`vimInsertModeRemaps: {"jj": "<Esc>"}` 時，INSERT 中輸入 `jj` 回到 NORMAL 且輸入框不殘留字元；超過 1 秒輸入仍在字元中保留 `jj`。
- AC-077-04：專案 `.claude/settings.json` 含 `vimInsertModeRemaps` 時，重啟後該映射不生效（僅使用者層生效）。
- AC-077-05：VISUAL 模式 `V` 選行後 `d` 刪除整行；`~` 切換大小寫。
- AC-077-06：NORMAL 且游標在行尾時按 `j` 瀏覽歷史而非停住；啟用 vim 時 Ctrl+C 仍中斷執行中操作。

- AC-077-07（FR-09）：執行上方「現況」的三組按鍵 → 端點依序收到 `world`、`a`；對應只寫在專案層時收到 `abjjx`。送出後的模式：從 NORMAL 送出 `world` 後，底部沒有 `-- INSERT --`，接著按 `i` 只進入 INSERT，輸入列沒有 `i`；從 INSERT 送出後，底部仍有 `-- INSERT --`，直接按 `i` 會輸入 `i`。
- AC-077-08（FR-03～05）：文件的導航、編輯、文字物件與 VISUAL 表格逐列為固定測試資料，以引擎單元測試比對文字、游標與模式。另以 PTY 各抽測一項：`f` 加 `;`、`d%`、`ci"`、`yy` 加 `p`、`V` 加 `d`、`.`、`u`、中文字的 `x`。
- AC-077-09（FR-10）：頂層與 `vim.` 兩種寫法各自生效；同一檔案頂層為 `vim`、巢狀為 `default` → 啟用。專案層以任一種寫法設定 `vimInsertModeRemaps` → 都不生效。
- AC-077-10（FR-11）：底部顯示 `-- INSERT --`，按 Esc 後消失；`hideVimModeIndicator: true` → 不顯示。未啟用 Vim 時，Esc、`0`、`dw` 的行為與修改前相同。

**驗收方式：** AC-077-01～10 以 PTY 送鍵驗收，並核對端點收到的訊息文字。只有 AC-077-08 的表格部分可用單元測試。不得以 `ommd vim` 的輸出代替，也不得以 SKIP 判定通過。

# 相依
- REQ-285（SA-303，逐鍵輸入）與 REQ-335（SA-396，游標移動、單字與刪除紀錄）：前置。輸入緩衝與 REQ-335 共用（FR-335-15）。
- REQ-336（SA-397，輸入歷史）：FR-077-08、AC-077-06 的瀏覽歷史部分需要它，其他條文不需要。
- REQ-078（自訂快捷鍵）：Esc 在 Vim 的 INSERT 模式切換到 NORMAL，不觸發 `chat:cancel`。
- REQ-011-config-layers（設定讀取層級；本 REQ 加入「專案層 vimInsertModeRemaps 被忽略」的驗證）。
- REQ-003-slash-commands（`/config` 選單）。
- REQ-076-statusline（狀態列可顯示 `vim.mode`，兩者協同）。

# 範圍釐清（SA-097 / PR #314 review FAIL 後補）
> **已由 2026-12-24 的修訂取代。** 整合工作納入本 REQ（SA-097），不另立任務。以下保留為紀錄。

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

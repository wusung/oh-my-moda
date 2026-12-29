**Task ID:** SA-303
**PR:** #961 https://github.com/wusung/oh-my-moda/pull/961
**分支：** SA-303-swe-20262593
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20262593
**Head：** 90bf339c6ecab4678d003e1e0a4906026a982264
**標題：** SA-303: 逐鍵輸入補齊與貼上折疊修正（含 SA-201、D-173、D-185）
**開立：** task_pr.py 2026-12-29 12:08:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-303（P1，v0.12.0 切分支條件）；同一張 PR 併入 SA-201 Redo、D-173、D-185
**分支：** SA-303-swe-20262593
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20262593/oh-my-moda
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-swe-20262593.md

## git log --oneline main..HEAD

90bf339c6 SA-303: prepare() 不再預先關 ICANON；讀完預打輸入後再 quiet_idle
fbc48f676 SA-303: d198_ 貼上佔位符編號漏改（測試，產品正確）
72f5b2016 SA-303: AC-285-08 第二次 Ctrl+C 後還原 ECHO（產品）；AC-285-16 (b) 預期一個 �（測試）
586b3cf68 SA-303: req285_ 測試修正（release 順序、� 前綴、Ctrl+C 的 trap、AC-285-16 (b)）
6f83818a6 Merge branch 'main' into SA-303-swe-20262593
8d45f0093 SA-303: swe 筆記更新 OMMD_TEST_PANIC=<n>，刪除「未覆蓋」註記
4b62c1a62 SA-303: AC-285-09 貼上內容中的 Tab 保留（req285_ac09_tab_inside_paste_is_kept）
0de3a84c3 SA-303: AC-285-14 改為 stty -g 比對、最後的 ESC[?2004l 驗證、OMMD_TEST_PANIC=<n>
ab880e208 SA-303: 文件（usage 已知限制、swe 筆記更新）
9b5e9d645 SA-303: AC-285-16 與 V5：不合法 UTF-8 的 PTY 測試（IUTF8 開與關）
a0cfd3b6e SA-303: AC-285-11 d018_input_echo.rs 改寫為 req285_input_echo.rs
e364cfb51 SA-303: AC-285-14 測試（/exit、EOF、SIGTERM、panic；80×9 與 80×24→80×9）
03d120b4d SA-303: AC-285-03（UTF-8 退格）與 AC-285-09（未支援按鍵）的 PTY 測試
4c160b775 SA-303: A.7 AC-285-13 縮放測試（a～e）
d50ca648b SA-303: D-185 測試補「結束後排隊區為空」斷言
2e8d482f9 SA-303: 還原 A.6 產品碼（取證用 TEMP 的還原）
e1c869381 TEMP: A.6 產品碼回到 c249edaf7（取證用，下一個 commit 還原）
db8ac66ff SA-303: A.6 必要測試：離開後終端設定、選單輸入、縮到極小時的輸入
306271538 SA-303: on_prompt 的 Ended 只在回合中恢復 ECHO 判定（lead 2026-12-29）
895933c19 SA-303: A.6 回顯依底部區狀態設定（lead 2026-12-29 新做法）
248dfcd3a SA-303: V2 PTY 取樣測試：多回合中 pane tty 的 ECHO 不得開啟
d4507f0ce SA-303: D-185 整批不合法時改取下一批，後面的命令自動執行
303373c86 SA-303: D-185 回合中不合法批次後的命令測試（修正前，預期失敗）
54cf2b9d1 SA-303: A.6 回合結束後底部區仍在用時 ECHO 維持關閉（AC-285-04）
c249edaf7 SA-303: V2 回合結束後回顯測試（修正前，先在未修正程式上執行）
319bd7c8d SA-303: 併入舊分支 SA-303-swe-20262391（衝突解決，不含新功能）
df559346a SA-303: A.5 測試用 panic 觸發點 OMMD_TEST_PANIC（僅 debug_assertions）
bc7b8c6c6 SA-303: D-173 — ac2_ac3 等待進度列（斷言不放寬）；負載下兩項測試各 20 次通過
fb0dacfca SA-303: AC-201-04 — Ctrl+U、Ctrl+W 整段刪除佔位符（底部區 tmux 測試）
7cdad07e0 SA-303: AC-201-08 — sessions 目錄 0700、transcript 0600，並補權限、續接、debug log 測試
119d14b2f SA-303: docs/usage.md 標明 v0.12.0 起的輸入列變更，新增 swe 筆記
b038ade01 SA-303: 逐行模式貼上草稿（AC-201-01）與每次貼上唯一編號（NFR-201-03）
5ec0c2b80 SA-303: 佔位符編號 #N、快取遺失時命令不執行，並補 AC-201-03 測試
c48bccb66 SA-303: 逐鍵輸入的 Ctrl+C／Ctrl+D、未支援按鍵、ICRNL 與緊急還原
e7a2a291c D-185: 輸入列遇到不合法 UTF-8 時警告並丟棄整行

## 改動的檔案與原因

**產品碼（CLI）：**
- `crates/oh-my-moda-cli/src/bottom_bar.rs`：A.6 回合結束後 ECHO 控制；`prepare()` 只在不使用底部區時恢復回顯；新增 `quiet_idle()` 在讀完預打輸入後才關閉 ICANON/ECHO，避免預打 Ctrl+D 變 NUL 遺失；`Session::drop`、`command_echo()`、`on_prompt`、`fall_back` 依各自路徑恢復回顯。
- `crates/oh-my-moda-cli/src/bottom_bar/term.rs`：`set_echo` 在 fd 0 不是終端時改用 `STDOUT_FILENO`（AC-285-08）。
- `crates/oh-my-moda-cli/src/prompt_sigint.rs`：`Action::Exit` 在 `NULL_FD < 0` 時 `_exit(0)` 前先呼叫 `bottom_bar::emergency_restore()`（AC-285-08）。
- `crates/oh-my-moda-cli/src/input_queue.rs`：D-185 不合法 UTF-8 項目警告並丟棄，不送給模型；`mid_turn_inbox` 全部不合法時更新排隊區。
- `crates/oh-my-moda-cli/src/interactive/queued.rs`：`take()` 循環取有效批次或佇列清空，取出項目後呼叫 `refresh_queue()`（D-185 修正）。
- `crates/oh-my-moda-cli/src/interactive/goal_command.rs`：`repl_bottom_prompt` 改為 `prepare()` → `keep_typed_ahead()` → `quiet_idle()`。
- `crates/oh-my-moda-cli/src/paste.rs`：程序級單調遞增貼上編號 #N（NFR-201-03），同內容兩次貼上是 #1、#2。

**產品碼（Agent）：**
- `crates/oh-my-moda-agent/src/history.rs`：`private_file_options`（0600）套用到每個建立或寫入會話檔的地方。
- `crates/oh-my-moda-agent/src/history/compaction.rs`：`append_payload` 用 `private_file_options`；`copy_conversation_lines` 用新增的 `private_write_options`（0600，覆寫）。

**測試（新增/修改）：**
- `tests/it/req285_*.rs`：AC-285-03、08、09、11、14、16 與 V5、A.6 的 PTY 測試。
- `tests/it/d198_queue_edges.rs`：貼上佔位符預期補上編號（#1 / #2），測試漏改，產品正確。
- `tests/it/sa210_fixed_bar.rs`：Ctrl+D 結束回歸測試（未改程式碼，僅驗證）。

**文件：**
- `docs/usage.md`：標示 v0.12.0 起的輸入列變更與已知限制。
- `docs/notes/swe/SA-303.md`：swe 筆記更新，刪除「未覆蓋」註記。

測試不放實作檔：新測試各自獨立檔，未加進 `sa210_fixed_bar.rs`；`d018_input_echo.rs` 已移除（取代為 `req285_input_echo.rs`）。

## 驗收條件

- AC-285-03：`你好a`＋Backspace×2＋`嗎` → `你嗎`
- AC-285-08：第二次 Ctrl+C 後還原 ECHO；`_exit` 路徑也還原終端
- AC-285-09：`ab`、↑、Tab、Esc、`c` → `abc`；貼上內容中的 Tab 保留
- AC-285-11：`d018_input_echo.rs` 改名為 `req285_input_echo.rs`，4 項依規格改寫
- AC-285-14：80×9 啟動、80×24→80×9；`/exit`、EOF、SIGTERM、`OMMD_TEST_PANIC` 結束 → 終端設定與啟動前相同，輸出最後含 `ESC[?2004l` 且之後無 `ESC[?2004h`
- AC-285-16、V5：J1～J5，IUTF8 開與關各一次
- A.6（V2）：回合結束後 ECHO 維持關閉，連續 20 回合不回顯；`/exit` 與 Ctrl+D 結束後 ECHO、ICANON 開啟
- A.7（D-173）：AC-285-13 (a)～(e) 縮放不遺失內容
- D-185：不合法 UTF-8 警告丟棄，結束後排隊區為空
- 不退化：D-149、D-198、D-218 等既有測試斷言僅因 AC-285-06、07、09 與佔位符編號而改

## GitHub 測試結果（全部 passed，非 0 項）

| 組 | 結果 | run |
|----|------|-----|
| sa210_ | 26 passed | 52444461798 |
| req285_ | 33 passed | 52444717038 |
| d149_ | 9 passed | 52444947304 |
| d185_ | 2 passed | 52445148165 |
| d198_ | 26 passed | 52445364168 |
| d218_ | 9 passed | 52445638425 |
| d258_ | 20 passed | 52445896379 |

**本機：** `quick_test.py check oh-my-moda-cli` QUICK PASS；`module_lint.py` MODULE-LINT OK 1233。

**不在本次範圍：** 遙測匯出檢查（ommd 沒有遙測）；A.8 的完整按鍵 enum；選單、補全、輸入歷史、游標左右移動、多行輸入、vim 模式（SA-355 改 `bottom_bar/menu/`，未動）。整行輸入模式貼上回顯原文為已知限制，寫進使用說明，不修。

**純文件：** 否（含產品碼與測試改動）。crates/ 淨刪未超過 150 行，不適用「**大量刪除：**」。

PR 不含 `handoff/`、backlog、changelog、`docs/acceptance/`、`tests/acceptance/`、`scripts/`。

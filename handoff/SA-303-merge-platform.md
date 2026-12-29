**Task ID:** SA-303
**PR:** #961 https://github.com/wusung/oh-my-moda/pull/961
**分支：** SA-303-swe-20262593
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20262593
**Head：** 9600b92acc2610e01634c443aea815676456332e
**標題：** SA-303: 修 PR #961 CI 失敗（bar_input 還原順序、AC-285-14 測試查捲動歷史）
**開立：** task_pr.py 2026-12-29 13:30:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-303（PR 檢查沒過，修正）
**分支：** SA-303-swe-20262593
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20262593
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-swe-20262604.md

## 本次修正與原因

PR #961 CI FAIL（run 52446361841，head 90bf339c6）3 項失敗，lead 判讀後分為兩類：

1. `d211_idle_resize::shrinking_and_growing_after_turns`（產品缺陷，本 PR 造成）：閒置時把終端縮到放不下底部區，之後打的字不會顯示。根因：`quiet_idle()` 先關閉 ECHO 與 ICANON，`KeyMode::enter()` 才把當時的設定存成 `original`；縮小時 `fall_back()` 開啟回顯，接著 `bar_input.rs::read` 的 `drop(keys)` 又還原成關閉。
   修法：`drop(keys)` 之後若底部區未啟用，呼叫 `bottom_bar::command_echo()` 重新開啟回顯（`src/interactive/bar_input.rs`）。

2. `req285_ac14_exit::req285_ac14_small_panic`、`req285_ac14_exit::req285_ac14_big_then_small_panic`（測試時序問題，產品正確）：panic 緊接在回合結束之後，訊息把 `● ok` 推出 9 列的畫面，測試來不及看到。
   修法：End::Panic 路徑不再等可見列的 `● ok`，改於離開後以 `screen.history()` 查捲動歷史（`tests/it/req285_ac14_exit.rs`）。

改動的檔案與原因：
- `oh-my-moda/crates/oh-my-moda-cli/src/interactive/bar_input.rs`：縮到逐行輸入後重開回顯，修 d211_idle_resize 產品缺陷。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/req285_ac14_exit.rs`：End::Panic 路徑改查捲動歷史的 `● ok`，修測試時序問題（產品不變）。
- `oh-my-moda/docs/notes/swe/SA-303.md`：追加 2026-12-29 swe-20262604 節（退回項目、根因、教訓）。

驗收條件（PR #961 merge-platform.md §驗收條件）：
- AC-285-03／08／09／11／14／16 與 V5、A.6（V2）、A.7（D-173）、D-185。
- 不退化：D-149、D-198、D-218 等既有測試斷言僅因 AC-285-06、07、09 與佔位符編號而改。

本機驗證：
- `quick_test.py check oh-my-moda-cli` QUICK PASS local 9600b92ac＋未 commit 改動 → 已 commit。
- `module_lint.py` MODULE-LINT OK 1233（基準未變）。
- GitHub `quick_test.py test oh-my-moda-cli <組>` 各組 QUICK PASS（0 項不算）：
  - d211_ 3 passed，run 52454513058
  - d214_ 8 passed，run 52455054993
  - d252_ 9 passed，run 52455279030
  - req285_ 33 passed，run 52455747093
  - sa210_ 26 passed，run 52456019081
  - d218_ 9 passed，run 52456284009
  - d198_ 26 passed，run 52456545536

git log --oneline main..HEAD：

```
9600b92ac SA-303: 修 PR #961 CI 失敗（bar_input 還原順序、AC-285-14 測試查捲動歷史）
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
```

不純文件（含產品碼與測試改動）。crates/ 淨刪未超過 150 行，不適用「**大量刪除：**」。

**已合入：** PR #961 1ca1405f433b5bbe9da7979ec6be45a16435f696（pr_merge.py）

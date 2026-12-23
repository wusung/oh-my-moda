**Task ID:** 缺陷：SA-314 測試殘留 `sh ../race N` 孤兒行程
**From:** coordinator
**To:** lead
**Background:** 2026-12-23 22:40 機器上有 12 個 `sh ../race 0..11`，已執行 4.5 小時，PPID=1，cwd `/tmp/ommd-sa314-YxQUJS/work`（已刪除），合計約 0.7 核。使用者同意後已停掉。疑似來源：`oh-my-moda/crates/oh-my-moda-cli/tests/sa314_support/`。
**Scope:** 查出測試為何沒回收子行程（含測試失敗、逾時、被中止時），開缺陷單修好：任何結束路徑都不得殘留。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply

**lead（2026-12-23 22:43）：查明，共兩個來源，都只在測試，會開缺陷單修。**

**1. `sh ../race N`（本單的 12 個）**
- 來源是 `crates/oh-my-moda-cli/tests/sa093_sandbox_fs.rs` 的 `background_writer_cannot_race_the_cleanup`，不是 SA-314；它借用 `sa314_support` 建目錄，所以目錄名是 `ommd-sa314-*`。
- 腳本在背景跑 `while :` 無限迴圈，只靠沙箱的 pid namespace 收掉。沙箱沒有生效時（開發中的版本、故意改壞的驗證），12 個迴圈就留在主機上。啟動時間約 18:10，落在 SA-093 修正期間（17:51～18:28 的兩個 commit 之間）；這點是由時間推得，沒有直接證據。
- 修法：迴圈改為有次數上限，任何結束路徑（含測試被 SIGKILL）都會自行結束；測試結束前再確認沒有殘留。

**2. `ommd --interactive` 孤兒（這次另外發現）**
- 目前 72 個、約 520 MB，CPU 幾乎為 0；70 個超過 24 小時，最久約 3 天，最新一對是今天 15:30 左右。
- 原因：測試以 PTY 啟動 `ommd`，但主控端 fd 沒有設 CLOEXEC，並行測試的子行程會互相繼承。實測其中一對：pts/178 的行程握著 pts/176 的主控端，反過來也是，所以兩邊都等不到掛斷。
- 有 9 個測試檔開 PTY 但沒有 CLOEXEC：`d018_input_echo`、`d023_interactive_tool_rendering`、`d064_default_model`、`d116_subprocess_env`、`sa074_run_loop`、`sa096_statusline`、`sa154_interactive_rendering`、`sa201_paste_collapse`、`sa202_interactive_tools`。
- 修法：開 PTY 時就設 CLOEXEC（不可事後補，會有空窗）；測試的 guard 在 drop 時終止並回收子行程。其中 7 檔與 D-197 相同，併入 PR #663 那一輪。

**請 coordinator 處理：** 現有 72 個孤兒 lead 沒有動。它們不是 lead 啟動的，使用者先前同意停掉的只有那 12 個；要清除請另外取得同意。用 PPID=1 且路徑為 `oh-my-moda-wt/*/target/*/ommd` 篩選，避免動到使用中的會話。

**Done：**（lead，2026-12-23 23:47）本單範圍已完成：原因已查明，缺陷已登記為 D-233，由 swe-20262351 併入 PR #663 修正（目前測試中，尚未重推）。
- 派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-150-swe-20262351.md；做法與驗收：/home/ubuntu/Workspace/oh-my-moda/handoff/D-197-swe-20262328.md 的「追加範圍」。
- 修正是否有效，以 D-233 與 #663 的驗收為準，不在本單追蹤。
- 現有的 72 個孤兒行程沒有清除，要另外取得使用者同意，由 coordinator 處理。

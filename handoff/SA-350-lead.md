**Task ID:** SA-350＋D-354（同一合併批次）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，安全
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-350-swe-<n>`（`<wt>`，分支 `SA-350-swe-<n>`，從 main 建）

# `!` shell 模式（REQ-313 第 1 批）＋`/run` 不再執行命令（FR-313-20）

路徑根 `<wt>/oh-my-moda/crates/oh-my-moda-*`。正本 REQ-313（`<wt>/oh-my-moda/docs/requirements/sa/`），**全文讀完**（含末節 CC 2.1.358 實測）。行號讀碼所得，前置合入後重核。

## 前置與順序

`D-423 → D-425`、`SA-396`（#1144）、`SA-444`、`SA-357` 合入後開工；`SA-397～399` 在本單之後。
- SA-396 改 `interactive.rs`、`queued.rs`、`bar_input.rs`、`input_queue.rs`，送出改帶 `Read::Typed(items)`，來源判定建在其上。
- D-425 的 `paste/mark.rs` 對 `!` 開頭不標記，保留。
- SA-444：`!` 必須走 `bash/pipes.rs` 的 pump 與 `mark_agent_child`。
- SA-357 改 Enter／換行判定，貼上判定建在其上。
- D-188 PR2、SA-116：相鄰，後合者解衝突。

## 1. 來源（安全核心）

- shell 模式是輸入列的**明確狀態**，隨送出單元傳遞。**不得**在 `handle_input_line` 或 `Item::new` 用開頭 `!` 推斷（現行 `Item::new` 先 `trim`，` !x` 也算 Bang）。
- 只有 TTY 固定底部區的鍵盤輸入可設定：空輸入列打 `!`，或貼上未折疊且以 `!` 開頭的文字（FR-313-18，貼上後須另按 Enter）。
- 一律是一般文字：命令列初始 prompt、`-p`、管線、遠端控制、跨會話、channel、排程、背景結果、模型輸出與建議、hook、技能、goal 續行、網路同意訊息。
- 程式放回輸入列的內容（中斷放回、`/rewind`、佇列取回）沿用原模式，不得因文字以 `!` 開頭而進 shell。
- **折疊貼上**以 `!` 開頭：一般訊息（D-425）。手打 `!` 之後接貼上（含折疊）：Enter 後執行完整內容。快取遺失：不執行。
- 提示出現前已在終端的字元（預打）：留草稿，不執行。
- 詢問中（FR-313-19）：核准選單、網路同意、提問卡都不進 shell、不執行；原 `!` 草稿保留。
- 整行輸入的 TTY：不執行、不送模型，顯示一行說明。非 TTY 維持一般文字。
- 無 bracketed paste 時（lead 2026-12-23），以下任一視為貼上、不執行，換行加入草稿並提示再按 Enter：(1) 換行與其他字元同一次讀到；(2) 距前一字元 <150 ms；(3) 前批一次讀到 ≥2 字元時改 500 ms；(4) 換行後 50 ms 內還有輸入。

## 2. 輸入列

`!` 不屬內容（FR-335-13）；提示符號 `!`、下方 `! for shell mode`；空內容按 Backspace／Esc／Ctrl+U 離開、按 Enter 不動作；多行整段執行。
`!exit`、`!/x` 是 shell 命令：須在 slash、goal、config、`network_consent`、`UserPromptSubmit` 之前分流。
**工作中按 Enter（批 2 前）：** 不排入、不送模型、顯示說明，文字與模式留在輸入列。

## 3. 執行（新檔 `agent/src/user_shell.rs`）

- 不詢問、不套 allow／ask／deny、不觸發 PreToolUse／PostToolUse／UserPromptSubmit、不受 `disableSkillShellExecution` 限制、不進沙箱（FR-313-07）。回合的 `Stop` hook 照常。
- 用 `tool/sandbox.rs::shell_command`（沙箱 `scope` 之外）＋`bash/proc_group.rs`／`pipes.rs`。**不可用 `BashTool::invoke`**（30 秒時限、agent 語境）。
- 與 Bash 相同的 shell、目錄、環境（金鑰移除、scratchpad、session id、rm 執行期攔截 FR-328-09）；stdin null；不設時限；`cd` 不延續，只有 `cd` 時顯示說明。
- Esc／Ctrl+C：1 秒內殺掉整個程序群組，命令連同 shell 模式回輸入列，對話與會話檔不留紀錄。ommd 結束或 SIGTERM 不得遺留子程序。
- 背景（Ctrl+B）屬批 3：不接鍵、不顯示提示。

## 4. 畫面、歷史、送模型

- 畫面 `! 命令`＋`⎿` 即時輸出與秒數，過長折疊；命令與即時輸出都濾控制序列（跨 chunk 也要）。
- 格式：`<bash-input>…</bash-input>`、`<bash-stdout>…</bash-stdout><bash-stderr>…</bash-stderr>`。stdout／stderr 合併；結束碼 0 放 stdout；非 0 全放 stderr、結尾 `Exit code N`；無輸出 `(Bash completed with no output)`。
- 命令與輸出都跳脫 `<` `>` `&`。過長沿用 REQ-294 存檔（要帶 `output_limit` 語境，否則不截斷）。
- 送出回合 `expand_mentions=false`（輸出中的 `@路徑` 不得夾帶檔案），不再跑 `UserPromptSubmit`。
- `respondToBashCommands`（任何設定層，預設 true）：false 時不送請求，下一則訊息帶上並加說明。
- 寫入會話，resume 不重跑；`--no-session-persistence` 照舊；不寫 debug log；未設模型時命令照跑、不送請求。
- `/help`、快捷鍵列出 `!`。FR-313-03（歷史）不做，隨 SA-397。

## 5. D-354

`/run` **任何權限模式都不執行**，不詢問、不重用 Bash 權限檢查（PM 裁決 OQ-D354 (b)）。
刪 `agent/src/slash_commands.rs` `handle_run`（549 行起）的執行部分；**保留** `"/run"` 分派臂（234 行，回固定說明、提示改用 `!`）與 registry，否則會落到名為 `run` 的使用者技能。移除 `/help` 該行；更新 `tool/sandbox.rs`、`bash/output.rs`、`tool/sandbox/tests.rs` 的相關註解。

## 6. 行數

`agent.rs` 800／800 不得增行；`slash_commands.rs` 776，只減不加；`interactive_loop` 在 baseline（197）不得增。分流放 `cli/src/interactive/shell_mode.rs`；設定鍵獨立檔＋清單一行。

## 7. 測試（先寫，確認修正前失敗）

`cli/tests/it/sa350_*.rs`、`d354_run.rs`（依字母序登記），PTY＋stub，以標記檔與請求內容判定，打字逐字送。**每個「不執行」配一個只差一個條件、會執行的對照。**
- `sa350_`：AC-313-01～09、11～14、17、18。來源矩陣：初始 prompt、`-p`、管線、遠端、跨會話、hook／技能／模型輸出含 `!touch x`（對照：手打同命令）；折疊貼上（對照：手打 `!` 後貼）；` !touch`（對照：無空格）；工作中（對照：閒置）；deny `Bash` 下 `!` 執行（對照：模型 Bash 被擋）。
- `d354_`：AC-313-19、20；manual、bypass、allow `Bash` 下 `/run touch x` 無檔（對照：同設定 `!touch x`）；有名為 `run` 的技能時不被呼叫（對照：改名後可呼叫）。`-p`、遠端在 main 上本來就不執行，只作回歸。
- 前提失效：`d198_queue.rs` `bang_command_recall_exception`、`ac06_bang_splits_the_batch`；`input_queue/tests.rs` 約 90～113 行的 `!ls`／`!a`。不得直接刪，列出改法給 lead 審。

## 8. 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-350:`／`D-354:`）。本機不跑 `cargo test`／`cargo build`。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa350_`（項數大於 0），另跑 `d354_`、`d198_`、`d425_`、`sa396_`、`req285_`、`sa318_`、`sa047_`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md`（約 989、2107～2109 行；標「v0.12.0 起，尚未出版」，寫明升級後 `!` 會直接執行、連線延遲超過 500 ms 可能誤判）；changelog 同註；做法記 `<wt>/docs/notes/swe/SA-350.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 拆分（超過可審範圍時）

PR1：`user_shell.rs`、送模型格式、單元測試（無使用者可見行為）。PR2：輸入來源、畫面、設定、D-354。兩張同一合併批次；D-354 只能在 PR2。

## 派工前確認（lead）

1. lead 原要求 `/run` 套權限與 deny：PM 已裁決 `/run` 完全不執行，本單依 FR-313-20。
2. 短貼上以 `!` 開頭會進 shell 模式、按 Enter 即執行（FR-313-18）；要全面禁止需 pm 改條文。
3. 手打 `!` 後接折疊貼上，畫面只見佔位符，Enter 即執行全文（D-425 裁決允許），確認接受。
4. 只做批 1 會讓兩項 `d198_` 與部分佇列單元測試失去前提；併做批 2 可保住 FR-308-05 覆蓋。取只做批 1。
5. SA-357 是否一定在前（triage 取在前；代價是 `/run` 較晚移除）。
6. SPEC-next2 三-2 節提到的 #1108 尚未見合併（#1115 已合），開工前重核。

## 要問 sa

- **`--tools`／`--disallowedTools` 排除 Bash、或 `--restricted` 時 `!` 是否仍可用**（本單目前不限制；安全面最需先確認）。
- resume 畫面與會話清單如何顯示 bash 標籤；`!` 中按 Esc 是否觸發 `Interrupt` hook；`!` 子行程是否帶 `CLAUDECODE`；全形 `！` 是否進 shell 模式；沙箱可啟動時 `!` 是否在沙箱外。

## Reply

### Lead 定案（2027-01-01）

1. `/run` 依 PM 裁決完全不執行，採用單內寫法。
2. 短貼上以 `!` 開頭照 FR-313-18，貼上後須另按 Enter 才執行。
3. 接受：手打 `!` 後接折疊貼上，按 Enter 執行全文。
4. 只做批 1。失去前提的既有測試列出改法送審，不得直接刪。
5. 拆成兩張：
   - **PR 1**（`user_shell.rs`、送模型格式、單元測試，使用者看不到）：只等 SA-444 合入。
   - **PR 2**（輸入來源、畫面、設定、D-354）：等 D-423、D-425、SA-396、SA-357。D-354 只在 PR 2。
6. 開工前由 triage 重核行號與 #1108 狀態。

「要問 sa」各項由 lead 轉 sa。PR 2 要等到 `--tools`／`--disallowedTools` 排除 Bash 與 `--restricted` 的答案；PR 1 不受影響。

### 補充（2027-01-01）

sa 已測：CC 的 `!` 子行程帶 `CLAUDECODE=1` 與 `CLAUDE_CODE_CHILD_SESSION=1`（REQ-412 末節）。由本單 PR 1 呼叫 SA-444 的設定函式，並加測試。

### PR 2 擋點解除（sa 實測，2027-01-01）

CC 2.1.358 在 `--tools Read`、`--tools ""`、`--disallowedTools Bash`、`--restricted`、`permissions.deny` 含 `Bash` 下，`!` 一律可用並實際執行；只有模型的工具清單沒有 Bash。本單照 CC：這些設定都不限制 `!`。測試各加一例，對照為同設定下模型呼叫 Bash 不執行。`docs/usage.md` 寫明：這些設定只限制模型，不限制使用者自己輸入的 `!`。

因此更要守住第 1 節的來源判定：只有使用者在鍵盤輸入的才能執行。

### sa 補測結果（2027-01-01，REQ-313 末節 `179d04b9d`）

「要問 sa」各項都有答案，PR 2 照此實作：

- 恢復畫面照原樣顯示 `!` 命令與輸出；會話清單標題為 `! 命令`。
- 執行中按 Esc：取消，命令放回輸入列，**不觸發** `Interrupt` hook。
- 全形 `！` 不進入 shell 模式。
- 沙箱啟用時，`!` 仍在沙箱外執行。
- 命令結束後送 1 次模型請求。

### lead 稽核（2027-01-01）

未派。sa 各項已回覆；backlog 仍為 Blocked，請 pm 解除。PR 1 呼叫 SA-444 的設定函式，等 SA-444 合入後派。

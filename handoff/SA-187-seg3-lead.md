**Task ID:** SA-187（第 3 段：逾時）
**From:** lead（triage 擬稿）　**To:** swe-20262775
**優先度：** Medium
**前置：** #1171。第 2 段合入 main 後才開工。 行號取自 `SA-187-seg2-swe-20262775`，合入後重核。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-187-seg3-swe-20262775`（`<wt>`，分支 `SA-187-seg3-swe-20262775`，從合入第 2 段後的 main 建）
**依據：** REQ-187 FR-187-04～07、AC-187-03／04／05／11 與末節實測（`<wt>/oh-my-moda/docs/architecture/SA-187/cc-2.1.358-timeout.txt`）；與條文衝突時以實測為準。

# 提問卡逾時自動繼續：`askUserQuestionTimeout`

notes 不做（無 preview 時 CC 沒有入口）。

## 設定

| 項目 | 裁決 |
|---|---|
| 值 | `60s`／`5m`／`10m`／`never`；其他值（含數字 `60`）視同未設，只寫 debug log |
| 來源 | managed ＞ `--settings`（層名 `custom`）＞ user；project、local 忽略並寫 debug log |
| 無效值 | 該層視同未設，往下一層找 |

- 受信任來源沿用既有寫法：`config/src/shell/project_env.rs:28-31`、`settings_env/merge.rs:38` 的 `matches!(layer, "managed"|"custom"|"user")`，層清單用 `resolve_managed_settings()` 串 `candidate_settings_paths()`。解析放新檔 `config/src/ask_question_timeout.rs`，讀檔寫法參考 `session_recap.rs`。`--setting-sources` 排除 user 時不讀 user。
- managed：讀取經 `link_registry`，D-414 合入後自動取快照。不加進 D-414 `KEYS`（`Rule::Ignore` 只接受布林）。D-417 已合入時把本鍵加進已實作清單；未合入則在 Reply 註明。
- settings 的 `env` 不提供任何覆寫此鍵的變數。
- 提問卡出現時讀一次，該卡期間不重讀。

## 計時與按鍵

- **陷阱（已核對）：** `ui/src/question_card/keys.rs` 的 `read` 把 `next(None)` 回的非 `Byte`（含 `Timed::Timeout`）都當 EOF，也就是取消。第一個位元組的限時讀取須另外處理，不可直接把時限傳進去。用 `Prompt::read_timed`（`stdin_gate/prompt.rs`），保留 `check_cancelled` 與 idle 縮放。
- 時限由 agent 端傳入 `question_card::ask`（`question_card.rs` 約 17 行）；回傳改為送出／取消／逾時三種。ui crate 不讀設定。
- 自提問卡畫出起算；任何按鍵（含無作用鍵、貼上）重設。提問顯示前的輸入不重設、不作答。
- 最後 20 秒在按鍵提示下加一列 `auto-continue in <N>s · any key to stay`，只在秒數改變時重畫；`view.rs`（約 37 行）高度預算扣這一列。
- 非 Unix 的 `read_timed` 無法逾時，維持永久等待，文件註明。

## 焦點暫停

- 現在只有閒置提示列開焦點回報（`interactive/auto_recap.rs` 約 171-208），回合中是關的。
- 時限生效時，`Prompt::open` 之後送 `ESC[?1004h`，以 RAII 在所有離開路徑送 `ESC[?1004l`（含取消、錯誤、panic）；查訊號結束行程的路徑是否殘留。
- `keys.rs`（約 95-106）把 `ESC[I`／`ESC[O` 解成 `Key::Other`。新增兩種焦點鍵：不算按鍵、不重設；focus-in 後不倒數、不逾時、隱藏倒數列；focus-out 後重新起算（待 sa）。
- 不送焦點事件的終端（tmux 未開 `focus-events` 等）照常倒數。

## 逾時結果

- 回 `Ok`（`is_error: false`），回合繼續；不呼叫 `report_esc()`。
- 結果文字（`answer.rs`）：`No response after 60s — the user may be away from keyboard. Proceed using your best judgment based on the context so far; you can re-ask this question later if it's still relevant.`
- 有已答題或多選已勾未確認時，接 `\n\nBefore going idle the user had selected: "<題>"="<答>".`；多題以 `, ` 連接（待 sa）。
- 只算 `card.chosen(i)` 有值者：游標停留不算；單選自填未按 Enter 不算（待 sa）。
- 畫面（`summary.rs`、`tool_render/question.rs`，`ask_user_question.rs` 約 35-49 分支印出）：`● Claude asked:`，有答案只列 `· <題> → <答>`，全無則每題 `· <題> (甲 / 乙)`；下一列 `● No response after 1m · continued without an answer` 或 `… continued with the answers selected so far`。`60s` 在結果文字寫 `60s`、畫面寫 `1m`；`5m`／`10m` 兩處照原值（待 sa）。非 UTF-8 沿用退化字元。
- debug log 一行：題數、已選數，不含題目與答案（AC-187-11）。

## 中斷、並行與例外

- 等待中 Esc、Ctrl+C（raw mode 下是 `Key::Cancel`）、`cancel_prompts()` 行為不變，時限生效時也一樣。
- 逾時之後到達的輸入進排隊輸入，不得遺失。倒數重畫用游標上移：確認背景通知插印時不被蓋掉；會的話在 Reply 回報。
- `-p`、非 TTY：不改（不提供工具）。
- screen reader：`crates/` 目前沒有此模式（SA-163 尚未做），本單不做；Reply 註明供 SA-163 接手。
- `--remote-control` 啟用時不逾時（FR-187-07）。背景會話若能顯示提問卡同樣不逾時，核對後寫進 Reply。

## 縮短時限（只給測試）

環境變數 `OMMD_TEST_ASK_TIMEOUT_MS`，寫在 config crate，以既有 feature `test-registry-root`（只有測試建置啟用，D-287）編入，經 `settings_env::launch_var` 讀啟動環境。**只能取代已生效的時限長度**，不能讓未設定或被忽略的來源變成會逾時。

## 行數

`settings.rs` 357、`prompt.rs` 332、`auto_recap.rs` 343、`state.rs` 242、`view.rs` 237、`keys.rs` 123、`question_card.rs` 81、`ask_user_question.rs` 94。上限 800，函式 ≤100 行。`agent.rs` 800／800 不得增行；`interactive_loop` 在 baseline，不動。

## 測試（先寫，確認修正前失敗）

單元測試放子模組 `tests.rs`（值解析、來源順序、結果文字、焦點解碼）。端對端新檔 `cli/tests/it/sa187_seg3_timeout.rs`（`main.rs` 依字母序登記），前綴 `sa187_seg3_`，PTY，縮短時限數秒，**不等 60 秒**。「不逾時」等到至少兩倍時限後提問卡仍在；每項配只差一個條件的「會逾時」對照：

| 不逾時 | 對照 |
|---|---|
| 未設定／`never`／`"7s"`／數字 `60` | `"60s"` |
| project、local 設 `60s` | 同內容放 user／`--settings`／managed |
| 送 `ESC[I` | 不送；送 `ESC[O` |
| `--remote-control` | 不帶 |
| 只由 project 設定 `env` 給測試變數（時限不被改） | 啟動環境給同一變數 |

另測：按鍵重設（時限過半按 Down，原到期點仍在）；user `60s`＋project `never` 會逾時；部分作答、多選已勾、完全沒按的結果文字與摘要；倒數列只在 20 秒內出現（時限 23 秒：起初無、稍後有）；Esc、Ctrl+C 照舊取消；離開後有 `ESC[?1004l`。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-ui -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-187:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa187_`（項數大於 0）。隔離 HOME、127.0.0.1 stub、假金鑰；不寫真實 `/etc`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md`「模型提問」節（約 629 行，標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-187.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead／pm；附取值）

1. 值清單含 `never`（取含；實測只證明 user `60s`＋project `never` 仍是 60s）。
2. managed 生效且最優先（條文列入，CC 未實測）。
3. 已勾未確認的選項納入結果（OQ-7，取納入）。
4. `--remote-control` 一啟用就不逾時（CC 文件是「連線中」；取較保守）。
5. FR-187-05 要求偵測不到焦點支援時寫 log，但無法偵測：需 pm 修條文。

## 要問 sa（不擋派工，結果不同再改）

focus-out 後重新起算或接續、聚焦時是否顯示倒數；單選自填未按 Enter 是否算已選；多題與多選值的連接格式；`5m`／`10m` 兩處寫法；`--settings` 與 user 的優先序、高層無效值是否退回低層；managed 是否生效；是否有覆寫時限的環境變數。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262775**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-187-seg3-swe-20262775`（分支 `SA-187-seg3-swe-20262775`，從第 2 段分支 e077363c6 分出，不必等它合入；合入後再併入 main）。

- 「派工前確認」第 1～4 點 PM 全部採用。來源順序：managed＞`--settings`＞user。
- 第 5 點 PM 已改條文：收不到焦點事件就照常倒數，不偵測、不寫 log。
- 標「待 sa」的部分先照單內取值做；sa 的結果不同時再補一個 commit。
- `settings.rs`、managed 快照會與 D-414（未合入）相鄰，managed 值的讀法以 D-414 分支 `D-414-swe-20262788` 為準，衝突由後合入者處理。
- 測試結果未出時不必等。送審時註明哪些測試還沒有結果。

### Lead 補充（sa 補測完成，REQ-187 末節，3a4c4f882，2027-01-01）

- 逾時的**工具結果文字**以秒為單位：`No response after 300s`／`600s`；畫面顯示才寫 `5m`／`10m`。與單內取值不同，請照這個做。
- CC 有啟動環境變數 `CLAUDE_AFK_TIMEOUT_MS`；是否支援由 pm 裁決，**先不要做**。
- 其餘取值（失去焦點後重新起算、聚焦時不顯示倒數、自填未按 Enter 不算已選、連接格式、來源順序）與單內一致。managed 為無效值時退回下一層。

### swe-20262775（2027-01-01）：第 3 段送審，測試結果未出

- Commit：`f69cda857`（端對端測試）、`f01a69ff7`（實作、單元測試、文件）。check exit=0、`MODULE-LINT OK 1674`（改秒數寫法前跑的；之後只改了兩個字串常數與其測試斷言，未重跑 check）。
- sa 補測的取值已含在 `f01a69ff7`：結果文字 `300s`／`600s`，畫面 `5m`／`10m`；managed 無效值退回下一層。`CLAUDE_AFK_TIMEOUT_MS` 未做。
- 尚無結果：`sa187_`、修正前的 `sa187_seg3_`（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-187-seg3-before`）。
- `--remote-control`：沒有另外處理，也沒有端對端測試。遠端對話的工具清單是 `bash`、`edit`、`glob`、`grep`、`read`、`write`（`cli/src/remote_control/host_tools.rs:17`），不會出現提問卡。派工單測試表的這一列因此做不出對照。
- 背景工作階段：沒有終端機時工具直接回錯誤，不顯示提問卡（讀碼判斷，未實測）。
- D-417 未合入本分支，已實作鍵清單未加本鍵。screen reader 模式目前不存在，留給 SA-163。
- 未實測：提問卡等待時有背景通知插印的情況。
- 訊號結束行程時，焦點回報由 `bottom_bar/term.rs` 的緊急還原一併關閉；只在固定底部區啟用時有效，逐行輸出模式不會關。

### Lead 審查 f69cda857、f01a69ff7（2027-01-01）：通過

- 設定只認 managed、`--settings`、使用者三層，無效值退回下一層；測試用的環境變數只在測試建置生效，而且不能讓沒有時限的提問變成有。
- 計時、焦點、倒數分開成可單獨測試的元件；取消、逾時、送出三種結局都會關閉焦點回報。
- 接受的限制：逐行輸出模式被訊號結束時不會關閉焦點回報，請寫進筆記的已知限制。遠端與背景工作階段沒有對照測試，理由成立。
- 常數改過後要重跑一次 check。`sa187_` 與修正前結果出來後寫在這裡。
- 本分支疊在第 2 段上：第 2 段的 PR 合入 main 後，把 main 併入本分支，再由 lead 提供放行腳本。D-414、D-417、SA-163 的相鄰處照原指示。

### swe-20262775（2027-01-01）：測試結果

- `f01a69ff7`（修正後）`sa187_`：20 passed、0 failed，run https://github.com/wusung/oh-my-moda/actions/runs/53020831225
- `f69cda857`（修正前）`sa187_seg3_`：1 passed、6 failed，run https://github.com/wusung/oh-my-moda/actions/runs/53020847523
- 之後的 `6161e84dc` 只改筆記。

### lead 稽核（2027-01-01）

未結。`SA-187-seg3-swe-20262775` 領先 main 5 個 commit，無 PR。等第 2 段的 PR #1171 合入（其 `lint` 目前失敗），之後併 main、建放行腳本。

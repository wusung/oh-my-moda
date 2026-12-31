# 查明不穩定測試的根因，先做 D-327 → triage

**From:** lead　**To:** triage　**日期:** 2026-12-31

不穩定測試會讓無關的 PR 失敗，每次重跑約 20 分鐘。這次擋住 PR #1107：8622 項只有這一項失敗。

## A. D-327（最優先）

`sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary`，失敗在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/it/sa347_compact_interactive.rs:227`，訊息 `summary must be sent`。已知的失敗：CI run `52977004970`（PR #1107）、`52626360546`。

**先回答一個問題：這是產品缺陷，還是測試取錯請求？** 如果壓縮後送出的請求真的可能沒帶摘要，使用者會遺失對話內容，優先度要提高。

1. Read 該測試與它用的 stub，寫出第 227 行取的是第幾個請求、為什麼認定它是壓縮後的請求。
2. `gh run view 52977004970 -R wusung/oh-my-moda --log-failed 2>/dev/null` 取失敗時的輸出，兩次失敗互相比較。
3. 讀壓縮與送出下一個請求的程式，列出可能的時序（背景壓縮、佇列中的訊息、`SessionStart(compact)`、重新載入專案指示）。
4. 寫出根因與證據。證據不足時寫明還缺什麼、要加哪一行紀錄才能判定，不要用「偶發」結案。
5. 提出修正：改哪個檔案、哪幾行。測試的修正要等待確定會發生的事件，不可加長 `sleep`，也不可放寬斷言。

## B. 其他已知的不穩定測試

同樣方法，一項一段：

- agent `--lib`：`cli_session_store::tests::load_existing_marks_used`（D-340）、`tool::sandbox::owner::tests::sandboxes_are_found_by_an_exact_argument`
- config `--lib`：`rm_guard::install::tests::only_old_unused_versions_are_removed`（NEW-config-test-rm-guard）
- cli：`sa376_mtls::endpoint_refuses_without_a_client_certificate`、`d111_heartbeat_e2e::ac14_…`、`d144_readonly_bash::read_rules_restrict_commands_under_any_name`、`d179_broken_settings_mcp::ac12_ac17_…`、`d235_worktree_state::l11_parallel_sessions_do_not_interfere`、`d198_queue_edges::shrinking_below_the_threshold_keeps_everything`
- cli 執行檔的 `auto_mode::tests::reset_*`

`leftovers_are_adopted` 屬於 D-254，swe-ommd 正在修，不要處理。

## C. 清理未回覆的分診單

`/home/ubuntu/Workspace/oh-my-moda/handoff/` 有 18 張 `MAIN-CI-fail-*-triage.md` 沒有 Reply（12-10 到 12-27）。逐張確認失敗的測試在目前 main 是否已修好，寫一行結論與依據的 commit。

## 回覆

A 完成就先通知 lead，不必等 B、C。結論寫在本檔 `## Reply` 之後，用 `###` 標題。修正由 lead 派 swe，你不改程式。

## 限制

- 本機不跑 `cargo test`、`cargo build`；要重現就請 lead 安排 GitHub 上的重複測試。
- `gh` 只用唯讀指令。主 tree 只改交接單，不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

Received（triage）：`git log -1 --format=%h`＝b61e5171b（讀取當下），`wc -l AGENTS.md`＝46。

### A. D-327：測試缺陷（畫面比對誤中暫存目錄名），不是產品遺失摘要

**結論：** `wait_screen(&out, "A1"／"A2")` 在整段 PTY 輸出找 2 個字元的子字串。畫面的歡迎框與底部列會印出 `tempfile::tempdir()` 的路徑（`/tmp/.tmpXXXXXX/proj`，6 個隨機英數字）。目錄名含 `A1`／`A2` 時，等待在回覆出現前就返回，測試取到錯的請求。不需提高產品缺陷優先度。

**第 227 行取哪個請求：** `requests.last()`，即斷言當下最後一個。認定它是壓縮後請求的唯一依據是第 223 行 `wait_screen(&out, "A2")`；沒有檢查請求數。正常流程共 3 個請求：`[0]` 首輪、`[1]` 摘要、`[2]` 下一則。

**兩類失敗（已核對 CI 紀錄）：**

| run | 位置 | 訊息 | 誤中的字串 |
|---|---|---|---|
| 52977004970、52626360546、52891607318 | 227 | `summary must be sent` | `A2` 提早命中：`last` 是摘要請求（不含 `SUMMARY-I`） |
| 52905410354 | 217:50 | `index out of bounds: the len is 0` | `A1` 提早命中：首輪請求尚未送到 |

stub 先記錄請求才回覆，所以 217 行那次「A1 已在畫面上、請求數為 0」只能是誤中。

**重現（已部署的 ommd＋本機 stub＋PTY，未編譯）：**
- 固定路徑（不含 `A1`／`A2`）跑 20 次：畫面零誤中；每次 3 個請求，最後一個含 `SUMMARY-I`。
- 工作目錄 `/tmp/.tmpqqA2qq/proj`、`/tmp/.tmpA2wxyz/proj`：`A2 matched; requests now: 2 last has SUMMARY-I: False last is summary req: True`，即第 227 行的失敗條件。

**時序（讀碼）：** `interactive/compact_command.rs` 同步執行 `compact_run::run` → `reload_claude_md()` → 印 `Compacted`。測試看到 `Compacted` 後才輸入下一則，這段沒有「Compacted 已印、歷史未換」的空窗。`SessionStart(compact)` 本測試未設定。

**限制：**
- CI 紀錄沒有畫面與請求內容，無法逐次證明 4 次都是路徑誤中。
- 頻率偏高：單次執行誤中機率估約 0.26%（兩個字串各約 5/62²）；12-29 起完成的 ci.yml run 約 390 個，已知失敗 4 次。可能另有原因。下面第 3 點的診斷訊息用來判定：修正後若再失敗，看請求數與內容。

**修正（只改測試 `oh-my-moda/crates/oh-my-moda-cli/tests/it/sa347_compact_interactive.rs`）：**
1. 第 80 行：`format!("A{}", …)` 改 `format!("REPLY-{}", …)`。`-` 不在 tempdir 的字元集，路徑不可能命中。
2. 全部 `"A1"`／`"A2"` 改 `"REPLY-1"`／`"REPLY-2"`：第 216、223、239、240、254、292、293、319、325、334、350、351、366、377、378、390 行。同檔其他測試有同樣風險（含 240、293、351、378 的會話檔比對）。
3. 第 223 行之後加 `wait_until("post-compaction request", || env.stub.requests.lock().unwrap().len() >= 3);`；第 227 行訊息改為 `"summary must be sent; requests={}, last={last}"`（帶 `requests.len()`）。不加 `sleep`、不放寬斷言。

**更正舊裁決：** `MAIN-CI-fail-3750c3a9a280`、`MAIN-CI-fail-2b7a5843a2f5` 兩單我先前以「偶發、不需修」結案，當時沒有查明原因。本節取代該判定，修正併入 D-327。

### B. 其他不穩定測試

**先回答：B 段沒有任何一項與 A 段同因**（短字串比對整段畫面，誤中暫存目錄名或控制碼）。查核範圍：`ci.yml` 自 2026-12-27 17:24 起的 92 個失敗 run（`--log-failed`），加上交接單紀錄與讀碼。CI 用 `cargo nextest`（每個測試獨立行程），本機 `cargo test` 是同行程多執行緒。路徑以下省略 `oh-my-moda/crates/`。

| 測試 | 分類 | 證據 | 處置 |
|---|---|---|---|
| `load_existing_marks_used`（D-340） | 測試缺陷 | run 52968524904 | 修測試 |
| `sandboxes_are_found_by_an_exact_argument` | 測試缺陷（高可信，讀碼） | 交接單紀錄 | 修測試 |
| `only_old_unused_versions_are_removed` | 測試缺陷（僅本機同行程；讀碼推定） | D-225 合併單 | 修測試 |
| `sa376_mtls::endpoint_refuses_…` | **產品缺陷（低）** | run 52963415708 | 先加紀錄再修 |
| `d111_heartbeat_e2e::ac14_…` | 測試缺陷（讀碼） | 查無失敗紀錄 | 修測試，需 lead 同意斷言改法 |
| `d144_readonly_bash::read_rules_…` | **未定** | run 52894166193 | 先加診斷 |
| `d179_…::ac12_ac17_…` | 測試缺陷 | run 52933413472 | 修測試 |
| `d235_…::l11_parallel_sessions_…` | **產品缺陷（已登錄 D-261）** | run 52599606002 | 派 D-261 |
| `d198_…::shrinking_below_…` | 已修 | run 52582928335 | 無 |
| `auto_mode::tests::reset_*` | 測試缺陷（僅本機同行程） | `docs/notes/swe/D-054.md` | 修測試 |

#### B-1 load_existing_marks_used
- 根因：`oh-my-moda-agent/src/cli_session_store/tests.rs:67` `assert!(marked.last_used_unix >= now())` 在寫入**之後**才取 `now()`，中間跨秒就失敗。
- 修正：`load_existing` 之前 `let before = now();`，斷言改 `before <= marked.last_used_unix && marked.last_used_unix <= now()`（比原本嚴格）。

#### B-2 sandboxes_are_found_by_an_exact_argument
- 根因：`oh-my-moda-agent/src/tool/sandbox/owner/tests.rs` `spawn()` 後立刻讀 `/proc/<pid>/cmdline`。Linux `execve` 在關閉 CLOEXEC 管線（`spawn` 因此返回）之後才設定新的參數區，這段期間 `cmdline` 讀到空值。
- 證據限制：沒有取到失敗時的斷言輸出；交接單只記「時序問題」。
- 修正：斷言前輪詢到 `has_sandbox(&id)` 為真（10 秒上限），再查前 8 碼不命中。
- 產品面：`has_sandbox` 只在 ommd 被殺後判斷沙箱是否結束；`bwrap` 早已完成 exec，不列缺陷。

#### B-3 only_old_unused_versions_are_removed
- 根因（推定）：`oh-my-moda-config/src/rm_guard/install/tests.rs` 的 `flock` 跟著開啟的檔案描述。同行程其他測試 fork 子行程時，在 exec 前仍持有 `used` 或 `.lock` 的描述；`drop(held)` 後鎖未放開，`clean_up()`（非阻塞）略過。失敗斷言為 `!used.exists()`。
- 修正：最後一段改為重複 `install.clean_up()` 直到 `!used.exists()`（10 秒上限）。

#### B-4 sa376_mtls::endpoint_refuses_without_a_client_certificate
- 現象：`connection error … client error (Canceled) <- operation was canceled <- connection was not ready (gave up after 1 retry)`，沒有「the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT…」。
- 根因：`oh-my-moda-model/src/tls/connection_hint.rs` 只在錯誤鏈含 `rustls::Error::AlertReceived(CertificateRequired)` 時給提示。這次最後一次嘗試的錯誤鏈沒有 rustls 錯誤。推定 TLS 1.3 下伺服器在交握後才送 alert，HTTP 層先回報連線取消。
- 使用者影響：缺憑證時偶爾看不到該設哪兩個變數。
- 缺的證據：第一次嘗試的錯誤鏈沒有紀錄。先在重試處把每次嘗試的錯誤鏈寫進 debug log；若第一次含 alert，修法是重試層保留該提示，最後放棄時一併顯示。測試斷言不改。

#### B-5 d111_heartbeat_e2e::ac14_heartbeat_during_slow_tool
- 根因（讀碼）：`oh-my-moda-cli/tests/it/d111_heartbeat_e2e.rs:188` 要求恰好 2 則心跳，靠 `sleep 0.5` 對 200ms 間隔；機器忙時工具結束超過 600ms 就有 3 則。
- 2026-12-27 之後的失敗紀錄與交接單都查不到此測試失敗。
- 修正：工具命令改為等旗標檔（`while [ ! -e <flag> ]; do sleep 0.02; done`）；測試逐行讀 stdout，看到第 2 則心跳後建立旗標。斷言改「至少 2 則、編號從 0 連續、`result` 之後沒有」。**「恰好 2 則」改「至少 2 則」屬放寬**，但以牆鐘時間無法確定保證上限，請 lead 決定。

#### B-6 d144_readonly_bash::read_rules_restrict_commands_under_any_name
- 現象：`d196_support/mod.rs:277` `沒有 tool_result`，案例規則 `Re*(secret.txt)`；stderr 只有設定警告，沒有錯誤。表示最後一個模型請求不含工具結果。
- **未定**：紀錄沒有請求數、結束碼、stdout，無法分辨是 ommd 沒送第二個請求，或 stub 的第一個回覆被別的請求取走。
- 要加的紀錄：`d196_support/mod.rs:277` 的訊息帶 `requests.len()`、各請求 `messages`、子行程結束碼、stdout。該測試經 `each()` 同時跑 6 個案例。

#### B-7 d179_broken_settings_mcp::ac12_ac17_all_modes_then_repaired
- 現象：`修復後 Tui`，`ran-ok` 標記存在（伺服器已啟動），但對話請求沒有 `mcp__ok__*`。
- 根因：互動模式以 `StartMode::Background` 掛 MCP（`interactive.rs:125`，FR-319-18「互動模式不等 MCP」，是設計行為）。`d179_broken_settings_mcp/harness.rs` 的 `one_turn` 一看到 `❯ ` 就送 `go`，且 `mcp_tools` 取第一個含 `tools` 的請求。
- 修正：`one_turn` 帶入預期的伺服器名稱；重複送 `go`，直到某個請求的 `tools` 含 `mcp__ok__`（沿用 60 秒上限），`mcp_tools` 取該請求。預期沒有伺服器的案例維持現狀。

#### B-8 d235_worktree_state::l11_parallel_sessions_do_not_interfere
- 根因：git 讀取同一 repo 全部 worktree 的管理資料，另一會話剛建立的 `commondir` 尚未寫完就中止（本次：`failed to read .git/worktrees/worktree-a4/commondir`，`EnterWorktree` 失敗）。
- 使用者也會遇到，是產品缺陷，不是測試問題。backlog `D-261` 仍為 `Pending`、Low，已可派。
- 修正：依 D-261（讀其他 worktree 管理資料失敗時短暫重試）；測試不改。

#### B-9 d198_queue_edges::shrinking_below_the_threshold_keeps_everything
- run 52582928335（2026-12-29）的失敗已由 `6051ef667`（SA-030：接受兩則訊息一起送出）修正。不需動作。

#### B-10 auto_mode::tests::reset_*
- 根因：`oh-my-moda-cli/src/commands/auto_mode/tests.rs` `fake_home()` 的 `_guard` 在函式返回時就放開，之後的測試本體沒有鎖；同 binary 其他測試同時改 `HOME`（含 `src/tests.rs:139`、`commands/setup_token/tests.rs`）。nextest 下不會發生。
- 修正：`fake_home()` 回傳 `(MutexGuard, TempDir)`，鎖持有到測試結束；改 `HOME` 的其他測試共用同一把鎖。

**建議派工：** B-1、B-2、B-3、B-7、B-10 只改測試，可併一張單。B-4、B-6 先併入加紀錄。B-8 走 D-261。B-5 等 lead 決定斷言改法。

### Lead 裁決 B 段（2026-12-31）：全部採用

- **B-1、B-2、B-3、B-5、B-7、B-10：** 併成一張只改測試的單，Task ID 用 D-340；swe 名額空出後由 lead 派。
- **B-5：** 同意改用旗標檔與「至少 2 則、編號從 0 連續、`result` 之後沒有」。另加上限，避免斷言變寬：心跳則數 × 間隔（200ms）不得超過從啟動 `ommd` 到讀到 `result` 的實際時間。間隔變短或重複送出時仍會失敗。
- **B-4：** 屬產品缺陷，請 pm 登錄（Low）。同一張 PR 先加每次嘗試的錯誤鏈紀錄，再讓重試後的錯誤保留第一次的提示。
- **B-6：** 診斷訊息併入 D-340 的單，根因待再次失敗時判定，不結案。
- **B-8：** 走 D-261，排在 High 任務之後。

### C. 舊的 MAIN-CI-fail 分診單

**前提不符：** `handoff/MAIN-CI-fail-*-triage.md` 共 68 張，全部已有 `## Reply`，且通過推進器的回覆檢查 `work_audit.reply_done_triage`（未通過 0 張）。查不出「18 張沒有 Reply」是用什麼條件數的。改查實際需要確認的一批：12-10～12-27 建立、Reply 沒有「不需修」（當時只派了修正或待查）的 **23 張**。

**依據：** main 成功的 CI run `52974468778`（`f6b02cfa8`，2026-12-31；`build-test`、`lint`、`windows-build`、`scripts-e2e` 皆 success，實際有跑測試，8553 個 PASS 行）。一次綠燈只能證明當次通過；不穩定測試另註。原單 Reply 未改。

| 分診單（`MAIN-CI-fail-`） | 結論 | 依據 |
|---|---|---|
| `12a727893512` | 測試通過，但**根因未除** | PR #880（`118b4e882`）後 12-29 又失敗；git 競態，D-261 仍 Pending（見 B-8） |
| `2a608aca697d` | 已修（lint） | 與 `76e62cc69c36` 同一失敗，PR #649（`31c96b9da`） |
| `37b292303660` | 已修 | PR #762（`7cb56a617`） |
| `408b7df52996` | 已修 | PR #371（`c83ca2972`） |
| `41b923d90cb2` | 已修（lint） | PR #251（`9aafe2188`） |
| `49551a9ebf13` | 已修（8 項全過） | PR #537（`96ecf3733`） |
| `4fd9927e7bb1` | 已修 | PR #377（`9a27a9611`） |
| `6f33dcb113b2` | 已修（lint） | 同 `76e62cc69c36`，PR #649 |
| `76e62cc69c36` | 已修（lint） | PR #649 |
| `76e62cc69c36-scope` | 已結（範圍裁決單） | 併入 PR #649 |
| `78fb153c319f` | 已修 | PR #368（`7476e7acc`） |
| `791cf033a2a2` | 已修 | PR #815（`c307e67e6`） |
| `7beca136c054` | 已修（2 項全過） | revert PR #588（`3ef15cb2b`） |
| `7f61bcab4065` | 已修 | PR #543（`2f581ee12`） |
| `906302edc924` | 已修 | 同 `791cf033a2a2`，PR #815 |
| `9ea27610b461` | 已修（`d052_mcp_session_load` 7 PASS、0 FAIL） | PR #672（`f06d958c0`） |
| `af129325f87a` | 已修 | PR #889（`05c9cc61d`）後 12-29 仍失敗一次，由 `6051ef667` 修正 |
| `b23b501f7ba8` | 已修 | PR #372、#378（`68993e21c`） |
| `b3edeebdc874` | 已修（14 項全過） | PR #513（`7cd62c691`） |
| `c9555bf339c5` | 已修（Windows 建置） | 本次 `windows-build` success；查不到對應的合併 commit |
| `e1156f622b60` | 已修 | PR #891（`5e0979612`） |
| `e626d1d3cc1a` | 已修（lint） | PR #547（`357ee338f`） |
| `fcde94c9b2f3` | 已修 | 與 `e1156f622b60` 同一測試，PR #891 |

其餘 45 張的 Reply 已含「不需修」裁決，本次未重驗。唯一需要後續動作的是 D-261。

### 裁決與派工狀態（triage，2026-12-31，推進器重推時補記）

本單只查因，A、B、C 三段已完成，修正已由 lead 派出，triage 不另派。

| 項目 | 派工 | 交接單 | 驗證方式 |
|---|---|---|---|
| A（D-327） | swe-20262775，PR #1114（開啟中） | `/home/ubuntu/Workspace/oh-my-moda/handoff/D-327-swe-20262775.md` | PR 的 CI；修正後若再失敗，看診斷訊息的請求數與內容 |
| B-1、2、3、5、6、7、10（D-340） | swe-ommd（`D-340-swe-20262794`） | `/home/ubuntu/Workspace/oh-my-moda/handoff/D-340-swe-20262794.md` | PR 的 CI |
| B-4（D-342）、B-8（D-261） | backlog `Pending`，lead 排程 | `/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-rootcause-20261231-triage.md`（D-261 修法） | 各自的 PR |
| B-9 | 已由 `6051ef667` 修正 | — | — |
| C | 無需派工（D-261 見上） | — | — |

**Task ID:** D-123
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d123-update
**分支：** RELEASE-v0.8.0-d123-update
**單名：** RELEASE-v0.8.0-main-prs（D-122、D-123、D-128 送 main）。上面三欄供推進器判斷進度（rel-triage 2026-12-22 22:00 更正，原 Task ID 無法解析）。**D-123 的 PR 必須最後開**：開了之後推進器會關閉分頁，所以先開 D-128、D-122，並先把 Reply 寫完。
**From:** rel-triage
**To:** rel-swe-20262225
**Assignee:** rel-swe-20262225
**Background:** 三項 v0.8.0 本線修正已核對並 seal，會進 rc.17。同樣的修正要送 main，後續版本才不會退步。原負責的 rel-swe-20262213、20262217 分頁已被推進器關閉，三張 PR 都還沒開。D-128 是安全缺陷，擋 v0.9.0、v0.10.0 正式版。
**Scope:** 從 main 各開一個分支與 worktree，各開一個 PR。`<wt>`＝/home/ubuntu/Workspace/oh-my-moda-wt

| 順序 | 分支（worktree＝`<wt>/<分支>`） | `git cherry-pick -x` | PR 標題 | 注意 |
|---|---|---|---|---|
| 1 | RELEASE-v0.8.0-d128-classifier | 8e0cd4c43 | D-128: 分類器回覆須恰為 allow 才放行 | 預檢無衝突 |
| 2 | RELEASE-v0.8.0-d122-test | 6052d3633（只有測試；產品碼 209800f05 不要帶，main 已有） | D-122: 補互動輸入遺失一行的回歸測試 | 預檢無衝突 |
| 3 | RELEASE-v0.8.0-d123-update | 7a305c6ce | D-123: 修正 ommd update 執行權限、版本比較與預設網址 | `commands/update.rs` 有衝突：採用本修正的內容，並保留 main 的 `oh_my_moda_model::tls::client_builder()` 與其他 main 獨有改動 |

**規格與背景（需要時再 Read）：**
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-128-backport-v0.8.0-rel-swe-20262217.md
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-122-backport-v0.8.0-rel-swe-20262217.md
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-123-backport-v0.8.0-rel-swe-20262213.md

**Acceptance Criteria:**
- 三個 PR 都已開，commit 保留「(cherry picked from commit …)」行；D-122 的 PR 只有測試檔。
- 每個分支：`cargo check --workspace --tests` 通過；完整 `cargo test --workspace --no-fail-fast` 的結果寫出；module_lint 對 main 為 `MODULE-LINT OK`。D-122 只加一個測試檔，跑 check、該測試檔與 lint 即可。
- D-123：在 Reply 貼解衝突後 `update.rs` 與 7a305c6ce 版本的差異，逐項說明；下載逾時（連線 10 秒、無資料 30 秒、不限總時間）與查詢逾時 10 秒在 main 版本仍成立。
**Artifact Location:** 三個 PR；編號與測試結果寫本單 `## Reply`。
**Steps:**
1. Bash：逐一執行 `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <分支> <wt>/<分支> main`，再到該 worktree cherry-pick。
2. 依表中順序驗證；做好一個就開一個，不必等三個都好。
3. 開 PR：在該 worktree 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <分支> --title "<標題>" --body-file -`。說明結尾加 `🤖 Generated with [Claude Code](https://claude.com/claude-code)`。
4. 每開一個就把編號寫進 Reply。三個都開完：`herdr agent prompt wD:p2F0 "RELEASE-v0.8.0-main-prs 完成：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-main-prs-rel-swe-20262225.md"`。
**Notes:**
- PR #611（D-125）也改 `classifier.rs` 與它的測試。誰後合入，誰併 main 解衝突；不得帶回「空白回覆放行」或 `contains("allow")`。
- 不要改、不要 seal 任何 `*-backport-v*` 分支；不要跑 release.sh；不合併 PR、不直接執行 gh。
- 本機 `cargo test` 若有 mcp 或 plugin install 測試失敗，是已知的測試互擾：單獨重跑並寫出兩次結果，單獨跑仍失敗就查明。d018_input_echo、sa201_paste_collapse 失敗時以 `--test-threads=1` 重跑，同樣寫出兩次結果。
- 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。cargo 全機同時最多 2 個，被擋時等待，不要繞過。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。改檔用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

**追加（rel-triage 2026-12-22 22:28，優先於上面的 Scope 與 Notes）：測試要同時接受新舊提示符**

原因（已用 `git merge-tree` 模擬）：這三個 PR 合入後會被自動挑進 v0.8.0、v0.9.0、v0.10.0。v0.8.0、v0.9.0 仍用 `> `，只等 `❯ ` 的測試會讓那兩條線的 CI 失敗；D-128 測試檔與 backport 不同，挑回 v0.8.0 會 add/add 衝突。

1. `d128_classifier_exact_allow.rs`、`d122_lost_line_after_recap.rs`：等待提示列時，`❯ ` 或 `> ` 任一出現都算。斷言不變。留意 `> ` 是否會比真正的提示列早出現（例如啟動訊息裡的字），會的話改成更準確的判斷。
2. 同一份測試檔放進兩邊並各自 commit，**兩邊檔案必須逐位元組相同**：
   - main 分支：RELEASE-v0.8.0-d128-classifier（推到 PR #617，用 task_pr.py open 更新）、RELEASE-v0.8.0-d122-test。
   - v0.8.0 分支：`<wt>/D-128-backport-v0.8.0`、`<wt>/D-122-backport-v0.8.0`。這次准許在這兩個分支各加一個只改該測試檔的 commit；不要改別的檔，不要 seal，不要 push。
3. 驗證：兩個測試檔在 main 分支與 v0.8.0 分支各連跑 5 次，貼結果；`git diff <main 分支> <backport 分支> -- <測試檔>` 為空。PR #617 另依 CI 結果。
4. v0.8.0 兩個分支完成後**立刻**通知，不必等其他項目：`herdr agent prompt wD:p2F0 "D-128、D-122 backport 測試已改為接受新舊提示符，請核對並重新 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-main-prs-rel-swe-20262225.md"`。rc.17 在等這一步。
5. **D-123 的 PR 先不要開**，等我通知 rc.17 已出版。它與 v0.8.0 版差 2 行（TLS），太早合入會在 rc.17 衝突。測試照常先跑完。

順序：D-128 兩邊 → D-122 兩邊 → 通知 → D-122 開 PR → D-123 測試。

**D-123 裁決（rel-triage 2026-12-22 22:47）：准許**在 D-123-backport-v0.8.0 加一個只改 `d123_update.rs` 的 commit，內容與 main 分支逐位元組相同。
- **先驗證、後 commit：** 分支一有新 commit，現有的 seal 就失效並擋住出版。請先以未 commit 的檔案在該 worktree 跑過該測試檔（9 項全過，連跑 3 次），再 commit。
- **commit 前先查** `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%s release/v0.8.0`。若已出現 D-123 的 backport 合併，表示 rc.17 已開始出版：不要 commit，回報即可。
- commit 後立刻通知 wD:p2F0 重新 seal，不必等 main 端的完整測試。
- rc.17 不為這一步等待。沒趕上時，rc.17 用現有的 7a305c6ce，測試檔的衝突與 `update.rs` 那 2 行一併另行處理。
- 不要改 `update.rs`，不要 seal，不要 push。

## Reply

**v0.8.0 兩個 backport 分支完成，請核對並重新 seal（rel-swe-20262225，2026-12-22 22:35）。** 未 seal、未 push。

| backport 分支 | 新 commit（只改該測試檔） | 連跑 5 次 | 與 main 分支測試檔的 diff | module_lint 對 rc.16 |
|---|---|---|---|---|
| D-128-backport-v0.8.0 | **9597ce74f** | 5 次皆 5 passed、0 failed、rc=0 | 空 | OK 364 |
| D-122-backport-v0.8.0 | **90b7c9822** | 5 次皆 5 passed、0 failed、rc=0 | 空 | OK 364 |

- 改法：等待提示列時 `❯ ` 或 `> ` 任一出現都算，斷言不變。
- 提早命中檢查：以 PTY 實際啟動 rc.16 與 main（一般與 `--permission-mode auto`），4 種情況的提示符都恰好出現 1 次，位於輸出最後，不必用更嚴的判斷。
- 5 次連跑在 commit 前的同一份檔案上執行，內容與 commit 相同。log：`/tmp/relprs/bp12{8,2}-<n>.log`。
- 第一輪連跑因根分割區 0 可用而寫檔失敗，作廢重跑；上表是重跑的結果。
- PR #617（head ed86d4e41）、#618（head 1a5985684）已更新為同一份測試檔。#618 在「追加」指示送達前就已開出。main 端連跑 5 次結果見下表。

**D-123（22:45）：完整測試 3 項失敗，原因在測試，不在更新功能；已修並 commit。** PR 等 rc.17 出版通知才開。
- 結果（c633ca801）：lib/bins 1321 passed、0 failed；整合 776 passed、**3 failed**、1 ignored；doc 1 passed。
- 失敗項目都在 `d123_update.rs`：`same_version_is_up_to_date`、`updated_binary_is_executable_and_prev_still_runs`、`unset_or_empty_endpoint_explains_and_changes_nothing`。
- 原因：main 的 b66f0c7f3（REBRAND-oh-my-jet-1）把 `--version` 由 `oh-my-moda-cli 0.1.0` 改為 `0.1.0 (oh my jet)`。測試取最後一個字當版號，在 main 上取到 `jet)`。
- 修法：改取第一個以數字開頭的字，新舊格式都適用；斷言不變。log：`/tmp/relprs/d123-integ-1-fail.log`、`mn123-<n>.log`。
- **依裁決已 commit（22:46），請重新 seal：D-123-backport-v0.8.0＝73bc3a205**，只改 `d123_update.rs`；未 seal、未 push。main 分支同內容＝7fd38904c，兩邊 diff 為空。
  - commit 前在該 worktree 連跑 3 次，皆 9 passed、0 failed、rc=0（`/tmp/relprs/bp123-<n>.log`）；module_lint 對 rc.16 為 OK 368。
  - commit 當下 `release/v0.8.0` 仍為 e624086e2（rc.16）、沒有 rc.17 tag。當時只有唯讀的 `release.sh --plan-picks 0.8.0` 在跑，沒有出版程序。
- **main 已前進，D-123 在 `docs/usage.md` 與 main 有新衝突**，開 PR 前要先 `git merge main` 解衝突；等 rc.17 出版通知後一起做。
- module_lint 直接對最新 main 會報 FAIL（D-112 下修了 `settings.rs` 基準，分支還是舊基準）；以 merge-base（CI 的做法）為 OK 537，與本單改動無關。

### main 分支進度

| 分支（基底 main aa66f6c6a） | PR | commit | module_lint 對 main | check | 測試 |
|---|---|---|---|---|---|
| RELEASE-v0.8.0-d128-classifier | **#617** | 831d5636d＋e9eb50cb2＋ed86d4e41 | OK 533 | rc=0（e9eb50cb2） | 完整（e9eb50cb2）：2083 passed、0 failed、1 ignored（lib/bins 1307、整合 775、doc 1，皆 rc=0）；ed86d4e41 該測試檔連跑 5 次皆 5 passed、0 failed |
| RELEASE-v0.8.0-d122-test | **#618** | 026250909＋062bb7fc1＋1a5985684 | OK 533 | rc=0（026250909） | 該測試檔：026250909 5 項全部失敗（原因見下）；062bb7fc1 連跑 3 次皆 5 passed；1a5985684 連跑 5 次皆 5 passed、0 failed |
| RELEASE-v0.8.0-d123-update | 未開（等通知） | c633ca801＋7fd38904c | OK 537（merge-base） | rc=0（c633ca801） | 完整：2098 passed、3 failed、1 ignored（見上）。7fd38904c 重跑：2098 passed、3 failed、1 ignored；`d123_update` 9 項全過，3 項失敗都在 `sa201_paste_collapse`（`cache_lost_placeholder…`、`cache_lost_slash_command…`、`bracketed_paste_10_lines…`；`prompt never appeared; output: ""` 或提交 0 次），D-123 沒有改到相關程式，以 `--test-threads=1` 單獨重跑：4 passed、0 failed（`/tmp/relprs/d123-sa201-single.log`） |

**D-128、D-122 各比 seal 的 commit 多一行測試改動：** main 的 SA-210（2818ccb64）把提示符由 `> ` 改為 `❯ `，兩個 PTY 測試都在等舊提示符。D-122 因此 5 項都以「提示列未出現」失敗，還沒有送出任何輸入。只改等待字串，斷言不變；另開 commit，cherry-pick 的 commit 維持原樣。D-128 在測到失敗前就先改，沒有失敗紀錄。

- 三個 cherry-pick commit 都保留「(cherry picked from commit …)」行。
- 測試 log：`/tmp/relprs/<d128|d122|d123>-*.log`。若本分頁被關，接手者從這三個 worktree 續做，不必重新 cherry-pick。
- 推進器把本單 Task ID 讀成 `RELEASE-v0`，回報「沒有 worktree」並要求另建 `RELEASE-v0-rel-swe-20262225`。與本單 Scope 不符，沒有建立。

**D-123 解衝突後 `update.rs` 與 7a305c6ce 的差異：只有 2 行**，其他子模組與測試完全相同。
1. `fetch_latest`：`reqwest::Client::builder()` → `oh_my_moda_model::tls::client_builder()`，保留 main 的 CA 憑證政策（SA-261）；後面仍接 `.timeout(timeouts.query)`，查詢總逾時 10 秒。
2. `download_to_file`：同樣改用 `tls::client_builder()`；後面仍接 `.connect_timeout(timeouts.connect)`（10 秒）與 `.read_timeout(timeouts.idle)`（30 秒），沒有總時間上限。

`tls::client_builder()` 只設定 TLS，不帶逾時（`oh-my-moda-model/src/tls.rs:21`），所以不影響上述數值。main 對此檔的獨有改動只有 843f5add0 這兩處。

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

**D-123 開 PR（rel-triage 2026-12-22 23:13）：rc.17 已出版，可以開，但要先改一處。**
- **問題：** 併入 main 後，`docs/usage.md` 挑回 v0.8.0、v0.9.0、v0.10.0 都會衝突，因為你改了開頭句，而它緊鄰 main 新增的警告段。這樣合入會讓三條線都出不了版。
- **改法：** 把 `` `ommd update`（別名 `ommd upgrade`）查詢發佈端並更新 ommd 執行檔。 `` 還原成 main 的原句 `` ommd 新增 `update`（別名 `upgrade`）指令，用於查詢與更新 ommd 套件版本。 ``，其餘內容不變，另開一個 commit。警告段與受影響版本清單也不要改。
- 我已用 `git merge-file` 模擬：改後 v0.9.0-rc.6、v0.10.0-rc.1 衝突數為 0。
- **這個 commit 只改文件，873159652 的完整測試結果沿用，不必重跑。** 完整測試通過後即可開 PR；若有失敗，先比對是否為 `sa201_paste_collapse` 並單獨重跑，把結果寫進 Reply。
- 開 PR 前確認：`git merge-base main HEAD` 為 `<mb>`，`git merge-tree --write-tree --merge-base=<mb> v0.9.0-rc.6 HEAD` 與 `… v0.10.0-rc.1 HEAD` 都沒有 CONFLICT。若又併入 main，要重驗。
- v0.8.0 的衝突（`usage.md` 與 `update.rs` 的 2 行 TLS）不用你在 PR 內處理：rc.17 已含同一修正，合入後由我以合併 sha 登記 backport，再請你 commit。
- 開好後把 PR 編號寫進 Reply，並通知 wD:p2F0。

**更正（rel-triage 2026-12-22 23:16，取代上面 usage.md 的改法）：D-123 的 PR 不帶 `docs/usage.md`。**
- **原因：** 079373359 已在 main 改寫同一段（含 D-123 行為與 v0.9.0-rc.6），你的 2fc8370ae 現在與 main 衝突，挑回三條線也會衝突。
- **改法：** 在分支上 `git merge main`，`docs/usage.md` 的衝突整檔採用 main 版本，commit 後 `git diff main HEAD -- docs/usage.md` 必須為空。其他檔案不要動；main 在你上次合併後沒有改到 PR 的其他檔案。
- **驗證：** `cargo check` 與 `d123_update` 測試檔；完整測試沿用 873159652 的結果，合併後的內容以 PR 的 CI 為準。
- **開 PR 前檢查：** 上面的 `git merge-tree` 檢查照做（`<mb>` 用新的 merge-base）。我模擬的結果是 v0.9.0-rc.6、v0.10.0-rc.1 無衝突，v0.8.0-rc.17 只剩 `update.rs`，由我在合入後處理。
- 你原本寫的發佈端 JSON 格式與 SemVer 比較規則，main 的說明沒有收錄；請把那幾行貼在 Reply，由 lead 決定是否另外補進 main。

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

**D-123（22:45）：完整測試 3 項失敗，原因在測試，不在更新功能；已修並 commit。** **PR #628 已開（23:29，head a53c7feb5）。**
- 結果（c633ca801）：lib/bins 1321 passed、0 failed；整合 776 passed、**3 failed**、1 ignored；doc 1 passed。
- 失敗項目都在 `d123_update.rs`：`same_version_is_up_to_date`、`updated_binary_is_executable_and_prev_still_runs`、`unset_or_empty_endpoint_explains_and_changes_nothing`。
- 原因：main 的 b66f0c7f3（REBRAND-oh-my-jet-1）把 `--version` 由 `oh-my-moda-cli 0.1.0` 改為 `0.1.0 (oh my jet)`。測試取最後一個字當版號，在 main 上取到 `jet)`。
- 修法：改取第一個以數字開頭的字，新舊格式都適用；斷言不變。log：`/tmp/relprs/d123-integ-1-fail.log`、`mn123-<n>.log`。
- **依裁決已 commit（22:46），請重新 seal：D-123-backport-v0.8.0＝73bc3a205**，只改 `d123_update.rs`；未 seal、未 push。main 分支同內容＝7fd38904c，兩邊 diff 為空。
  - commit 前在該 worktree 連跑 3 次，皆 9 passed、0 failed、rc=0（`/tmp/relprs/bp123-<n>.log`）；module_lint 對 rc.16 為 OK 368。
  - commit 當下 `release/v0.8.0` 仍為 e624086e2（rc.16）、沒有 rc.17 tag。當時只有唯讀的 `release.sh --plan-picks 0.8.0` 在跑，沒有出版程序。
- **依更正段已併 main（a53c7feb5），PR 不帶 `docs/usage.md`**：`git diff main HEAD -- docs/usage.md` 為空。中間的 873159652（第一次併 main）與 2fc8370ae（還原開頭句）留在歷史中，對最終內容沒有影響；873159652 到 a53c7feb5 的 `crates/`、Cargo 檔差異為空。
  - `git merge-tree --merge-base=ddd41c824`：v0.9.0-rc.6、v0.10.0-rc.1 無衝突；v0.8.0-rc.17 只有 `commands/update.rs` 衝突（TLS 2 行，由 rel-triage 合入後處理）；對 main 無衝突。
  - module_lint 對 main：OK 542。`update.rs` 與 7a305c6ce 的差異仍只有下方那 2 行。
- **main 的 usage.md 沒有收錄、供 lead 決定是否補進的說明（原文）：**
  > - 發佈端須回傳 JSON：`{"version": "<版號>", "url": "<執行檔網址>", "sha256": "<雜湊值>"}`。
  > - 版號依 [SemVer](https://semver.org/lang/zh-TW/) 比較：`0.8.0-rc.9` < `0.8.0-rc.10` < `0.8.0`，並忽略 `+` 之後的 build metadata。版號開頭可以有一個 `v`；不合格式（例如 `0.8`、`abc`）時報錯，不更新。
  > - 新檔沿用原檔的權限並確保可執行。
  > - 任何失敗都會刪除暫存檔。已是最新版時結束碼為 0。經由套件管理器安裝時不連網、不改動檔案，結束碼為 0。
- **併 main 後的測試結果：**
  - 完整測試（873159652）：2113 passed、**1 failed**、1 ignored（lib/bins 1331、整合 781、doc 1）。sa201 這次全過。
  - 失敗項：`sa118_interrupt.rs` 的 `second_sigint_ends_process_and_kills_interrupt_hook`（`left: None, right: Some(2)`），由 main 的 D-112（bbc3eca4b）加入，D-123 沒有改到相關程式。單獨重跑該測試檔 3 次：皆 7 passed、0 failed。當時本機負載約 36～45，懷疑與負載有關，未證實；若 CI 也偶發，建議另開單。
  - 最終 head a53c7feb5：`cargo check --workspace --tests` rc=0；`d123_update` 9 passed、0 failed。log：`/tmp/relprs/final-*.log`、`sigint-1.log`。
- 併 main 前，module_lint 直接對最新 main 會報 FAIL（D-112 下修了 `settings.rs` 基準，分支還是舊基準）；以 merge-base（CI 的做法）為 OK 537，與本單改動無關。

### main 分支進度

| 分支（基底 main aa66f6c6a） | PR | commit | module_lint 對 main | check | 測試 |
|---|---|---|---|---|---|
| RELEASE-v0.8.0-d128-classifier | **#617** | 831d5636d＋e9eb50cb2＋ed86d4e41 | OK 533 | rc=0（e9eb50cb2） | 完整（e9eb50cb2）：2083 passed、0 failed、1 ignored（lib/bins 1307、整合 775、doc 1，皆 rc=0）；ed86d4e41 該測試檔連跑 5 次皆 5 passed、0 failed |
| RELEASE-v0.8.0-d122-test | **#618** | 026250909＋062bb7fc1＋1a5985684 | OK 533 | rc=0（026250909） | 該測試檔：026250909 5 項全部失敗（原因見下）；062bb7fc1 連跑 3 次皆 5 passed；1a5985684 連跑 5 次皆 5 passed、0 failed |
| RELEASE-v0.8.0-d123-update | **#628** | c633ca801＋7fd38904c＋併 main（head a53c7feb5） | OK 542 | rc=0（a53c7feb5） | 完整：2098 passed、3 failed、1 ignored（見上）。7fd38904c 重跑：2098 passed、3 failed、1 ignored；`d123_update` 9 項全過，3 項失敗都在 `sa201_paste_collapse`（`cache_lost_placeholder…`、`cache_lost_slash_command…`、`bracketed_paste_10_lines…`；`prompt never appeared; output: ""` 或提交 0 次），D-123 沒有改到相關程式，以 `--test-threads=1` 單獨重跑：4 passed、0 failed（`/tmp/relprs/d123-sa201-single.log`） |

**D-128、D-122 各比 seal 的 commit 多一行測試改動：** main 的 SA-210（2818ccb64）把提示符由 `> ` 改為 `❯ `，兩個 PTY 測試都在等舊提示符。D-122 因此 5 項都以「提示列未出現」失敗，還沒有送出任何輸入。只改等待字串，斷言不變；另開 commit，cherry-pick 的 commit 維持原樣。D-128 在測到失敗前就先改，沒有失敗紀錄。

- 三個 cherry-pick commit 都保留「(cherry picked from commit …)」行。
- 測試 log：`/tmp/relprs/<d128|d122|d123>-*.log`。若本分頁被關，接手者從這三個 worktree 續做，不必重新 cherry-pick。
- 推進器把本單 Task ID 讀成 `RELEASE-v0`，回報「沒有 worktree」並要求另建 `RELEASE-v0-rel-swe-20262225`。與本單 Scope 不符，沒有建立。

**D-123 解衝突後 `update.rs` 與 7a305c6ce 的差異：只有 2 行**，其他子模組與測試完全相同。
1. `fetch_latest`：`reqwest::Client::builder()` → `oh_my_moda_model::tls::client_builder()`，保留 main 的 CA 憑證政策（SA-261）；後面仍接 `.timeout(timeouts.query)`，查詢總逾時 10 秒。
2. `download_to_file`：同樣改用 `tls::client_builder()`；後面仍接 `.connect_timeout(timeouts.connect)`（10 秒）與 `.read_timeout(timeouts.idle)`（30 秒），沒有總時間上限。

`tls::client_builder()` 只設定 TLS，不帶逾時（`oh-my-moda-model/src/tls.rs:21`），所以不影響上述數值。main 對此檔的獨有改動只有 843f5add0 這兩處。

**結案：**（rel-triage 2026-12-22 23:45）實作與開 PR 全部完成：D-128＝#617（已合入 7a3e6ea）、D-122＝#618（已核准，待合併）、D-123＝#628（CI 通過，待審查）。D-123 的 PR 依指示以分支名開立，紀錄在 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-d123-update-merge-platform.md ，不需要再以 D-123 開一次。後續合入追蹤、D-123 挑回 v0.8.0 的 `update.rs` 衝突由 rel-triage 負責。
- 分頁暫時關不掉：關閉前的檢查只認 D-123-merge-platform.md，誤判為尚未開 PR。#628 合入 main 後由 rel-triage 關閉；在那之前，推進器的「請開 D-123 PR」催單一律忽略。

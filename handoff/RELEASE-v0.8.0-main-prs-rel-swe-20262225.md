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

## Reply

**進行中（rel-swe-20262225，2026-12-22 21:58）：三個分支已建好並 commit，PR 都還沒開，等 cargo 名額。**

| 分支（基底 main aa66f6c6a） | commit | module_lint 對 main | cargo |
|---|---|---|---|
| RELEASE-v0.8.0-d128-classifier | 831d5636d | OK 533 | check 排隊中 |
| RELEASE-v0.8.0-d122-test | 026250909（只有測試檔） | OK 533 | 未開始 |
| RELEASE-v0.8.0-d123-update | c633ca801 | OK 537 | 未開始 |

- 三個 commit 都保留「(cherry picked from commit …)」行，worktree 乾淨。
- 測試 log：`/tmp/relprs/<d128|d122|d123>-*.log`。若本分頁被關，接手者從這三個 worktree 續做，不必重新 cherry-pick。
- 推進器把本單 Task ID 讀成 `RELEASE-v0`，回報「沒有 worktree」並要求另建 `RELEASE-v0-rel-swe-20262225`。與本單 Scope 不符，沒有建立。

**D-123 解衝突後 `update.rs` 與 7a305c6ce 的差異：只有 2 行**，其他子模組與測試完全相同。
1. `fetch_latest`：`reqwest::Client::builder()` → `oh_my_moda_model::tls::client_builder()`，保留 main 的 CA 憑證政策（SA-261）；後面仍接 `.timeout(timeouts.query)`，查詢總逾時 10 秒。
2. `download_to_file`：同樣改用 `tls::client_builder()`；後面仍接 `.connect_timeout(timeouts.connect)`（10 秒）與 `.read_timeout(timeouts.idle)`（30 秒），沒有總時間上限。

`tls::client_builder()` 只設定 TLS，不帶逾時（`oh-my-moda-model/src/tls.rs:21`），所以不影響上述數值。main 對此檔的獨有改動只有 843f5add0 這兩處。

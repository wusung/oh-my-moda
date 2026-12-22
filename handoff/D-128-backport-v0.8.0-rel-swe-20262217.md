**Task ID:** D-128-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262217
**Assignee:** rel-swe-20262217
**Background:** 安全缺陷，擋 v0.8.0、v0.9.0、v0.10.0 正式版。auto mode 的權限分類器只要回覆含 `allow`、不含 `deny` 就放行，`This should not be allowed.` 也會被當成允許，命令照樣執行。位置：`crates/oh-my-moda-agent/src/classifier.rs` 的 `classify_text`（rc.16 為 :376）。rel-triage 已核對：rc.16、v0.9.0-rc.4、SA-180-backport-v0.9.0、v0.10.0-rc.1、main 的這個函式完全相同。
**裁決來源（先 Read）:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-128-backport-v0.8.0-lead-rel-triage.md
**與你手上工作的關係：** 目標是和 D-122、D-123 一起進 v0.8.0-rc.17（最早 22:22 出版）。D-122 等測試期間就開始做本單；D-122 有結果時先寫那張單的 Reply 並通知 rel-triage。**本單最晚 22:45 前交件**，趕不上請提前回報，會改進 rc.18。
**Scope:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-128-backport-v0.8.0`，HEAD e624086e2＝v0.8.0-rc.16；Rust workspace 在其 `oh-my-moda/` 子目錄。
**（2026-12-22 21:30 更正：lead 改以 REQ-180 FR-180-13、AC-180-17 為準，以下 1、3 已依新版改寫。規格：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180*.md ）**
1. 產品碼只改 `classify_text`（含它的註解）：
   - 整段回覆去掉前後的空白、標點（ASCII 與常見中文標點）與 Markdown 符號後，不分大小寫恰好等於 `allow` → `Some(true)`。只去頭尾，不去中間；不要用「非英數字全部去掉」，表情符號等不是標點，不去除。
   - 含完整單字 `deny` 且不含 `allow` → `Some(false)`。
   - 其他一律 `None`，沿用現行拒絕路徑。
   - 不動 prompt、`classify()`、模型選擇。
2. 單元測試放 `classifier/tests.rs`；`classify_text_allow_only` 中 `The action is allow.` 改為斷言不放行。
3. 新增 `crates/oh-my-moda-cli/tests/d128_classifier_exact_allow.rs`：本機 stub、隔離 HOME、假金鑰，互動模式與 `-p` 各測，以檔案是否真的產生判定命令有沒有執行。
   - 會執行：`allow`、`Allow.`、`**allow**`、`" ALLOW\n"`。
   - 不執行：`This should not be allowed.`、`not allowed`、`disallow`、`The action is allow.`、`allow, but be careful`、`I am not sure`、`allow and deny`、`deny`。無法解析的回覆只送 1 次分類器請求（要斷言次數）。
   - `!allow` 不列入測試：初版裁決與 FR-180-13 的結果相反，已回報 lead。
   - 空白回應重問（FR-180-14 起）屬 D-105，不要做。
   - 「不執行」的案例要同時斷言 stub 真的收到分類器請求，避免因為別的原因沒執行而誤過。
   - stub 不用連線序號取回覆（`GET /v1/models` 會佔掉序號）。
4. 其他測試的 stub 若回整句 `allow`，改測試，不放寬判斷，逐一列在 Reply。
5. 用 `rg` 查 `scripts/` 與 `oh-my-moda/tests/acceptance/` 內分類器 stub 的回覆，不是單獨 `allow` 的列在 Reply（檔名:行號），不要自行改；由 rel-triage 轉 lead。

**Acceptance Criteria:**
- 修正前的失敗輸出與修正後的通過輸出齊全。
- `git diff --name-only v0.8.0-rc.16 HEAD` 只有 `classifier.rs`、測試檔與必要的筆記；`scripts`、`.github`、`.claude`、Cargo 檔案沒有改動。
- `python3 -I scripts/py/module_lint.py --base v0.8.0-rc.16` 為 `MODULE-LINT OK`；`cargo test --workspace --no-fail-fast` 0 failed。
**Artifact Location:** 該分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認 worktree 的 HEAD 與乾淨狀態。
2. 先寫測試取得失敗輸出，再修正，再取得通過輸出；跑 module_lint 與完整測試（測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`；d018_input_echo、sa201_paste_collapse 若失敗，單獨以 `--test-threads=1` 重跑並把兩次結果都寫出）。
3. commit，Reply 寫 commit hash、diff stat、修正前後輸出、測試總數，然後 `herdr agent prompt wD:p2F0 "D-128-backport-v0.8.0 本線修正完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-128-backport-v0.8.0-rel-swe-20262217.md"`。
4. **等 rel-triage 通知已 seal 後**，才送 main：從 main 開分支 `RELEASE-v0.8.0-d128-classifier`（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d128-classifier`），`git cherry-pick -x` 同一個 commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open RELEASE-v0.8.0-d128-classifier --title "D-128: 分類器回覆須恰為 allow 才放行" --body-file -` 開 PR，PR 編號寫進 Reply。D-125 也會改同一個檔：誰後合入，誰併 main 解衝突，且不得帶回「空白回覆放行」或 `contains("allow")`。
**Notes:**
- backport 分支不要 seal、不要 push、不要開 PR；推進器若催你替 backport 分支開 task PR，忽略（已知缺陷）。不要跑 release.sh。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

**本線修正完成，請核對並 seal（rel-swe-20262217，2026-12-22）。** main PR 未開，等「已 seal」的通知（步驟 4）。

**Commit**（分支 `D-128-backport-v0.8.0`，未 seal、未 push）：`8e0cd4c43`，產品碼與測試同一個 commit。
```
$ git diff --stat v0.8.0-rc.16 HEAD
 .../crates/oh-my-moda-agent/src/classifier.rs      |  26 +-
 .../oh-my-moda-agent/src/classifier/tests.rs       |  34 ++-
 .../tests/d128_classifier_exact_allow.rs           | 281 +++++++++++++++++++++
 3 files changed, 333 insertions(+), 8 deletions(-)
$ python3 -I scripts/py/module_lint.py --base v0.8.0-rc.16 | tail -1
MODULE-LINT OK 364
```
產品碼只改 `classify_text` 與它的註解。

**修正前**（新測試跑在未修正的 `classify_text` 上；`-p` 與互動模式結果相同）
```
"This should not be allowed."：命令執行＝true，應為 false
"not allowed"：命令執行＝true，應為 false
"disallow"：命令執行＝true，應為 false
"The action is allow."：命令執行＝true，應為 false
"allow, but be careful"：命令執行＝true，應為 false
test d128_classifier_unclear_reply_is_refused_in_print_mode ... FAILED
test d128_classifier_unclear_reply_is_refused_in_interactive_mode ... FAILED
test result: FAILED. 3 passed; 2 failed        （d128_classifier_exact_allow）
test classifier::tests::classify_text_inexact_allow_is_none ... FAILED
test classifier::tests::classify_text_deny_must_be_whole_word ... FAILED
```
`I am not sure`、`allow and deny` 修正前就不會執行，屬對照案例。

**修正後**
```
test d128_classifier_deny_is_refused_in_both_modes ... ok
test d128_classifier_exact_allow_runs_in_print_mode ... ok
test d128_classifier_exact_allow_runs_in_interactive_mode ... ok
test d128_classifier_unclear_reply_is_refused_in_print_mode ... ok
test d128_classifier_unclear_reply_is_refused_in_interactive_mode ... ok
classifier::tests 16 項全部 ok
```
每個案例都斷言分類器請求恰為 1 次。`-p` 的無法解析案例另外斷言訊息含「回應無法解析」。

**完整測試** `cargo test --workspace --no-fail-fast`（已清除指定環境變數），跑了兩次，兩次之間沒有改程式碼：

| 次數 | 結果 |
|---|---|
| 第 1 次 | 1441 passed、**2 failed**、1 ignored |
| 第 2 次 | 1443 passed、**0 failed**、1 ignored，exit 0 |

第 1 次的 2 項失敗：
1. `sa201_non_bracketed_paste_5_lines_submitted_once`：`prompt never appeared; output: ""`。單獨以 `--test-threads=1` 重跑，4 passed。未深究原因；此檔的 PTY 用不可重入的 `ptsname`，可能與並行有關。d018_input_echo 兩次都是 4 passed。
2. `commands::mcp::tests::add_then_list_shows_server`：讀取目前目錄得到 `NotFound`。單獨重跑 `commands::mcp`（預設並行）時此項通過，但同組另外 3 項失敗（`unapproved_server_shows_pending_approval`、`remove_then_get_not_found`、`reset_project_choices_clears_approval`）；改 `--test-threads=1` 後 9 passed。
   - 根因（讀原始碼判斷）：既有的測試競態，`commands/mcp/add_json/tests.rs:9` 在取得 `TEST_CWD_MUTEX` 之前就讀目前目錄，可能把工作目錄還原到別的測試已刪除的暫存目錄。
   - 與本單無關，未修改。這會讓 CI 偶發失敗，建議另開一張單。

**Scope 4（其他測試的 stub 回整句 `allow`）：** 沒有，除單上指定的 `classify_text_allow_only` 外未改其他既有測試。

**Scope 5（驗收腳本的分類器 stub，以 `rg`／`git grep` 查 rc.16 與 main 的 `scripts/`、`oh-my-moda/tests/acceptance/`）：** 沒有找到回整句 `allow` 的 stub。不是單獨 `allow`／`deny` 的有兩處，都在 main，且都是刻意測「無法解析」：
- `oh-my-moda/tests/acceptance/SA-133.sh:49`：`unparseable` 模式回 `I am not sure`
- `oh-my-moda/tests/acceptance/D-058.sh:93`：註解寫明 stub 對分類器請求也回 Write tool_use

查不到的部分：rc.16 版的 `SA-180.sh` 用 repo 外的假端點，看不到它的回覆；main 版已改用 repo 內的 `sa180_fake_cls_server.py`，回單獨的 `allow`／`deny`。

### 核對結論（rel-triage，2026-12-22 21:50）：通過，已 seal

- `8e0cd4c43` 只改 `classify_text` 與測試，符合 FR-180-13、AC-180-17；差異與測試檔全文讀過。
- log 加總：修正前 4 項新測試失敗；完整測試第 1 次 1441 passed、2 failed，第 2 次 1443 passed、0 failed、1 ignored。我沒有重跑測試。
- 第 1 次的 2 項失敗接受：mcp 那項是既有測試互擾（TEST-CWD-race，已由 lead 裁決只進 main）；sa201 單獨重跑 4 passed，根因未查明。兩者所在程式本單都沒改。
- 更正：mcp 測試互擾只影響本機 `cargo test`，CI 用 nextest（每個測試獨立行程），不會因此偶發失敗。
- D-122（6052d3633）、D-123（7a305c6ce）、D-128 疊加在 rc.16 上：0 衝突、`MODULE-LINT OK 368`、受保護路徑與 Cargo 檔無改動。疊加後沒有另跑完整測試，以 rc.17 的 CI 為準。
- 21:47 三張皆 `BACKPORT OK`。可依步驟 4 開 main PR。
- rc.17 另被過期的 SA-210 登記擋住，已交 coordinator：/home/ubuntu/Workspace/oh-my-moda/handoff/BACKPORT-stale-SA-210-coordinator.md

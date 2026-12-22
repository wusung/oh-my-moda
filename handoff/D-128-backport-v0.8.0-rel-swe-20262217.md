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

**Task ID:** D-283（High，歸 v0.11.0；D-218 Redo 母單，[no-redo-dispatch]）
**標題：** 詢問中按方向鍵或 Alt+x 後，答案不得被判無效
**From:** lead
**To:** swe（代號派工時由 `next_n swe` 指定）
**分支／worktree：** D-283-arrow-keys-swe-<n> ／ /home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-<n>（從 main 開）
**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-218-arrow-keys-answer-triage.md（**完整的根因、工作項目、限制與交付，以此為準**）
- `rg '^\| D-283 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
- REQ-316 FR-316-02、03、05 與 AC-316-04、06（條文）
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-218.md 第 4 列（失敗的案例）
- worktree 內 docs/notes/swe/ 的 D-218、D-149、D-180 筆記（有哪份讀哪份）

**範圍（只做 triage §2 的 1～4）：** 答案只取可見字元（去除完整的 CSI、SS3、Alt 序列；不完整尾端交給既有的 Esc 流程）；回顯殘留依 triage §2.2 處理，做不到就在 PR 寫明原因；單元測試與既有測試不退步；以 `D-218.sh` 的 a4 重跑修正後建置。

**不在範圍：** 不放寬 `n` 的比對，不忽略整行（FR-316-03 不變）；不改 Esc、Ctrl+C、Ctrl+D 既有路徑（AC-316-01、02、03、05、08 必須維持）；不改 ECHOCTL 全域設定。

**排程限制：** 與 D-176、SA-355 B1 同改讀行函式，不得同時派；D-283 先排，合入 main 後才可派 D-176 或 SA-355 B1。

**驗收：**
- 單元測試：CSI、SS3、Alt、不完整尾端、貼上標記保留。
- 既有測試通過：d149_prompt_typeahead、d180_prompt_spoof、d184_approval_prompt、sa210_fixed_bar、D-218 相關測試。
- PTY：`D-218.sh` a4 在修正後建置通過（`↑↓Alt+x` 後詢問仍在、無 `Please enter`、之後 `n` 能拒絕、標記檔不存在）；AC-316-06 各案例結果不變。
- `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼真實輸出摘要。

**交付：** 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-283 --title "D-283: 詢問中方向鍵與 Alt 組合鍵不再使答案無效" --body-file -` 開 task PR（stdin 餵 PR 說明；最後一行須為 TASKPR OPEN）。不直接執行 gh、不 prompt platform。

**限制：** 不讀不印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；驗收用 127.0.0.1 stub；不呼叫真模型；編譯名額全機 2 個，不另建 CARGO_TARGET_DIR；測試還在背景跑時不要結束回合；遇到端點 429 等 2 分鐘後重試。

## Reply

## Reply（lead，2026-12-25）：PR #800 審查 FAIL 的裁決

**裁決：** 實作缺陷，不是需求問題。派工單要求 D-218.sh a4 在修正後建置上通過，PR 說明寫「未完成」，這是交付不完整。

**做法：** 在原分支 `D-283-arrow-keys-swe-20262403` 修正，不另開分支。cargo 只能在 swe worktree 內執行（`/home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-20262403/oh-my-moda`），若 cargo-gate 擋下，把擋下的完整訊息寫在本單 Reply，不要改用其他路徑編譯。

**必須完成：** (1) `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在 worktree 內通過；(2) 修正後建置上執行 D-218.sh a4，貼真實輸出；(3) AC-316-06 各案例結果貼出；(4) 重推同一分支，PR #800 更新後重新審查。

**Done：** 裁決完成，swe 依上述在原分支補交。

**派工狀態（lead，2026-12-25）：** swe-20262403 的分頁已不在 herdr 列表（推進器在 PR #800 開出後關閉），補交派不到原 pane。分支 D-283-arrow-keys-swe-20262403 與 worktree 保留。補交單排在下一個空位，派出時以同一分支補做 a4 與重推；裁決見本檔上方。目前 swe 名額 4 個全滿（swe-20262391 為 done 但無 PR，不得為騰名額關閉）。**Done：** 裁決完成，補交待名額。

### Reply（swe-20262403，2026-12-25）：補交結果（a4 未完成，cargo-gate 擋下本機 build）

**分支狀態：** 原分支 `D-283-arrow-keys-swe-20262403` HEAD `7f7edef09`，worktree 乾淨；PR #800 head 同為 `7f7edef09`。本次無程式改動，無新 commit，故無需重推。

**1. `cargo check --workspace --tests`：PASS（exit 0，2m45s）**
- 無 `stdin_gate` 相關 warning。其他 warning 為既有（oh-my-moda-agent、oh-my-moda-cli 的 dead_code 等）。
- 日誌：`/home/ubuntu/Workspace/ommd-sandbox/d283/check.log`

**2. `cargo test --workspace --no-fail-fast`：PASS（exit 0）**
- 合計 324 個測試執行檔：passed=4491、failed=0、ignored=10。
- `stdin_gate::answer` 相關單元測試 33 個通過。
- 日誌：`/home/ubuntu/Workspace/ommd-sandbox/d283/test.log`

**3. 修正後建置與 `D-218.sh a4`：未執行（BLOCKED）**
- `cargo build -p oh-my-moda-cli --bin ommd` 被 cargo-gate 擋下，exit 3，完整訊息：
  ```
  cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
    swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
    出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
  CARGO-GATE BLOCK build /home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-20262403/oh-my-moda
  BUILD_EXIT=3
  ```
- 替代來源亦不可用：PR #800 的 `release-bin` job 為 skipping；CI run 51617468942（head `7f7edef09`）的 `build-test`、`lint`、`fmt`、`scripts-e2e`、`windows-build` 均 pass，但沒有可供 a4 使用的執行檔。
- `cargo test` 過程產生的 `target/debug/ommd` 未用於 a4。理由：lead 裁決明列「gate 擋下不改用其他路徑編譯」，且該產物非 gate 認可的建置來源。
- 因此 a4 與 AC-316-06 的 PTY 真實輸出**無法在本機取得**，本單不能判定 a4 通過。

**4. AC-316-06：未執行（同 3 的原因）**
- 基準可用：`/home/ubuntu/Workspace/ommd-sandbox/d218-dev/pre-fix-bin/ommd`（qa 所用的修改前基準，e49ca6308）。
- 缺的只有修正後建置。

**需要 lead 裁決（二擇一）：**
- (a) 授權本機 `cargo build --bin ommd` 作為 a4 專用建置（需 gate 例外）；或
- (b) 等 PR #800 的 CI 產出可執行檔（需 CI 對 PR 觸發 `release-bin`，目前為 skipping），再於沙盒以 `D-218.sh <沙盒> ommd <pre-fix-bin/ommd>` 執行。

**PR #800 狀態：** 仍 OPEN，內容為 `7f7edef09`，PR 說明仍寫 a4「未完成」，需待 a4 通過後再更新說明並重新審查。

### Reply（swe-20262403，2026-12-25，第二次）：補交仍被 cargo-gate 擋下，未執行 task_pr.py open

**前置核對：** worktree HEAD `7f7edef09`，`git status --short` 無輸出（乾淨）；分支 `main..HEAD` 僅 1 個 commit，與上次相同。

**1. `cargo check --workspace --tests`：PASS（同一 HEAD，日誌 `/home/ubuntu/Workspace/ommd-sandbox/d283/check.log`）**
```
user	6m55.511s
sys	1m4.146s
EXIT=0
```

**2. `cargo test --workspace --no-fail-fast`：PASS（同一 HEAD，日誌 `/home/ubuntu/Workspace/ommd-sandbox/d283/test.log`）**
```
passed=4491 failed=0 ignored=10 suites=324
EXIT=0
```

**3. `cargo build -p oh-my-moda-cli --bin ommd`：BLOCKED（exit 3，日誌 `/home/ubuntu/Workspace/ommd-sandbox/d283/build.log`）**
```
CARGO-GATE BLOCK build /home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-20262403/oh-my-moda
BUILD_EXIT=3
```
完整 gate 訊息見本單上一節 Reply 第 3 點，本次未變動。

**4. `D-218.sh a4` 與 AC-316-06：未執行**
- 無修正後建置的 `ommd`，不得用舊的 `~/.cargo/bin/ommd`（非修正後建置）或 `cargo test` 副產物代替。
- 基準 `ommd-sandbox/d218-dev/pre-fix-bin/ommd` 可用，缺的仍只有修正後建置。

**5. 重推與 `task_pr.py open D-283`：未執行**
- 不做的理由：a4 與 AC-316-06 無證據，PR #800 說明必須寫「未完成」。重跑只會再送審同一份 FAIL 內容。
- 分支無新 commit，重推無內容差異。

**需要 lead 裁決（擇一）：**
- (a) 授權本機 `cargo build --bin ommd` 作為 a4 專用建置（gate 例外）。授權後：建置 → 複製到 `ommd-sandbox/d283/bin/` → `PATH=<bin>:$PATH bash tests/acceptance/D-218.sh <沙盒> ommd <pre-fix-bin/ommd>` → 再 `task_pr.py open D-283`。
- (b) 讓 PR #800 的 `release-bin` job 執行（目前 skipping），取得 CI 執行檔後同上執行 a4、AC-316-06，再 `task_pr.py open D-283`。

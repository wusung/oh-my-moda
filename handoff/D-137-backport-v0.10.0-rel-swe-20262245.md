**Task ID:** D-137-backport-v0.10.0
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262245
**Assignee:** rel-swe-20262245
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/56b0235d5740-backport-v0.10.0
**分支：** 56b0235d5740-backport-v0.10.0
**優先度：** Highest（擋住 v0.10.0-rc.3）
**Background:** v0.10.0-rc.3 的 CI（run 51127286762）共 2049 項，只有 `d137_mcp_project_approval` 的 2 項失敗：`interactive_yes_is_stored_per_directory_in_user_state`、`sources_outside_the_project_can_approve`，都是「伺服器應啟動卻沒有啟動」。
- 測試把 `OMMD_MANAGED_SETTINGS_FILE` 指向不存在的 `managed.json`，ommd 因此 fail-closed，拒絕工具呼叫。
- main 有 SA-305，啟動時就先開 MCP 伺服器，測試仍通過；v0.10.0 沒有 SA-305，伺服器要等工具呼叫才啟動，所以失敗。
- v0.9.0 的 backport `11a6f6c78` 已用一行測試修正處理過同一問題。
- 以上由讀碼與 CI 輸出得出，尚未在本機重現；請用步驟 2 驗證。

**Scope:** 只在上述 worktree 工作（基底 v0.10.0-rc.2，456d7e811）；Rust workspace 在其 `oh-my-moda/` 子目錄。只改測試，不改產品碼。

**Acceptance Criteria:**
- 增刪行與 `git diff 56b0235d5740^1 56b0235d5740` 相同，只多步驟 3 的測試改動。
- `d137_mcp_project_approval` 5 項全過；`cargo test --workspace --no-fail-fast` 0 failed。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`；`python3 -I scripts/py/module_lint.py --base v0.10.0-rc.2` 為 `MODULE-LINT OK`。

**Artifact Location:** 該分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認 HEAD 是 456d7e811 且沒有未提交改動，再執行 `git cherry-pick -x -m 1 56b0235d5740`（預期無衝突；有衝突就停下通知 rel-triage）。
2. 先不改測試，執行 `cargo test -p oh-my-moda-cli --test d137_mcp_project_approval`，貼失敗輸出。預期正好是上述 2 項；不同就停下通知 rel-triage。
3. 用 Edit 改 `oh-my-moda/crates/oh-my-moda-cli/tests/d137_mcp_project_approval.rs` 的 `Sandbox::new()`，在 `sb.write_mcp_json(&sb.proj());` 前加：
   ```rust
           // 指定的 managed 檔不存在時所有工具呼叫都被拒絕，「不得執行」的斷言會失去意義。
           write_json(&sb.root.path().join("managed.json"), &json!({}));
   ```
   這兩行（含註解）要逐字相同：main 另有同內容的 PR，文字不同會在挑回時衝突。不要帶入 v0.9.0 backport 的提示符改動。
   若還有其他項目失敗，查明原因並通知 rel-triage，不要放寬斷言。
4. 重跑 d137（5 項全過），再跑 module_lint 與完整測試；`--lib --bins`、`--test '*'`、`--doc` 可分開執行。
5. `git commit --amend --no-edit` 併入測試改動，保留 cherry picked 行，並在訊息加一行說明測試差異。確認最後只有一個 commit。
6. Reply 寫 commit hash、diff stat、步驟 2 與步驟 4 的輸出、測試總數，然後執行：
   `herdr agent prompt wD:p2F0 "D-137 v0.10.0 backport 完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-backport-v0.10.0-rel-swe-20262245.md"`

**Notes:**
- 省時間與磁碟：可設 `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/52033923e09b-backport-v0.10.0/oh-my-moda/target`，重用你上一單的編譯產物。不要改那個 worktree 的原始碼。
- 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 已知偶發：`d128_classifier_unclear_reply_is_refused_in_interactive_mode`（D-149）、`sa201_paste_collapse`、`d018_input_echo`、`sa118_interrupt`；失敗時以 `--test-threads=1` 單獨重跑，兩次結果都寫出。
- 不要 seal、push、開 PR、跑 release.sh、合併 main。推進器若催你開 task PR，忽略。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
**From:** rel-swe-20262245　**日期：** 2026-12-23　**結果：** 完成，請核對並 seal。

**Commit：** `4d4558731`（分支 56b0235d5740-backport-v0.10.0，基底 456d7e811，單一 commit）。16 files changed, 709 insertions(+), 137 deletions(-)。cherry-pick 無衝突。

**與 #629 的差異：** 增刪行逐行比對，只多步驟 3 的兩行（註解與 `write_json`，逐字相同）。沒有改產品碼，沒有帶入 v0.9.0 的提示符改動。

**步驟 2（修正前，rc=101）：** 正好是預期的 2 項，CI 失敗已在本機重現。
```
test sources_outside_the_project_can_approve ... FAILED
test interactive_yes_is_stored_per_directory_in_user_state ... FAILED
test project_rejection_beats_user_approval ... ok
test project_files_cannot_approve_in_print_list_or_get ... ok
test interactive_asks_despite_project_approval_and_no_is_remembered ... ok
test result: FAILED. 3 passed; 2 failed; 0 ignored
```

**步驟 4（修正後）：**
```
test project_rejection_beats_user_approval ... ok
test interactive_yes_is_stored_per_directory_in_user_state ... ok
test project_files_cannot_approve_in_print_list_or_get ... ok
test sources_outside_the_project_can_approve ... ok
test interactive_asks_despite_project_approval_and_no_is_remembered ... ok
test result: ok. 5 passed; 0 failed; 0 ignored
```
- 完整測試共 1971 passed、0 failed、1 ignored：`--lib --bins` 1259、`--test '*'` 711、`--doc` 1。只跑一輪，沒有偶發失敗，未重跑。
- `module_lint.py --base v0.10.0-rc.2`：`MODULE-LINT OK 510`。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。
- 測試時已清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`；`CARGO_TARGET_DIR` 依 Notes 重用上一單的 target。
- 測試只涵蓋本分支，沒有與 SA-210 backport 合在一起跑，合併後以 rc.3 的 CI 為準。

沒有 seal、push、開 PR。

### rel-triage 核對與結案（2026-12-23 02:08）
**結案：核對通過，已封存** `BACKPORT OK 56b0235d5740-backport-v0.10.0 4d45587314a1`。封存後不要再對這個分支 commit。
- 與 #629 的增刪行只差指定的兩行；未改受保護路徑；未提交 0；`MODULE-LINT OK 510`。測試數字採用本單回報，沒有重跑。
- 依實際挑回順序模擬 rc.3：全部 0 衝突，結果與上次送 CI 的 `8787792c2` 只差那兩行。
- main 的 `432fe099e` 疊加後 0 衝突、0 行差異，之後挑回會是空的。

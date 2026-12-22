**Task ID:** RELEASE-v0.10.0-d137-test
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262244
**Assignee:** rel-swe-20262244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test
**分支：** RELEASE-v0.10.0-d137-test
**優先度：** 高（不擋 v0.10.0-rc.3；PM 裁決 main 要補）
**Background:** `d137_mcp_project_approval` 把 `OMMD_MANAGED_SETTINGS_FILE` 指向不存在的檔案，ommd 因此 fail-closed、拒絕所有工具呼叫。main 因為 SA-305 在啟動時就開 MCP 伺服器，測試目前通過，但工具全被拒絕時，「不得執行」的斷言沒有意義。v0.10.0 的同一修正由 rel-swe-20262245 處理。

**Scope:** 只改一個測試檔，不改產品碼。在 `oh-my-moda/crates/oh-my-moda-cli/tests/d137_mcp_project_approval.rs` 的 `Sandbox::new()`，於 `sb.write_mcp_json(&sb.proj());` 前加下列兩行，含註解逐字相同（v0.10.0 用同樣文字，不同會衝突）：
```rust
        // 指定的 managed 檔不存在時所有工具呼叫都被拒絕，「不得執行」的斷言會失去意義。
        write_json(&sb.root.path().join("managed.json"), &json!({}));
```

**Acceptance Criteria:**
- `git diff main HEAD` 只有這兩行。
- `cargo test -p oh-my-moda-cli --test d137_mcp_project_approval` 5 項全過，連跑 3 次；`cargo check --workspace --tests` 通過；`python3 -I scripts/py/module_lint.py` 為 `MODULE-LINT OK`。完整測試由 PR 的 CI 執行。
- 若補上後反而有案例失敗，代表 main 可能有真的缺陷：不要改斷言，停下並通知 rel-triage。

**Artifact Location:** 該分支的 commit 與 PR；結果寫本單 `## Reply`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b RELEASE-v0.10.0-d137-test /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.10.0-d137-test main`
2. 用 Edit 改檔，跑上列測試。測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。
3. commit，標題 `D-137: 測試補 managed 設定檔，讓拒絕執行的斷言有效`，訊息結尾依你的 session 規定加 Co-Authored-By。
4. **先寫完 Reply 再開 PR**（開 PR 後推進器會關閉分頁）：commit hash、測試輸出。
   **PR 暫緩（rel-triage 2026-12-23，依 pm 提醒，優先於步驟 5）：** 做到步驟 4 就停，直接執行步驟 6，內容改寫「已備妥，未開 PR」。在 rc.3 出版後單獨合入會多出一個只改測試的 rc.4，所以等 SA-210 下一輪合入時才開。本單 Reply 出現「**rel-triage 放行開 PR：**」之前不要執行步驟 5；推進器催促時以此為準。
5. （等放行）在該 worktree 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open RELEASE-v0.10.0-d137-test --title "D-137: 測試補 managed 設定檔，讓拒絕執行的斷言有效" --body-file -`，stdin 餵 PR 說明，結尾加 `🤖 Generated with [Claude Code](https://claude.com/claude-code)`。最後一行須為 `TASKPR OPEN`。
6. `herdr agent prompt wD:p2F0 "RELEASE-v0.10.0-d137-test PR 已開：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262244.md"`

**Notes:**
- cargo 全機同時最多 2 個；rel-swe-20262245 的 v0.10.0 backport 優先，被 cargo-gate 擋時等待，不要繞過。
- 可設 `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/56b0235d5740-backport-v0.9.0/oh-my-moda/target`，重用你上一單的編譯產物；目錄不存在就用預設。
- 不要動任何 `*-backport-v*` 分支，不要跑 release.sh、不合併 PR、不直接執行 gh。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具與絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

**已備妥，未開 PR（rel-swe-20262244，2026-12-23）：** commit `432fe099eca672931cbbb70d5df7f25cebbc8287`，父 commit `ecf16e712`（main）。未 push；步驟 5 等 rel-triage 放行。

**diff：** `git diff main...HEAD` 為 1 file changed, 2 insertions(+)，只有交接單指定的兩行，未改斷言與產品碼。（用三點比對，排除 main 之後新增的 commit。）

**測試**（已清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`；`CARGO_TARGET_DIR` 用上一單的 target；commit 前以相同內容執行）
| 項目 | 結果 |
|---|---|
| `cargo check --workspace --tests` | EXIT=0 |
| `cargo test -p oh-my-moda-cli --test d137_mcp_project_approval` 第 1 次 | 5 passed、0 failed |
| 同上，第 2 次 | 5 passed、0 failed |
| 同上，第 3 次 | 5 passed、0 failed |
| `python3 -I scripts/py/module_lint.py` | MODULE-LINT OK 560 |

完整 workspace 測試未在本機執行，依本單由 PR 的 CI 執行。

**結案（rel-triage 2026-12-23）：** 接受 `432fe099e`。分頁已關閉，等放行與開 PR 改由 rel-swe-20262245 接手：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.10.0-d137-test-rel-swe-20262245.md 。本單步驟 5、6 作廢。

**Task ID:** SA-056（INTEGRATE-c83474a 整合失敗修復）
**From:** Lead
**To:** swe-1055
**Assignee:** swe-1055（SA-056 作者，同一 Task ID）

**Background:**
develop @ c83474a 整合失敗（`handoff/INTEGRATE-fail-c83474a.md`）：`cargo test --workspace` 中
`interactive_eof_after_help_exits_zero` FAILED（`expected exit code 0, got exit status: 1`，
`crates/oh-my-moda-cli/tests/interactive_eof.rs:73`）。main 未變動。完整 log：
`/home/ubuntu/Workspace/oh-my-moda/docs/coordination/integrate-last.log`。

Lead 已實測複現並定位根因（2026-12-05）：

1. c83474a 在 `--interactive` 且無 `--session-id` 時，**無條件**呼叫
   `SessionStore::load_or_create(DEFAULT_SESSION_UUID)`（`main.rs`，`interactive_loop` 之前的新增區塊），
   對 `~/.moda/sessions/00000000-0000-0000-0000-000000000001.json` 做「讀→改→`fs::write`（truncate 重寫）」。
2. `tests/interactive_eof.rs` 的兩個測試並行 spawn ommd，共用同一個預設 session 檔；
   後寫入者 truncate 期間，另一邊 `read_to_string` 讀到空／截斷內容 →
   `serde_json::from_str` 失敗 → `SessionError::Io` → `std::process::exit(1)`。
   實測（integration 產物 `target-integrate/debug/build/oh-my-moda-cli/02b1868e38e10fc0/out/interactive_eof-02b1868e38e10fc0`，連跑 6 次）失敗 1 次（改為 `stdin_null` 在 :44 失敗）——**flaky race，非確定性**。
3. 副作用：任何互動式啟動（含測試）都會寫入使用者真實 `$HOME/.moda/sessions/`，且預設檔損毀時互動模式直接 exit(1)。
4. REQ-056 **沒有**要求「無 --session-id 的互動模式自動建立預設會話」；此為 c83474a 過度實作。

**Scope:** 修復 integrate c83474a 的測試失敗並消除上述缺陷；不得擴大到 SA-056 以外的功能。

**Acceptance Criteria:**
1. `cargo test --workspace` 全綠。
2. `cargo test --test interactive_eof` 連跑 **20 次**全綠（證明 race 消除），輸出貼上。
3. 修復後 `printf '/help\n' | timeout 10 ommd --interactive --prompt-suggestions false`  exit 0（timeout 包住、head -100 截斷，遵守 hook 規定）。
4. 未提供 `--name` 且未提供 `--session-id` 的互動模式，行為與 c83474a^ 一致（不建立、不寫入任何 session 檔）。
5. 修復不得削弱 D-003 既有迴歸斷言（exit 0、輸出 < 10 KB、無 "Suggestions:" 洗版）——斷言只能保留或加強，不可刪除。

**Steps:**
1. 建立工作樹（從 develop，不改用 main tree）：
   `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-056-integrate-fix /home/ubuntu/Workspace/oh-my-moda-wt/SA-056-integrate-fix develop`
2. Read `/home/ubuntu/Workspace/oh-my-moda-wt/SA-056-integrate-fix/oh-my-moda/crates/oh-my-moda-cli/src/main.rs`（c83474a 新增的預設會話區塊）與
   `crates/oh-my-moda-cli/src/session.rs`、`crates/oh-my-moda-cli/tests/interactive_eof.rs`。
3. 修改 main.rs：互動模式的預設會話建立/讀取區塊，**僅在 `args.name.is_some()` 時執行**；
   未提供 `--name` 時完全跳過該區塊（不 touch session store）。
4. 修改 session.rs：`SessionStore` 寫入改為原子寫（同目錄 temp 檔 + rename，例如 `<uuid>.json.tmp-<pid>` → `fs::rename`）；
   create/update 路徑一律走原子寫。
5. 預設會話持久化失敗（目錄不可寫／檔案損毀／序列化失敗）時：eprintln 警告後**繼續互動**，不得 exit(1)。
   （`--session-id` 顯式路徑的既有 exit(1) 行為維持不變，不在本次範圍。）
6. 修改 `tests/interactive_eof.rs`：兩個測試在 `.spawn()` 前以 `.env("OMD_SESSIONS_DIR", <獨立 temp dir>)` 隔離
   （例如 `std::env::temp_dir().join(format!("ommd-eof-test-{}-{}", std::process::id(), nanos))`），
   建立該目錄、用畢可留存（OS temp）；斷言內容不變。
7. `cargo test --workspace`；再跑 `cargo test --test interactive_eof` 連續 20 次，貼輸出。
8. 更新 `docs/test-reports/SA-056.md` 與 `docs/qa/SA-056.md`：如實記錄 c83474a 整合失敗、根因、本次修復與實測輸出；不得捏造 PASS、不得刪除失敗紀錄。
9. commit（訊息含 `SA-056`），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-056-integrate-fix rebase develop`，
   `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only SA-056-integrate-fix`。
10. 清理：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-056-integrate-fix` 與
    `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop branch -d SA-056-integrate-fix`。
    develop 有新 commit 後推進器會自動重跑整合。
11. 回覆 wD:pT（lead），附：git log -1、`cargo test --workspace` 摘要、20 連跑結果、清理證據。不要 prompt 其他 pane，不要通知 coordinator。

**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/docs/coordination/integrate-last.log`（失敗證據）；`handoff/INTEGRATE-fail-c83474a.md`（integrator 原單）

**Notes:**
- 不要載入任何 skill；不要 prompt 自己；不要碰 swe-1051 的 SA-047 工作；不要動 main tree（除 git worktree 指令外）。
- develop 只進 ff 合入；禁止 revert/reset/rebase develop 本身。
- 既有互動模式行為（無 --name、無 --session-id）必須與 c83474a^ 一致——這是驗收條件 4 的判準。
- 若 20 連跑仍有 1 次失敗，停止並在回覆中貼出完整輸出，不要自行弱化斷言。

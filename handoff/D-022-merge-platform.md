**Task ID:** D-022
**PR:** #157 https://github.com/wusung/oh-my-moda/pull/157
**分支：** D-022-swe-20261389
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-022-swe-20261389
**Head：** a6ce08eb4fd212fd27844ddec0b1a133c6d9facd
**標題：** session 接續雙缺陷修復 (D-022)
**開立：** task_pr.py 2026-12-15 09:36:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-022 session 接續雙缺陷修復

**Task ID：** D-022（defect，High，lead）
**分支：** D-022-swe-20261389（commit a6ce08eb）

### 根因
- (b) `--name` 全部附掛共用佔位 UUID `00000000-0000-0000-0000-000000000001`（`main.rs` 的 `DEFAULT_SESSION_UUID`；`app.rs` resolution 與 `commands/default.rs` 互動 startup 兩處），具名 session 互相覆寫 name／last_used_unix，transcript 也寫進同一個 `<uuid>.messages.jsonl`。
- (a) 佔位記錄的 `cwd` 只在第一次建檔時寫入，之後永不更新 → 其他目錄的 `-c`（`most_recent_for_cwd` 以 cwd 精確比對）永遠選不到具名 session，改選同目錄其他 session。

### 修法
- `session_helpers.rs` 新增 `create_named_session`（`Uuid::new_v4()` 建檔＋寫 name＋當前 cwd）、`apply_session_name`、`persist_session_name`。
- `app.rs`：`--name`（無 `--session-id`／`-c`／`--resume`）改呼叫 `create_named_session`。
- `commands/default.rs`：互動 startup 對 active session 套用 `--name` 並設終端標題，不再碰佔位檔；移除 `DEFAULT_SESSION_UUID`。
- 無 `--name` 的行為不變（SA-056 決策不變，本 PR 不動 `ensure_active_session`）。
- 共享佔位檔不刪不改，仍可經 `--resume <name>`／`-c`／picker 讀取（store 掃描全部 `*.json`）。
- REQ-010 AC-010-02：`--resume <非 UUID>` 名稱零命中 → exit 2，訊息 `invalid session id format (expected UUID or an existing session name)`；未知 UUID 仍 exit 1 `session not found`；名稱唯一命中照常載入、多重命中照舊 exit 2（相容 PM 裁決 4 的名稱解析）。

### 測試
- 新增 `crates/oh-my-moda-cli/tests/session_named_uuid.rs`：具名 session UUID 互不相同且非佔位、transcript 分開；`-c` 選到具名 session 並注入其歷史；舊佔位記錄不被新具名 session 改寫且可 `--resume legacy`；非 UUID 零命中 exit 2、未知 UUID exit 1。
- `tests/resume.rs::resume_by_name` 零命中斷言 exit 1 → exit 2。
- `cargo check --workspace --tests`：CHECK_RC=0
- `cargo test --workspace --no-fail-fast`：TEST_RC=0（第一次跑 `d018_input_echo` 2 個 PTY 測試在負載下逾時失敗；這兩個測試不帶 `--name`，單獨重跑 2 次 4/4 通過，再跑一次完整 workspace TEST_RC=0）
- module lint OK；基準下修 main.rs 251→249、`default.rs::run` 318→292。

### 驗收重驗
- SA-010 AC-010-02 需在部署後重驗全部分支（docs/acceptance/SA-010.md 註 1）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #157 97d8c720d1460a2a5e6118a0ade1dcb5a842cbed（pr_merge.py）

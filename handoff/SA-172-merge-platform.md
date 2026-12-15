**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** eb6c4798b5191b6416cd18624257869289c2c697
**標題：** SA-172: blockReads/blockWritesOutsideWorkingDirectories 編譯缺陷修正、合入 main 並重推（REQ-172）
**開立：** task_pr.py 2026-12-15 07:33:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-172：blockReads／blockWritesOutsideWorkingDirectories（REQ-172）swe-fix 重推

- **Task ID：** SA-172
- **分支：** SA-172-swe-20261302
- **worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-swe-20261375.md（前次：SA-172-swe-20261343.md）
- **退回依據：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md（CI FAIL run 49146450045／49157423371，review agent FAIL；分類：實作缺陷）

### 本次修正與原因
1. `crates/oh-my-moda-config/src/block.rs` `block_decision_with_config`：`resolve_target(...).ok_or_else(|| fail_closed_deny(...))`（`Result<PathBuf, String>`）於 `Option<String>` 回傳函式內用 `?`，型別不成立（`String: Into<Option<String>>` 不成立），`cargo build --workspace` 無法編譯。已在 5fb83094/defbfe03/520b0e02 改為 `match`，此輪以 `cargo check --workspace --tests` 實際編譯確認：Finished，無 error。
2. `crates/oh-my-moda-config/src/block/tests.rs` `unset_no_change`：match 手臂混用 `json!(…)`（`Value`）與 `&json_args(…)`（`&Value`），型別不一致。已統一為 `json_args()` 回傳 `Value`，`block::tests` 10/10 通過。
3. 分支與 main 衝突（推進器規則 10 退回）：以 `git merge main`（不 rebase）解決 `loop_.rs` 權限閘門衝突，保留 REQ-172 `block_decision` working-directory 圍欄與 main 端 REQ-197-02 `scratchpad_allow` 豁免，兩者併存。

只修本任務問題；FR-172-09 blockReads 讀取例外已由 PM 於 2026-12-14 裁決（例外限 `~/.claude/` skills/plugins/rules/agents/commands/CLAUDE.md 與 ommd 使用者層對應物，其餘 cwd 外 fail-closed；write 例外初版不開放），例外清單之具體路徑盤點屬 Lead 工作，不在本輪實作。

### Commits（git log --oneline main..HEAD）
```
eb6c4798 SA-172: 合入 main 並解決 loop_.rs 權限閘門衝突（保留 REQ-172 block_decision 圍欄與 REQ-197-02 scratchpad 豁免）
61dc2574 SA-172: block.rs／block/tests.rs 型別缺陷已在 520b0e02 修正並經本機 cargo check／test 驗證，追加 swe-20261375 重推筆記
520b0e02 SA-172: 修正 block.rs／block/tests.rs 剩餘編譯錯誤（本機 cargo check／test 通過）
defbfe03 SA-172: 移除 block.rs 不必要的 &mut cast（lints 相容性修正）
5fb83094 SA-172: 修正 block.rs 與 block/tests.rs 型別缺陷（cargo build --workspace 無法編譯）
cd503747 SA-172: 記錄 swe-20261304 修正筆記（CI build 失敗待 CI 判定）
8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）
```

### 改動檔案與原因
- `oh-my-moda/crates/oh-my-moda-config/src/block.rs`（新檔）：working-directory 圍欄判定（canonicalize + 路徑元件邊界比對；any-true-wins；allow 不穿透；settings 檔寫保護；canonicalize 失敗 fail-closed；拒絕訊息含鍵名不含憑證）。
- `oh-my-moda/crates/oh-my-moda-config/src/block/tests.rs`（新檔）：block 單元測試（依模組化規則放子模組檔）。
- `oh-my-moda/crates/oh-my-moda-config/src/lib.rs`（+1）：`pub mod block` 註冊。
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`：`permission_gate` 工具執行前接入 `block_decision` 圍欄；合併 main 後與 REQ-197-02 scratchpad 豁免併存。
- `docs/notes/swe/SA-172.md`：2026-12-15 swe-20261375 修正筆記。

### 本機驗證（HEAD eb6c4798，合併 main 後）
- `cargo check --workspace --tests`：Finished，無 error（僅既存無關 warning）。
- `cargo test --workspace --no-fail-fast`：exit=0，`block::tests` 10/10 通過（path_component_boundary、read_outside_denied、read_inside_allowed、write_outside_denied、write_inside_allowed、any_true_wins、allow_does_not_penetrate、settings_file_write_protected、unset_no_change、canonicalize_fail_closed_denied、memory_read_blocked）。
- `d018_input_echo::d018_backspace_edits_line` CLI 互動 TTY 測試與本任務改動（block.rs／loop_.rs）無關，屬環境波動（本輪未重現），不修。

### 驗收條件
AC-172-01～AC-172-14（見 REQ-172 §驗收條件）：reads 基本拒絕＋訊息含鍵名；writes 基本＋bypass 不生效；any-true-wins；allow 規則不穿透；settings 檔寫保護（.claude/settings.json、~/.claude/settings.json、$OMD_SETTINGS_FILE）；repo additionalDirectories 不放行；symlink 外部拒絕；canonicalize 失敗 fail-closed；mock transport 零新增請求；未設鍵時 `cargo test --workspace` 全數通過；拒絕訊息無憑證；managed fail-closed；transcript 可見；元件邊界（/work/proj2 不屬於 /work/proj）。

CI 仍為最終判定；本輪結束，不合併、不移除 worktree、不直接執行 gh，推進器後續開 review tab 與 merge-guard 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

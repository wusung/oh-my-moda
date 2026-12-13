**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** 5fb83094c2ca493a9510ee5e03faba5c3cc23681
**標題：** SA-172: blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）
**開立：** task_pr.py 2026-12-14 04:06:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-172
**分支:** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**派交接單:** handoff/SA-172-swe-20261308.md（推進器 swe-fix-start 自動派工，接手原 dev-N tab）

**本次修正與原因：**
PR #108 CI run 49146450045 `cargo build --workspace` 失敗；review agent 於 head cd503747 同樣 FAIL。兩失敗同一根因（見 handoff/SA-172-verify-fail.md）：
- `oh-my-moda/crates/oh-my-moda-config/src/block.rs`：`block_decision_with_config` 回傳 `Option<String>`，卻對 `resolve_target(...)`（`Result<PathBuf, String>`）使用 `?`（需 `String: Into<Option<String>>`，不成立），read/grep 與 write 兩分支皆無法編譯。
- `oh-my-moda/crates/oh-my-moda-config/src/block/tests.rs`：`unset_no_change` match 手臂混用 `json!(…)`（`Value`）與 `&json_args(…)`（`&Value`），型別不一致。

修正：兩處皆改為明確 `match`，canonicalize 失敗時 fail-closed 回傳拒絕訊息；未改動行為邏輯（net-zero 行為變更）。新增 `oh-my-moda/docs/notes/swe/SA-172.md` 2026-12-14 swe-20261308 筆記（結果／根因／教訓），與修正同一個 commit 5fb83094。

**`git log --oneline main..HEAD`：**
5fb83094 SA-172: 修正 block.rs 與 block/tests.rs 型別缺陷（cargo build --workspace 無法編譯）
cd503747 SA-172: 記錄 swe-20261304 修正筆記（CI build 失敗待 CI 判定）
8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）

**驗收條件（REQ-172 AC-172-01～AC-172-14）：**
reads 基本拒絕＋訊息含鍵名；writes 基本＋bypass 不生效；any-true-wins；allow 規則不穿透；settings 檔寫保護（.claude/settings.json、~/.claude/settings.json、$OMMD_SETTINGS_FILE）；repo additionalDirectories 不放行；symlink 外部拒絕；canonicalize 失敗 fail-closed；mock transport 零新增請求；未設鍵時行為零差異；拒絕訊息無憑證；managed fail-closed；元件邊界（/work/proj2 不屬於 /work/proj）。

**本次未動碼（原因）：** FR-172-09 讀取例外。PM 已裁決例外清單（2026-12-14 03:39）：`~/.claude/` skills/plugins/rules/agents/commands/CLAUDE.md，以及 ommd 對應之使用者層自用目錄（~/.oh-my-moda 或 ommd 實際使用之等效路徑）下的對應物；其餘 cwd 外路徑 fail-closed 全拒絕。但 ommd 等效路徑須由 Lead 於派工以實作盤點定稿，本交接單未提供，故不自行猜測路徑實作，保持現狀（現已為 fail-closed 全拒絕），併入下一輪；寫入例外初版不開放（OQ-7），不受影響。

不帶 cargo 本機 build（cargo 閘門擋下），build／test／clippy／module_lint 以 GitHub Actions 實際判定；本輪結束，等候推進器開 review tab。

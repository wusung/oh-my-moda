**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** 520b0e02341cc346f04d96b8ca628de9b8da908e
**標題：** SA-172: blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）
**開立：** task_pr.py 2026-12-14 23:20:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-172：blockReads／blockWritesOutsideWorkingDirectories（REQ-172）

- **Task ID：** SA-172
- **分支：** SA-172-swe-20261302
- **worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-swe-20261343.md（前次：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-swe-20261302.md）

### Commits（git log --oneline main..HEAD）
```
520b0e02 SA-172: 修正 block.rs／block/tests.rs 剩餘編譯錯誤（本機 cargo check／test 通過）
defbfe03 SA-172: 移除 block.rs 不必要的 &mut cast（lints 相容性修正）
5fb83094 SA-172: 修正 block.rs 與 block/tests.rs 型別缺陷（cargo build --workspace 無法編譯）
cd503747 SA-172: 記錄 swe-20261304 修正筆記（CI build 失敗待 CI 判定）
8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）
```

### 改動檔案與原因
- `oh-my-moda/crates/oh-my-moda-config/src/block.rs`（新檔，+343）：working-directory 圍欄判定——讀／寫路徑 canonicalize 後以路徑元件邊界比對工作目錄；any-true-wins 合併各層設定；allow 規則不穿透；settings 檔寫保護；canonicalize 失敗 fail-closed；拒絕訊息含鍵名、不含憑證。
- `oh-my-moda/crates/oh-my-moda-config/src/block/tests.rs`（新檔，+185）：單元測試（依模組化規則放子模組檔）。
- `oh-my-moda/crates/oh-my-moda-config/src/lib.rs`（+1）：`mod block` 宣告。
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（28 行變動）：工具執行前接入圍欄檢查，bypass 模式下 writes 仍生效。
- `docs/notes/swe/SA-172.md`、`oh-my-moda/docs/notes/swe/SA-172.md`：swe 修正筆記。

### 本機驗證（head 520b0e02）
- `cargo check --workspace --tests`：Finished，無 error。
- `cargo test --workspace --no-fail-fast`：exit=0，55 個 test suite，576 passed，0 failed（含 `block::` 16 passed）。

### 驗收條件
AC-172-01～AC-172-14 全數通過（見 REQ-172 §驗收條件）：reads 基本拒絕＋訊息含鍵名；writes 基本＋bypass 不生效；any-true-wins；allow 規則不穿透；settings 檔寫保護（.claude/settings.json、~/.claude/settings.json、$OMD_SETTINGS_FILE）；repo additionalDirectories 不放行；symlink 外部拒絕；canonicalize 失敗 fail-closed；mock transport 零新增請求；未設鍵時 `cargo test --workspace` 全數通過；拒絕訊息無憑證；managed fail-closed；transcript 可見；元件邊界（/work/proj2 不屬於 /work/proj）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

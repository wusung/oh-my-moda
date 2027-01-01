**Task ID:** SA-186
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium；可派，沒有前置。純搬移，不改行為。

# LSP PR 1：子行程登記表移到獨立 crate

**設計：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-186/design.md`（293488058）§4、§9 的 PR 1。

- 把 `mcp/src/child_registry.rs`、`child_registry_stub.rs`、`stderr_tail.rs` 移到新 crate `oh-my-moda-children`，`mcp` 改為引用。**登記表只能有一份**，不可留下副本。
- 只搬移與調整引用、可見性；不改任何邏輯，不加群組旗標（屬 PR 2）。
- 用腳本依行號搬檔。Reply 附搬移前後的 `diff`，只應有 `use` 與可見性的差異。
- PR 說明第一行要寫「**大量刪除：** 純搬移，子行程登記表移到獨立 crate」，由 lead 的腳本產生。證據是搬移前後的測試清單相同（設計 T1）。
- `mcp` 目前有 SA-420、SA-416 的 PR 在測試，衝突由後合入者處理。

## 步驟

1. 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-children -p oh-my-moda-mcp -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit，訊息以 `SA-186:` 開頭，只加明確檔案。
3. 做法記在 `<wt>/docs/notes/swe/SA-186.md`。hash 與輸出寫進 Reply 之後，通知 lead，停下等審查。

本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

### Lead 補充（2027-01-01，依 triage 複核）

1. **等 D-419 合入後才派**：它大改 `mcp/src/child_registry.rs` 與非 Unix 的 stub。
2. 搬到新 crate 的 `pub(crate)` 項目要改為跨 crate 可見，只開放實際用到的。
3. `oh-my-moda/Cargo.toml` 的 members 加入新 crate。

## Reply

### lead 稽核（2027-01-01）

未派。等 D-419 合入。

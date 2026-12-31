**Task ID:** SA-050
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**需求：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-050-restricted.md` 第 2 批：FR-050-06、07、08，AC-050-07、08、09
**根因與修改點：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-rootcause-20261231-triage.md` 的 SA-050

# `--restricted` 第 2 批：設定來源、自動探索與 bypassPermissions

`--restricted` 用在不信任的專案，目前使用者、專案、local 的 hooks 仍會執行。`<c>`＝`<wt>/oh-my-moda/crates`。第 3 批（檔案範圍）不在本單。

## 設計

1. **單一來源**：受限狀態在載入設定之前決定（旗標或兩個環境變數，`setup.rs:477`），以參數傳入設定載入，並存成 `Settings` 的 `#[serde(skip)] pub restricted: bool`，做法同 `bare`（`settings.rs:93`）。任何設定檔的 `env` 都不能啟用或關閉。
2. **FR-050-06**：受限時設定檔只剩 managed 與 `--settings`。在 `candidate_paths`（`settings/inspect.rs:29`）這個共用入口過濾，不在各呼叫處判斷；`--setting-sources` 不能加回。所有讀這三層的地方都要經過它：以 `rg` 找出自行組合 `.claude/settings`、`.ommd/settings` 路徑的程式，逐一列在 Reply 並處理（包含 `block.rs:39`、`autoMemoryEnabled`、設定檔 `env`、statusLine、`settings` 重新載入）。
3. **FR-050-07**：不載入使用者與專案的 CLAUDE.md／AGENTS.md、MEMORY.md、skills、命令、子代理定義、`.mcp.json`、使用者層與 local 層的 MCP 設定，以及 `--add-dir` 目錄的 skills。managed 的指示檔照常。`--plugin-dir`、`--mcp-config`、`--agents` 照常。已安裝的外掛屬於使用者設定，不載入。
4. **FR-050-08**：旗標、`--settings`、managed 指定 bypassPermissions 時，在送出請求前 exit 1，stderr 為 `Error: bypassPermissions not supported in restricted mode`。互動中切換到該模式要拒絕，子代理定義指定時不採用。
5. **會話中重新載入**（`/clear`、`/resume`、壓縮後重讀、子代理）結果相同。

與 `--bare` 不同：`--bare` 仍讀設定檔的權限規則並保留 `bash`，不可直接把受限當成 `bare`。

## 分兩個 commit，各自停下等 lead 審查

- **Commit 1**：設計第 1、2、4 點與測試（AC-050-07、09）。
- **Commit 2**：第 3、5 點與測試（AC-050-08）、`<c>/oh-my-moda-cli/src/args.rs` 的說明、`<wt>/docs/usage.md`（寫明檔案範圍尚未限制，標「v0.12.0 起，尚未出版」）、`<wt>/docs/notes/swe/SA-050.md`。

測試加在 `<c>/oh-my-moda-cli/tests/it/sa050_restricted.rs`（超過 800 行就開新檔並在 `main.rs` 登記）。以送往假端點的請求與檔案是否產生為準。每個「沒有載入」都要有只差 `--restricted` 的對照。互動模式至少驗一次 hooks 與 bypass。

## 每個 commit 的步驟

1. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-050:` 開頭。
2. 把 commit 與 check 輸出寫進 Reply，停下通知 lead。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 測試一律隔離 HOME 與假金鑰。不放寬或刪除既有斷言。不加 `--restricted` 時，行為必須完全不變。

## Reply

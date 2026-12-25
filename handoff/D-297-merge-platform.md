**Task ID:** D-297
**PR:** #840 https://github.com/wusung/oh-my-moda/pull/840
**分支：** D-297-swe-20262452
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-297-swe-20262452
**Head：** 24230fa31b16245d5dfe381adbae361b64cae88c
**標題：** D-297: /resume <名稱> 分派
**開立：** task_pr.py 2026-12-26 05:06:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-297：互動模式 `/resume <名稱>` 分派（REQ-207 AC-207-16 #3）

### 變更
- `crates/oh-my-moda-cli/src/interactive/session_switch.rs`：分派改為 `("/resume", name) => ctx.resume(name)`。
  - `/resume`（無參數）：開會話選單，行為不變。
  - `/resume <名稱>`：以 `SessionStore::find_by_name` **精確比對**（區分大小寫、不做前綴）。
    - 1 筆 → 切換；上分隔線右端更新為該會話名稱（FR-207-15）。
    - 0 筆 → `Error: 找不到會話: <名稱>`，維持原會話。
    - 多筆 → 說明並維持原會話，請用選單。
  - 抽出 `Switch::load(id)` 供選單與名稱路徑共用（選單行為不變）。
- `crates/oh-my-moda-cli/tests/d297_resume_name.rs`（新增）：(a) 存在名稱切換＋分隔線更新＋後續請求帶舊會話歷史；(b) 不存在則說明、不回未知命令、ID 與分隔線不變；(c) `/resume` 無參數選單；(d) `Done`、`do` 不匹配 `done`。

### 修正前重現（deployed ommd `0.0.0-main.g4cf5c9b37`）
存在名稱（`--name work` 後 `/clear done` 再 `/resume done`）：
```
❯ /resume done
Unknown command: /resume
────────────────────────────────────────────────────────────────────────────────────────────────────
```
不存在名稱（`/resume nope`）：輸出 `Unknown command: /resume`，上分隔線 `… work ─` 不變。

修正前測試（`cargo test -p oh-my-moda-cli --test d297_resume_name`）：(a)(b)(d) FAILED，(c) ok（既有行為，符合預期）。

### 驗證
- `cargo check --workspace --tests`：`Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 1m 57s`
- `cargo test --workspace --no-fail-fast`：所有 test binary 加總 `passed=4678 failed=0`；d297_resume_name `4 passed; 0 failed`；`d114_git_matrix` 通過（無既有失敗需列）。
- 修正後 deployed 執行檔未重建（build 只能由 CI artifact 產生）；D-195 #3 交 qa 於部署後重跑 `tests/acceptance/D-195.sh`。

### 待 PM 裁決
- 「找不到」文字採 `/teleport` 既有字樣 `找不到會話: <名稱>`；REQ-207 本文未規定文字。
- 名稱比對採區分大小寫的精確比對（PM 裁定）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #840 f47912d1286b32a96798adfa935f09e0b206f9b7（pr_merge.py）

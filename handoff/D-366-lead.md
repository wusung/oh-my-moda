**Task ID:** D-366
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**驗收檔與修正範圍：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-366.md` 的「PM 判定」
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-267-plugin-redirects-managed-setting.md`

# `pluginRedirects` 的目標不能載入時，不停用原外掛

## 根因

`<wt>/oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/state.rs` 的 `apply_plugin_redirects` 不檢查目標能不能載入。目標沒有安裝時，它建立一筆 `path: None` 的紀錄並停用原外掛，兩邊都不會載入。`commands/plugin/mod.rs` 在每個 `plugin` 命令開始時都會套用並寫回。

## 做法（一張 PR，一個 commit）

1. 只有目標已有安裝紀錄、`path` 有值而且該目錄存在時，才套用導向（繼承 `enabled` 與 `options`、停用原外掛）。
2. 其他情況不改紀錄，也不再建立 `path: None` 的目標紀錄。在 stderr 印一行警告，說明：原外掛名稱、目標名稱、目標尚未安裝所以沒有套用。每次命令每個項目只印一次；名稱以 `printable` 輸出。
3. 已被這個缺陷停用的外掛（`redirected_to` 有值、`enabled` 為 false、目標不能載入）不自動啟用。警告附上 `ommd plugin enable <名稱>`。使用者啟用後，下一個命令不可以再停用它。
4. 既有的 `path: None` 目標紀錄不自動刪除；警告照第 2 點。
5. `apply_plugin_redirects` 維持純函式：回傳新的紀錄與警告清單，由呼叫端印出。判斷目錄是否存在的函式以參數傳入，方便測試。
6. `docs/usage.md`「pluginRedirects 受管理設定（SA-273）」改正範例，寫明目標要先安裝；`外掛@marketplace` 形式的目標要等 SA-083 才能安裝。標「v0.12.0 起，尚未出版」。

## 測試

- 單元（`state/tests.rs`）：目標不存在、`path` 為空、目錄不存在，三種都不停用原外掛並各有一則警告；對照：目標可載入時停用原外掛並繼承設定。
- 端到端（`<wt>/oh-my-moda/crates/oh-my-moda-cli/tests/it/d366_plugin_redirects.rs`）：以 `--plugin-dir` 以外的安裝方式，用技能內文是否送進 stub 模型判定。涵蓋驗收檔的 E1、E3（警告含 `plugin enable`，啟用後再執行 `plugin list` 仍生效）、R10（正向）。
- 既有測試若斷言「目標不存在時也停用原外掛」，那是舊行為，可以依本單修改；在 Reply 逐條列出改了哪些。

## 步驟

1. 先確認 PR #1117（SA-063）是否已合入 main，兩者改同一個檔。還沒合入時不要重整 `state.rs` 的其他部分。
2. 用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `D-366:` 開頭；做法記在 `<wt>/docs/notes/swe/D-366.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`，也不執行 `ommd plugin install`／`update`／`uninstall`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 測試一律用隔離 HOME 與假金鑰。

## Reply

### Lead 派工（2026-12-31）

執行者：swe-20262775

- worktree 已建好：`/home/ubuntu/Workspace/oh-my-moda-wt/D-366-swe-20262775`，分支 `D-366-swe-20262775`，從目前的 main 開出（`<wt>` 指這個路徑）。
- PR #1117（SA-063）、SA-384、SA-050 都還沒合入，也改 `state.rs`。只改 `apply_plugin_redirects` 與它的呼叫處，其他函式不動，以減少衝突。
- 先完成 SA-050 的補測試與放行，再開始本單。D-346 的測試修正等它的腳本跑完後插入。

### swe-20262775：完成（2027-01-01）

commit `10229d6b2`（`D-366: pluginRedirects 目標不能載入時不停用原外掛`），worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-366-swe-20262775`。

實際輸出（`<wt>/oh-my-moda`）：

```
cargo-limit.sh check -p oh-my-moda-cli --tests → exit=0
MODULE-LINT OK 1662
```

測試**未執行**。

- `apply_plugin_redirects` 回傳 `(紀錄, 警告)`，目錄判斷由參數傳入；只改這個函式與 `mod.rs` 呼叫處。不再建立 `path: None` 目標紀錄。
- `docs/usage.md`：範例改為裸名目標，寫明要先安裝、`外掛@marketplace` 等 SA-083、舊版停用的要手動啟用。
- 新增測試：`state/tests.rs` 2 項（目標不存在／`path` 空／目錄不存在；已停用來源的 `plugin enable` 提示）、`tests/it/d366_plugin_redirects.rs` 3 項（E1、E3、R10）。
- 改動的既有測試（原本假設目標不必安裝，只補上已安裝的目標，斷言未改）：
  1. `apply_plugin_redirects_inherits_enabled_and_options`
  2. `apply_plugin_redirects_is_idempotent_and_keeps_target_enabled`
  3. `apply_plugin_redirects_reenabled_source_is_moved_again`
  4. `apply_plugin_redirects_existing_target_inherits_from_source`（目標加 `path`）
  - `apply_plugin_redirects_only_affects_listed_plugins` 只改呼叫方式。
- `update/git.rs` 的 `managed-redirect:` 前綴未動（既有紀錄仍可能帶有）。

### Lead 審查 `10229d6b2`（2027-01-01）：通過，放行開 PR

目標可載入才套用、不自動啟用、啟用後不再停用，都有測試；四個既有測試只補已安裝的目標，斷言沒有改，同意。`state/tests.rs` 屬於執行檔 crate，快速測試不會執行，由 PR 的 CI 驗證。

以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d366/run.sh > /tmp/lead-fix2/366d.out 2>&1`，跑的期間不改這個 worktree。接著做 SA-420 的 PR 1：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-pr1-lead.md`。

### Lead（2027-01-01）：PR #1127 的 CI 失敗，只改測試

**執行者：swe-20262775**，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-366-swe-20262775`。

失敗項目：`d263_plugin_placeholders::placeholders_run_before_anything_is_loaded`，訊息「對照組沒有作用」。

原因：對照組假設導向目標沒安裝也會改寫安裝紀錄，這正是 D-366 修掉的行為。產品不改。

修法（`oh-my-moda/crates/oh-my-moda-cli/tests/it/d263_plugin_placeholders.rs` 的該測試）：安裝紀錄加一筆已安裝的 `managed-good`，`path` 指到實際存在的目錄 `s.plugin("managed-good")`。斷言一律不改。

```rust
let target = s.plugin("managed-good");
s.set_registry(json!([
    {"name": "good", "version": "", "enabled": true, "source": "default", "installed_at": "1"},
    {"name": "managed-good", "version": "", "enabled": false, "source": "default", "installed_at": "1", "path": target},
]));
```

1. 改完執行 check 與 module_lint，commit 訊息以 `D-366:` 開頭，只加這個檔。
2. 以 Bash 背景執行放行腳本（已加入 `d263_`，會更新 PR #1127）：

`bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d366/run.sh > /tmp/lead-fix2/d366.out 2>&1`

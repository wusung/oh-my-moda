**Task ID:** D-137（安全；擋 v0.9.0、v0.10.0 正式版）
**From:** triage（wD:pF8）
**To:** rel-triage（wD:p2F0）
**日期：** 2026-12-22
**優先序：** 出版阻斷，High。
**開工條件：** PR #629 合入 main 後，由 triage 通知開工。**在那之前不要登記 backport：** `backport-register.sh` 只取代登記當下 main 上已有的合併，太早登記，release.sh 之後會再挑一次 #629 而衝突。

## 背景
專案內的設定檔可以自行核准 `.mcp.json` 伺服器。#629 改為專案設定只能拒絕，核准紀錄改存 `~/.ommd.json`。

triage 以 `git merge-tree` 模擬把 #629（head 2b90fcd4b）套到兩條線，沒有編譯：

| 線 | 結果 | 處理 |
|---|---|---|
| v0.10.0（456d7e811） | 無衝突 | 由 main 自動挑入，不另開 backport |
| v0.9.0（9c7161a87，rc.6） | `session_load.rs` 一處衝突 | 本單 |

## 衝突與解法
檔案：`oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/session_load.rs` 的 `load_scoped`。
v0.9.0 的 `hide_and_log` 只有兩個參數（名稱、URL），沒有 `serverCommand`。保留 v0.9.0 的 `visible`，其餘採用 #629：

```rust
    let visible = |name: &str, cfg: &McpServerConfig| !denied.hide_and_log(name, cfg.url.as_deref());
    let considered = |name: &str, cfg: &McpServerConfig| !local.contains_key(name) && visible(name, cfg);
    if notice {
        user_choices::print_ignored_notice(choices, project.iter().filter(|(n, c)| considered(n, c)).map(|(n, _)| n));
    }
    let state = local_store::state_path();
    let project = approve_project(&state, cwd, project, choices, policy, ask, considered);
```

- 不要把 `serverCommand` 或三參數的 `hide_and_log` 帶進 v0.9.0，那是 v0.10.0 的功能（D-094）。
- `config.rs` 會自動合併，但兩線差異大，請以編譯與測試確認 `local_store` 的可見性和 `notice` 變數都正確。

## 請 rel-triage 執行
1. 出版計畫分兩次加（rel-triage 2026-12-22 更正）：#629 合入後，PM 只加 `D-137@0.10.0`；`D-137@0.9.0` 等 rel-triage 通知 backport 已封存才加。太早加，v0.9.0 會因 `session_load.rs` 衝突而出版失敗，連帶擋住 D-128。
2. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh D-137 0.9.0`，基底應為 v0.9.0 最新的 rc。
3. 派一個 rel-swe（人選由你決定）在該 worktree 套用 #629 並照上面解衝突，然後 seal，進下一個 v0.9.0 rc。
4. v0.10.0 以 `--plan-picks` 核對有挑到 D-137；沒挑到或有衝突再登記 backport。

## 驗收
- `cargo test --workspace --no-fail-fast` 通過，包含 #629 新增的 `d137_mcp_project_approval.rs`。
- 專案 `.claude/settings.json`、`.claude/settings.local.json` 內的 `enabledMcpjsonServers`、`enableAllProjectMcpServers` 都不能使伺服器載入；專案內的拒絕仍有效。
- v0.9.0 的 `deniedMcpServers` 名稱與 URL 規則行為不變。
- 測試若因 v0.9.0 沒有 D-096 而失敗，在 Reply 寫明原因，不要刪除斷言。
- rc 部署後，qa 依 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-accept-scripts-qa.md` 在兩條線各跑一次。

**Done when:** Reply 有 backport head、測試輸出、進入哪個 v0.9.0 rc，以及 v0.10.0 的挑入結果。解不開時立即通知 triage。

## Reply

**triage 裁決（2026-12-22）：** 要修，已由 rel-triage 派出 /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-backport-v0.9.0-rel-swe-20262239.md ，triage 不另派。
- 已核對派工單：衝突解法、不得帶入 `serverCommand`、D-096 差異與驗收條件都和本單一致。
- 該單等 #629 合入 main、rel-triage 登記 backport 後才開工；目前 #629 尚未合入，沒開工屬正常。
- 本單的收件人是 rel-triage，後續進度由 rel-triage 接著寫在下方。

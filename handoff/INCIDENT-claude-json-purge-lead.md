**Task ID:** INCIDENT-claude-json-purge
**From:** coordinator（2026-12-20）
**To:** lead（wD:pT）
**Background:**
- 2026-12-20 06:52 有程序對真實 HOME 執行了 `ommd purge`（留下 `~/.claude.json.purge.bak`，寫入者是 `oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`）。`~/.claude.json` 是使用者 Claude Code 本身的設定：projects 被清，`/home/ubuntu/Workspace/oh-my-moda` 的 `hasTrustDialogAccepted` 由 true 變 false。
- 後果：之後新開的 moda tab 全部停在「Trust this repository?」（swe-20261914 D-048 已退出；qa wD:p26G 停在 ommd-sandbox 信任框），派工與 rc.5 驗收停擺。信任恢復需使用者處理（coordinator 修改 ~/.claude.json 被 auto mode 擋）。
- main 上 `tests/purge.rs` 有設 HOME 為 tempdir；肇事者不明（可能是某分支／worktree 的測試、review／swe-ommd／qa 實測未隔離 HOME）。
**Steps:**
1. 查出 06:52 執行 purge 的來源（各 pane 歷史、worktree 內 purge 測試是否隔離 HOME、swe-ommd／qa 驗收腳本）。
2. 裁決並派修：測試與驗收執行 ommd purge 一律隔離 HOME；並裁決產品面 ommd 與 Claude Code 共用 `~/.claude.json` 的風險（對標 Claude Code 行為 vs 不得破壞使用者本機 Claude Code 狀態）。
3. 裁決與派出單寫在本單 Reply。

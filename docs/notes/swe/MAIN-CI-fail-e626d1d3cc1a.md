## 2026-12-21 swe-20262093

**結果**：main CI lint 失敗，退回項目為 `oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 802 行 > FILE_MAX 800。verify-fail 原文：「file oh-my-moda/crates/oh-my-moda-cli/src/args.rs 802 上限 800 超出 2」與 `VIOLATION file ...args.rs 802 > 800`；args.rs 未列入 `scripts/module-baseline.json`，判定為新違規，`MODULE-LINT FAIL 1`，main 門檻不通過。本分支 args.rs 現為 768 行（help.rs / tests.rs 已外部化），剩餘子命令列舉與解析驗證函式仍需拆至子模組。

**根因**：`SubagentCommands`、`PluginCommands`、`MarketplaceSubcommands`、`InstanceCommands` 四大子命令列舉，與 `parse_permission_*`、`validate_*`、`apply_*` 等 CLI 解析／驗證函式，全部寫在單一 args.rs，超過模組化上限 800 行；基準檔未登記 args.rs，任一增改即觸發 CI FAIL，revert SA-078 亦不降低 args.rs 行數。

**教訓**：新功能＝新增檔案，mod 清單依字母序一行一筆註冊，禁止附加檔尾；提交前先跑 `module_lint` 與 `cargo test`；args.rs 超標時回報 lead，不自行大規模搬移。

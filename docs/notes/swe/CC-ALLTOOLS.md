# CC-ALLTOOLS swe 筆記

## 2026-12-16 swe-20261451 Redo

**結果**：驗收 FAIL（條件 #2 ❌）。引用 docs/acceptance/CC-ALLTOOLS.md：「`--tools "bogus"` 回 exit 2 但 stderr 未列有效工具名，僅提示互動模式用法；因 REQ-016 (`--tools` 旗標實作) 尚未完成」。PM 判定：實作缺陷，REQ-250 §6 AC-250-R04 要求未知工具名 fail-closed（exit 2，stderr 列出有效名稱），程式未做到（main.rs 無 --tools 旗標驗證，REQ-016 未完成）。

**根因**：`crates/oh-my-moda-cli/src/args.rs` 的 `parse_tools` 僅拒絕空值（`--tools requires at least one tool name`），不驗證工具名是否合法；`--tools "bogus"` 被靜默通過，後續才因「no prompt given」跑出 exit 2，未列出有效工具名稱。

**教訓**：clap `value_parser` 應在 CLI 解析時即驗證工具名稱，未知工具名 fail-closed 並列出合法清單；不可將驗證延後到運行期。將 `parse_tools` 連同白名單與 fail-closed 驗證遷入 `crates/oh-my-moda-cli/src/tools.rs`，`args.rs` 僅保留一行委派；新增 `src/tools/tests.rs` 6 筆單元測試全通過；`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`（d018 終端 echo 既有環境失敗除外）無新 regressions。

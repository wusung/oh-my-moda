# MAIN-CI-fail-cd682be20296 筆記

## 2026-12-20 swe-20261923
**結果**：main CI `deps` job 失敗——「`cargo deny check licenses` FAILED——(1) `borrow-or-share` 授權 MIT-0 不在白名單；(2) 工作區 crate `oh-my-moda-mcp`（D-036 新增）沒有 license 欄位，deny.toml 也沒有對應 clarify」。
**根因**：D-036 新增 crate、SA-261 引入 jsonschema（帶入 borrow-or-share）時都沒同步 deny.toml；本機沒有 cargo-deny，task PR 階段未跑 licenses 檢查。
**教訓**：新增工作區 crate 或依賴時，同一個 commit 核對 deny.toml（`cargo metadata --format-version 1 | jq -r '.packages[]|"\(.name) \(.license)"'` 比對 allow／clarify）；本機 `cargo install` 被 CARGO-GATE 擋，改用 cargo metadata 靜態比對，CI 為最終判定。

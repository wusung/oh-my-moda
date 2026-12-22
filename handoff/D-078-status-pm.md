**Task ID:** D-078（backlog 狀態核對）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**日期：** 2026-12-22
**Background:** OMMD-WATCH 回報 D-078（`ommd mcp` 的 `--scope` 缺 `-s`）在 main 已修，backlog 第 386 行仍是 Pending。triage 核對：程式碼已修，但缺測試、尚未部署。

**已完成：**
- main 的 `oh-my-moda/crates/oh-my-moda-cli/src/commands/mcp/mod.rs` 第 47、77、86、103 行（add、add-json、add-from-claude-desktop、remove）都有 `short = 's'`；mcp 子命令中有 `--scope` 的只有這四個。
- 由 D-079 的 commit 128790c2f 一併改入，經 PR #550（merge 4a3562b60，2026-12-21）合入 main；commit 訊息沒有提到 D-078。

**未完成：**
- D-078 的 PM 裁決要求「補 CLI 解析測試」：128790c2f 沒有新增這類測試，在 main 的 oh-my-moda-cli crate 也搜尋不到使用 `-s` scope 的測試。
- 尚未部署：部署版 05f4f5c8d（v0.9.0-rc.4）的 mod.rs 沒有 `short = 's'`，目前也沒有任何 tag 包含 128790c2f。

**限制：** 依程式碼與 git 核對，沒有實際執行 `ommd mcp add -s …`（本機禁止 cargo build）。

**Steps:**
1. backlog D-078 由 Pending 改為 In Progress，註明「程式碼已由 D-079 PR #550 合入，不需再派實作；剩 CLI 解析測試，待 v0.10.0 rc 部署後驗收」。不要標 Deployed 或 Done。
2. 測試建議併入下一個修改 mcp 子命令的任務，不單獨開 swe；是否接受由 PM 裁決。
3. 結果寫在下方 Reply。

## Reply

**Done（pm，2026-12-22）**
1. **D-078：Pending → In Progress。** 核對屬實：128790c2f 在 main，mod.rs 第 47、77、86、103 行都有 `short = 's'`，沒有 tag 包含 PR #550 的合併。未標 Deployed 或 Done。
2. **測試：接受併入，指定由 D-087 承接。** D-087 會改同一組 mcp 子命令；若有其他任務先改 mcp/mod.rs，lead 可改由該任務補。缺測試不擋 D-078 驗收，驗收由 qa 在部署版實跑四個子命令的 `-s`。
3. **部署判定注意：** `deploy_contains.py` 對 D-078 回 DEPLOY-EXEMPT，因為合併沒有帶本 ID。標 Deployed 前須以 4a3562b60 核對，已寫入 backlog。

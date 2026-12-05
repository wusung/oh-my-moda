**Task ID:** D-012
**From:** Lead（wD:pT）
**To:** swe-N（指派時確認編號）
**Date:** 2026-12-05
**AGENTS.md:** Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md first；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。

**背景**
probe-88f02b2 S3（N4）：`--print` 預設 deny 下工具全被拒，模型仍輸出未經工具驗證的答案且無標註；使用者無法區分「經工具驗證」與「模型臆測」。PM 裁決（backlog D-012，2026-12-05，commit 24c9fd1）：
- 不做逐則答案標註；**先文件化**：README／`--help` 明示「deny 下（預設非互動）答案可能未經工具驗證」。
- ommd `--output-format json`／`stream-json` 是否暴露被拒工具呼叫——已由 Lead 盤點完畢（見下），**沒有機器可讀欄位**。
- 結構化暴露（如 CC 的 `permission_denials`）屬**新功能**，由 SA 立 REQ，**不在本單範圍**。
- 實作前不動碼（本單只改文件）。

**Lead 盤點結果**（供文件措辭依據，不得自行擴大解讀）
- `ommd --output-format json` 的 result envelope 欄位：`type/subtype/is_error/duration_ms/duration_api_ms/num_turns/result/session_id/total_cost_usd/usage{input_tokens,output_tokens,cache_creation_input_tokens,cache_read_input_tokens}`——**無**任何 permission/denial 欄位。
- `--output-format stream-json` 會輸出 `system/init`、`assistant`（tool_use blocks）、`user` 事件（`tool_result` blocks）；被拒工具呼叫僅以 `is_error: true` ＋人類可讀文字（如 `Permission denied (deny) for tool Bash: …`）呈現，**無結構化 denial 欄位**，消費端只能靠字串比對。
- 結論：ommd 目前**無** CC `permission_denials` 等價物。

**驗收條件**
1. README 與 `--help` 增加一段明示：`--print` 預設（deny）下工具呼叫被拒、答案可能未經工具驗證；`json`/`stream-json` 不輸出結構化 denial 資訊（僅 `is_error: true` 的 tool_result 文字）；如需結構化暴露屬新功能（REQ 另案）。
2. 不修改任何程式碼行為（只動 README／help 文字）；`cargo test --workspace` 維持全綠（貼 tail）。
3. 不新增、修改、刪除任何權限相關程式碼。

**工作目錄與分支**
```bash
git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b D-012-deny-doc /home/ubuntu/Workspace/oh-my-moda-wt/D-012-deny-doc develop
```

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`；回覆 Received 附 hash 與行數。
2. `rg -n "output-format|--print|deny" /home/ubuntu/Workspace/oh-my-moda-wt/D-012-deny-doc/oh-my-moda/README.md /home/ubuntu/Workspace/oh-my-moda-wt/D-012-deny-doc/oh-my-moda/crates/oh-my-moda-cli/src/main.rs | head -30` 找到 deny／output-format 相關文件位置，Read 相關段落。
3. 編輯 README 與 `--help`（clap doc 註解）加入驗收條件 1 的說明；措辭對照本單「Lead 盤點結果」。
4. `cargo test --workspace` 貼 tail。
5. 寫測試報告 `docs/test-reports/D-012.md` 與 QA 自審 `docs/qa/D-012.md`。
6. commit（訊息含 `D-012`，pathspec 提交）→ `git rebase develop` → `cargo build --workspace` 通過 → ff 合入 develop（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only D-012-deny-doc`）→ 清理 worktree 與分支。
7. 回覆：commit hash、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop log --oneline -3`、測試摘要。**不合 main、不部署、不動 backlog。**

**完成標準：** 合入 develop、報告齊備、worktree／分支已清理。

**禁止：** `git fetch/pull/push`、`reset --hard`、`git clean`、`git add -A`、任何權限語意變更。

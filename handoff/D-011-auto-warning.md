**Task ID:** D-011
**From:** Lead（wD:pT）
**To:** swe-N（指派時確認編號）
**Date:** 2026-12-05
**AGENTS.md:** Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md（含 2026-12-05 新制：swe 只改 code＋cargo check；合併／測試報告／QA 由 platform 做）；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。

**背景**
probe-88f02b2 實測（N2）：`--permission-prompts auto` 下 agent 可無任何路徑邊界讀 cwd 外任意可讀路徑（嘗試讀主樹 Cargo.toml、列舉 `/`、`/home`）。PM 裁決（backlog D-011，2026-12-05，commit 24c9fd1；裁決紀錄於本交接單）：
- 採 **(a) auto 模式啟動時 stderr 警語** ＋ **(c) README 與 --help 文件明示 auto 無路徑隔離**。
- **(b) denyRead／路徑軟檢查不採用**（屬 FR-153-18(c)／OQ-6 範疇，另案）。
- 走 defect 直派（非 SA REQ）。
- **不動權限語意**：deny/ask/allow 矩陣、prompt 流程、FR-153-06／FR-153-18 行為一律不變。若實作過程認為必須觸碰 FR-153-06／FR-153-18，**立即停止並回報 Lead**。

**驗收條件**
1. `--permission-prompts auto` 啟動時（含 `--print` 非互動路徑與互動路徑），於 **stderr** 印出一條警語，明示：auto 會自動核准所有工具呼叫、**沒有沙盒／路徑隔離**（cwd 外可讀路徑與 `~/.config/` 等憑證路徑不受保護）。每次啟動至多一條；警語不得進 stdout（stdout 維持機器可讀）。
2. 未啟用 auto（預設 user 模式或 `--permission-prompts deny`）**不印**該警語。
3. `--help` 文字與 README 明確記載 auto 無路徑隔離／無沙盒（措辭與警語一致）。
4. `cargo check --workspace` 零錯誤（**cargo build／test 由 platform 執行**，swe 不跑）。

**工作目錄與分支**
```bash
git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b D-011-auto-warning /home/ubuntu/Workspace/oh-my-moda-wt/D-011-auto-warning develop
```
（由 lead 建立；本單指派時的 worktree 路徑以分派訊息為準。）

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`；回覆 Received 附 hash 與行數。
2. `rg -n "permission.prompts|PermissionPrompts|auto" /home/ubuntu/Workspace/oh-my-moda-wt/D-011-auto-warning/oh-my-moda/crates/oh-my-moda-cli/src/main.rs | head -40` 定位 auto 模式生效的啟動路徑（互動與 `--print` 兩處都要覆蓋），Read 相關區段。
3. 實作警語（stderr，單次）＋ `--help`（clap doc/about/long_about）＋ README 對應段落。注意 `--print` 路徑的 stderr 已有 `--permission-prompts auto` 相關 note（`ommd: note: --print is non-interactive; ...`），警語可與其相鄰但語意須獨立、內容含「auto 無沙盒／無路徑隔離」字樣。
4. `cargo check --workspace`（在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-011-auto-warning/oh-my-moda`）零錯誤。**不跑 build／test**。
5. commit（訊息含 `D-011`，pathspec 提交）。
6. 寫合併單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-011-merge-platform.md`：Task ID、分支名、worktree 路徑、原交接單路徑、`cargo check` 最後 5 行真實輸出、`git -C <worktree> log --oneline develop..HEAD`、改了哪些檔與原因、本單驗收條件全文。
7. `herdr agent prompt wD:pZ "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/D-011-merge-platform.md"`，貼回傳 JSON。**到此結束：不 merge、不刪 worktree／分支、不寫測試報告／QA、不碰 main／develop。**
8. 回覆：commit hash、`git log --oneline develop..HEAD`、cargo check 摘要。

**完成標準：** 合併單送達 platform；swe 端結束（rebase/build/test/報告/ff 合入 develop 由 platform 執行）。

**禁止：** `git fetch/pull/push`、`reset --hard`、`git clean`、`git add -A`、改 FR-153-06／FR-153-18 行為、新增權限語意。

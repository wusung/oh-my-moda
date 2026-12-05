**Task ID:** SA-154（M2 實作：互動模式渲染對齊 CC）
**From:** Lead（wD:pT）→ **To:** swe（slot 釋出後派工；優先序低於 SA-153，PM 2026-12-05）
**派工依據：** REQ-154-interactive-rendering.md（2026-12-05，commit 2cd069d）＋ PM 裁決 handoff/SA-153-154-pm-ruling.md（REQ-154 段，OQ-1～OQ-5）。與 SA-153 獨立，無依賴；可與 SA-153 並行（若 slot 允許）。

**PM 裁決（實作必須照此）：**
1. **OQ-1 角色標記**：user 回顯維持 `> ` 前綴；assistant 回答以可 grep 的字面標記呈現（例如獨立一行 `assistant` 或行首 `assistant: `，擇一固定），**TTY 與非 TTY 皆一致**、可腳本辨識；樣式（顏色/粗體）由實作者定，顏色僅 TTY 啟用或受 `NO_COLOR` 控制（NFR-154-02）。
2. **OQ-2 實作選型**：Lead 裁決——**不引入 TUI 框架**，以現有輸出路徑最小修改達成（降低回歸風險；對齊 BOOT-1 pty 啟動路徑不動）。
3. **OQ-3 控制字元**：最小保證——`^C` 可中斷**啟動中**的程序；其餘控制字元原樣緩衝；README/文件明載此行為。
4. **OQ-4 多行預打**：Enter=提交，與提示符就緒後一致（FR-154-07），不另立分支語意。
5. **OQ-5**：不要求 1:1 對齊 CC 配色；僅要求可區分性（FR-154-02）。

**Scope：** FR-154-01～12（FR/NFR/AC 以 REQ 原文為準）：
- A：assistant 回答前後各一空行（FR-154-01）；角色標記 user/assistant 且可腳本化辨識（FR-154-02）；輸入回顯與回答分屬不同渲染路徑、回答不得被 `> ` 前綴污染（FR-154-03）。
- B：預打輸入（pty 緩衝）不遺失、提示符就緒後以原序原內容作為第一筆輸入並回顯一次（FR-154-04）；就緒前不產生任何視覺回顯；就緒後以 user 標記呈現一次（FR-154-05）；控制字元最小保證（FR-154-06）；預打走同一提交路徑（FR-154-07）。
- C：`--print`／`--output-format` **逐 byte 不變**（FR-154-08，BOOT-2 基線）；slash 命令語意不變（FR-154-09）；不得把 pty 路徑改寫為非 pty（FR-154-10）；串流與預打不互相阻塞、串流完成後段落分界（FR-154-11）；非互動 stdin 非 TTY：不印提示符、不印角色裝飾（FR-154-12）。
- NFR-154-01：提示符就緒→緩衝回放 < 100ms；NFR-154-02：80 欄可讀＋NO_COLOR；NFR-154-03：**pty 驅動整合測試**（可用 `script(1)` 或 pty crate），不得僅單元測試；NFR-154-04：預打緩衝上限 64 KiB，超出截斷＋警告。

**Acceptance Criteria：** AC-154-01～07（REQ 原文）。AC-154-05 以 BOOT-2 驗收基線腳本/byte 比對；AC-154-06 `cargo test --workspace` 全綠且 pty 整合測試進預設測試目標；AC-154-07 `--help` 顯示渲染相關旗標（若新增 `--no-color`）或確認沿用 NO_COLOR＋文件更新。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（附 hash＋`wc -l`）；本單；REQ-154 全文；probe-3c27af4.md（S2、新・UX #5）；BOOT-1 驗收報告；互動路徑程式碼（`crates/oh-my-moda-cli/src/` 的互動／pty 相關，先 `rg -n "Starting interactive session" crates` 定位）。
2. worktree：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-154-render-swe-<N> /home/ubuntu/Workspace/oh-my-moda-wt/SA-154-render-swe-<N> develop`。
3. 實作：最小修改渲染路徑；緩衝區（64 KiB 上限）→ 提示符就緒後回放；user/assistant 標記；空行分隔；NO_COLOR／TTY 判斷。
4. 測試：pty 整合測試（預打、／help 預打、AC-154-01～04）；`cargo test --workspace` 全綠。
5. 報告 `docs/test-reports/SA-154.md`＋`docs/qa/SA-154.md`（AC 逐項＋真實輸出，含 pty 測試輸出）。
6. 收尾：`git add <本任務檔案>`（禁 -A）→ commit（含 `SA-154`）→ rebase develop → `cargo build --workspace` → ff 合入 develop → 清理 worktree／分支。
7. 回覆 lead：hash、測試摘要、AC 逐項、worktree 清理。不動 backlog、不部署、不標 Deployed/Done。

**不做：** 非互動輸出變更、slash 命令語意變更、TUI 框架引入、錯誤恢復機制重構、SA-153 範圍（權限）。

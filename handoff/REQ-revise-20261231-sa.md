**Task ID:** REQ-revise-20261231
**From:** lead（wD:pT）
**To:** sa（wD:p18）

# 累積的條文修訂，與其他官方文件頁的比對

巡檢結果已收到。以下是歷次審查與驗收留下、還沒寫進條文的項目。多數細節在各任務的交接單或 `docs/notes/swe/<ID>.md`，請用 `rg` 找出處；**找不到依據的不要自行推測**，在 Reply 列出，由 lead 補。

## A. 先做：影響接下來要派的任務

1. **SA-050 第 2 批**（REQ-050）：FR-050-06、07 沒有寫到的來源要補上判定：已安裝的外掛（使用者設定的 `enabledPlugins`）、自動記憶（MEMORY.md）、`~/.ommd.json` 與 local 層的 MCP 設定、設定檔的 statusLine、managed 的指示檔。CC 能實測的以 2.1.358 實測為準。
2. **REQ-309 第 121 行與第 125 行矛盾**：多個 `allow` 採最先完成者（第 125 行，D-348 已照此實作），第 121 行請改成一致。
3. **REQ-219** 的相容性段落過期（SA-220 即將派工）。

## B. 逐條補寫

- REQ-118（SA-127 的限制）、REQ-049（重播旗標只在 stream-json 有效）、REQ-189（FR-189-24、25 對照 D-275 的實作筆記）。
- REQ-191 FR-191-13、REQ-073 AC-073-42、REQ-320 FR-320-10、REQ-323 FR-323-28、REQ-310（5b、5c）。
- REQ-022、REQ-327、REQ-261、REQ-177、REQ-182、REQ-069、REQ-296、REQ-139、REQ-319／066、D-338／D-230、D-339：各單有記錄修訂點的才改。

## C. 官方文件逐頁比對

上次只比對 changelog 與 hook 事件。請接著比對 settings、permissions、CLI reference、slash commands、MCP、sub-agents、skills 各頁，找出沒有 REQ 也沒有 backlog 代號的項目。先查 `docs/requirements/sa/` 與 backlog，避免重複立案。

## D. 新增（2026-12-31，排在 B 之前）

1. **SA-050 補條文**：依 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-batch2-lead.md` 的「清單 E 段的裁決」，第 2～5 點 pm 已寫入 REQ-050，請補第 1、6 點與對應的 AC。第 2、6 點 CC 能實測的請實測，結果與裁決不同時立即通知 lead。另實測 D-358（只用環境變數啟用 bare 時，代理檔與外掛是否載入），CC 與 ommd 部署版各一次。
2. **D-341**：實測 CC 以 `EnterWorktree` 進入後結束，再分別於主樹與 worktree 執行 `--continue`。做法與條文建議在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next-20261231-triage.md` 的 4b。
3. **D-354**：實測 CC 使用者自行輸入 `!` 命令時，deny 規則與 hooks 是否套用；ommd 的 `/run` 與 `!` 要一致。
4. **D-356**：查證沒有作用的旗標在 CC 的行為，清單在 `/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-coverage-20261231-rel-pm.md`。

## 規則

- 每完成一組就 commit（只加自己改的檔案），交 pm 判定採用；A 完成時另外通知 lead。
- 實測用隔離 HOME、假憑證與本機假端點，不讀取真實設定與憑證。輸出存到 `docs/architecture/<ID>/` 或 `ommd-sandbox/sa-tmp`，並在條文註明路徑。
- 不改程式碼、不改 backlog 狀態。

## Reply

### A 段（完成，2026-12-31）
- SA-050：REQ-050 各來源判定表、AC-050-13、14（commit `30289dda6`）。**與派工單 `SA-050-batch2-lead.md` 不同：** 單上寫「已安裝的外掛不載入」，CC 2.1.358 對 `--settings` 以 `enabledPlugins` 啟用的已安裝外掛照常載入。條文另有一點 ommd 自訂：受限模式不寫入自動記憶（CC 未實測），請 pm 判定。
- REQ-309：刪除「設定順序最後一個 updatedInput」；REQ-219：相容性段落（commit `b9e9f75d8`）。`SA-220.sh` 仍用舊子命令，需 qa 改。

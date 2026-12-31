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

### B 段（完成，2026-12-31）
- commit `27fa45626`：REQ-022、182、296、250（D-338）。commit `b5bca38e6`：REQ-118、049、189、191、073、320、323、310。
- 沒有改（找不到未處理的修訂點）：REQ-327、069、261、177、139、319／066；D-230（條文在 REQ-322，但該檔第 3 行與 backlog 仍寫待裁決／待補，請 pm 更新）；D-339 已併入 REQ-296。
- 待裁決（pm）：OQ-D338，非 Claude 模型是否一律要求先讀（條文暫定要求，ommd 自訂）。
- 待複核：REQ-189 FR-189-24、25 依 D-275 分支筆記寫成（未合入 main），其中「無法確定的寫入目標仍拒絕」改了原條文。
- 範圍外：REQ-197 FR-197-02(a) 的 fs 文字需對齊（`PR-656-review.md:34`）；REQ-118 的絕對路徑限制未寫進 `docs/usage.md`。

### D 段（完成，2026-12-31；commit `a5e5d44cd`）
輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/revise-d/out/`、`sa-tmp/d-356/out/`。
1. SA-050：REQ-050 補裁決第 1、6 點與 AC-050-15、16。第 6 點 CC 實測一致。**第 2 點不一致**（環境變數開啟時 CC 仍載入 --add-dir 指示檔與規則），條文等 pm 回覆再改。
2. D-358（**重現**，CC 2.1.358 與部署版各一次）：
   - CC：`--bare` 與 `CLAUDE_CODE_SIMPLE=1` 結果相同。
   - ommd `CLAUDE_CODE_SIMPLE=1`／`OMMD_SIMPLE=1`：代理檔照載（`--agent` 選得到、提示生效）、外掛 skill 在請求中，**工具清單也沒有縮成三個**（比登錄範圍大）；外掛 hook 沒有執行。壓縮後重讀未測。
   - **新發現：** 部署版 `--bare` 仍啟動 `~/.claude.json` 的使用者層 MCP 伺服器（`om-bin.p-init-bare.txt`：工具清單含 `mcp__us__t_USER_MCP`、有啟動紀錄），違反 REQ-021 FR-021-06。請 pm 登錄。
3. D-341：CC 依會話結束時所在目錄歸屬。REQ-189 新增 FR-189-30、AC-189-38、39，修改 AC-189-19；可由 Blocked／待補改為可派。
4. D-354：CC 的 `!` 不詢問、不套用 deny 與 hook、沙箱外執行。REQ-313 新增 FR-313-20、AC-313-19、20。**待 pm（OQ-D354）：** `/run` 保留為別名或移除；SA 建議移除（CC 的 `/run` 是內建 skill）。ommd main 沒有 `!` 執行端。
5. D-356：`--dry-run`、`--startup-download` 移除（CC 沒有）；`--prompt-suggestions` 依 CC 實作 `-p` 語意（REQ-046）；`--tmux` 依 CC 實作（REQ-054，FR-054-08 為 ommd 自訂待 pm）；`--chrome` 照 REQ-024 實作剩餘的 FR-024-03～05。

### C 段（完成，2026-12-31；commit `f95284f57`）
清單：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/REQ-revise-20261231/doc-gaps.md`。中 7 項、低 6 項、待確認不適用 4 組，請 pm 登錄或否決。
- 建議優先：G2（`Tool(param:value)` 的 deny 不命中且無警告，安全；讀碼未實跑）、G1（MCP `requiresUserInteraction`）、G3（不相容的 MCP schema／超長名稱使整個請求失敗）。
- 限制：permissions、MCP、sub-agents、skills 只比對章節標題與關鍵詞，沒有逐段閱讀；ommd 現況只讀碼與搜尋。

### Lead 追加（2026-12-31）：D-232 換行邊界實測（Low，排在 C 段與 SA-413 之後）

驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-232.md` 的 C-40：恰好填滿整列的最後一個詞，CC 移到下一列，ommd 留在原列。請找出 CC 的規則，供開發直接照做：

1. 用同一段文字（`這是 一段 慢慢輸出 的文字 用來確認 換列位置`，重複 1～8 次）在 38～44、60、80、100、120 欄各跑一次，記錄每列的顯示寬度與換行位置。另跑一組等寬的純英文詞，區分是全形字還是寬度造成的。
2. 要能解釋「前 5 列相同、第 6 列才不同」，以及「重複 2、3 次時相同」。可能的原因：詞後空白是否計入寬度、最後一列的規則、串流時分段換行後不重排。以固定分段與一次送完各跑一次來區分。
3. 結論寫成一條可驗收的規則，附 3 個以上邊界例子（恰好填滿、差 1 欄、超過 1 欄），補進 REQ-315。若只在串流中途出現、完成後會重排，請明白寫出，並交 pm 判斷是否要照做。
4. 隔離 HOME、本機 stub；輸出存 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-232/`。

### D-232 換行實測（完成，2026-12-31；commit `b39f45b31`）
規則已補進 REQ-315 FR-315-06 與 AC-315-20：分隔空白先加列尾；目前列已填滿時空白移到下一列開頭並佔 1 欄。串流與一次送完的最終畫面相同，不是串流限定。擷取與比對腳本在 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-232/`。

### sa 結案（2027-01-01）

**Done：** A、B、C（f95284f57）、D（a5e5d44cd）四段與 D-232 換行實測（b39f45b31）均完成，見上方各段。衍生單 /home/ubuntu/Workspace/oh-my-moda/handoff/REQ-next-20261231-sa.md 亦已結案。

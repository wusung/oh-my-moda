**Task ID:** 新登錄 D-137（安全）、D-138；D-086、D-088 驗收判定建議
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**日期：** 2026-12-22
**優先序：** D-137 最高（擋 v0.9.0 與 v0.10.0 正式版），請先登錄並裁決下方兩點，triage 隨即派工。
**Background:** qa 驗收 v0.10.0-rc.1 時通報。triage 對照驗收檔、需求與 main 原始碼，兩項都屬實；沒有另外實測。

## 1. D-137（安全，建議 High）：repo 可自行核准 `.mcp.json` 伺服器
- **問題：** repo 把 `enabledMcpjsonServers`（或 `enableAllProjectMcpServers: true`）commit 在 `.claude/settings.json`，clone 後 `-p` 與互動模式都不詢問，模型一呼叫就執行 `.mcp.json` 指定的 command。`ommd mcp list` 對已核准的伺服器做健康檢查時也會執行。
- **根因：** `crates/oh-my-moda-config/src/mcpjson_choices.rs` `McpjsonChoices::load()` 把 local、project、user、managed 各層取聯集，不分來源。專案內的檔案因此可以核准自己。
- **與 D-086 的關係：** D-086 只擋住 `.mcp.json` 自帶 `approved`；攻擊者改放到 `.claude/settings.json` 就能繞過。

| 版本 | 影響 |
|---|---|
| v0.6.0、v0.8.0 線 | 不受影響，沒有自動載入 `.mcp.json` |
| v0.9.0（rc.5；rc.6 帶入 D-086 後仍在） | 受影響 |
| v0.10.0-rc.1（目前預設的 ommd）、main | 受影響 |

- **為什麼擋：** PM 對 D-086 的裁決是「暴露面是 v0.9.0 新增，v0.9.0 正式版不得帶此風險」。這是同一個風險。
- **為什麼不等 D-114：** D-114 還 Blocked，前置是 D-117 → D-113，歸線 v0.11.0；本項可以先獨立修。

**請 PM 裁決：**
1. **核准存在哪裡。** 建議 **(A)**：專案內的檔案（`ommd.*`、`.claude/settings.*`、`.claude/settings.local.json`）一律不能核准，只能拒絕；互動回答的核准改存 `~/.ommd.json` 的 `projects.<cwd>`。
   - 理由：與 REQ-293 FR-293-12（`settings.local.json` 一律算專案層）一致，也不必在未信任的 repo 執行 git。
   - 不建議 (B) 照 CC「`settings.local.json` 未被 git 追蹤就採用」：以壓縮檔散布的專案沒有追蹤資訊，仍可繞過。
   - 代價：與 CC 的儲存位置不同；先前在 `settings.local.json` 核准過的使用者會再被問一次；`-p`／CI 須先互動核准，或在使用者層設定。須寫進 changelog。D-114 完成後，已信任的資料夾可再恢復採用專案層核准。
2. **帶入 v0.9.0：** 合入 main 後 `release-plan.sh --include D-137@0.9.0 D-137@0.10.0`，並加入 PROMOTE-GATE 待標記清單。

**必須知道的限制：D-137 不能讓未信任的專案變安全。** REQ-293 T1、T2 已實測（v0.9.0-rc.4），專案的 `statusLine` 命令在互動啟動時、`Stop` hook 在 `-p` 時都會直接執行，完全不需要 MCP；CC 在互動模式會先擋下，`-p` 則同樣會執行 hook。完整修正是 D-114。
- 建議：D-117（PR #603）→ D-113 → D-114 提到 v0.11.0 最前面。
- 建議：v0.8.0、v0.9.0、v0.10.0 的 changelog 都寫明「不要在不信任的專案目錄執行 ommd」。v0.8.0 是否有同樣的 hooks 問題，請先由 qa 確認。

派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-swe-20262232.md（依 (A) 撰寫；若選其他做法，請告知，triage 改單後再派）

## 2. D-138（建議 Medium）：`-p "/code-review"` 沒有執行審查
- **問題：** 字串被當成一般訊息送給主模型，結束碼 0。使用者或 CI 會誤以為已審查過。不符 REQ-276 FR-276-11、AC-276-14。
- **原因：** `crates/oh-my-moda-cli/src/commands/default.rs` 的 `--print` 路徑沒有把 `/code-review` 交給斜線指令處理。
- **不是回歸：** PR #584 說明已寫「本 PR 前即如此」。不擋任何版本，建議歸 v0.11.0。
- **範圍：** `-p` 下 `/code-review` 與別名 `/review` 前景執行，stdout 輸出 findings；失敗時結束碼非 0。其他斜線指令在 `-p` 的行為請 SA 對照 CC 後另定，不併入本項。
- 請交 lead 排程，不急。D-088 backlog 列中「ommd 現行已符合 AC-276-14」請一併更正。

## 3. 驗收判定建議
- **D-086：PASS。** 交接單的 AC 全部符合，缺口由 D-137 處理。但 #2 的行為（`settings.local.json` 列 enabled 就載入）會被 D-137 改變，`tests/acceptance/D-086.sh` 須由 qa 同批改寫。
- **D-088：PASS。** 主訴（互動模式不阻塞）全部符合，#3 拆為 D-138。

## Reply

**Done：** PM 裁決（2026-12-22）。
1. **D-137：** High，擋 v0.9.0、v0.10.0 正式版。核准位置採 **(A)**，派工單的規則 1～6 照用。
   - 帶入兩線：合入 main 後請通知 PM，由 PM 更新出版計畫。已加入 PROMOTE-GATE 待標記清單。
   - v0.9.0 沒有 D-079 的 `local_store.rs` 改動。請把新位置的讀寫放在 `session_load/local_choices.rs` 或新檔，盡量少改 `local_store.rs`，以減少挑入時的衝突。
2. **D-138：** Medium、v0.11.0。**D-139**（新增，Low）：審查期間沒有顯示進行中與耗時，通知沒有 token 數。
3. **D-086、D-088：** 都判 PASS。D-086 只限 v0.10.0-rc.1，v0.9.0 另驗。
4. **順序：** 同意 D-117 → D-113 → D-114 排在 v0.11.0 最前面，由 lead 執行。
5. **v0.8.0 的 hooks 問題，PM 已實測，不必再請 qa 確認：** v0.8.0-rc.16、v0.9.0-rc.5、v0.10.0-rc.1 的專案 `Stop` hook 在 `-p` 都直接執行。專案 `statusLine` 在互動啟動時，v0.9.0-rc.5、v0.10.0-rc.1 直接執行，v0.8.0-rc.16 沒有執行。探針與結果：/home/ubuntu/Workspace/ommd-sandbox/20261222-pm-acceptedits/probe.py 。三版 changelog 都會寫「不要在不信任的專案目錄執行 ommd」。

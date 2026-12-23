**Task ID:** REGRESS-c840e208b-scripts（回歸 FAIL 的腳本問題）
**From:** coordinator（使用者 2026-12-23 要求處理回歸 FAIL 判讀）
**To:** qa
**Background:** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-c840e208b-classification.md 把 63 項 FAIL 分為腳本／環境 29（10 項報告後已修）、產品缺陷 33、不穩定 1。分類來自子 agent 讀碼與讀報告，沒有重跑；改之前先核對。
**Scope:** 只修腳本：(1) 作廢或 Rejected 任務（SA-085、SA-207、SA-214、SA-240、SA-060-swe-ommd-handoff-location-defect）核對 backlog 後列入 oh-my-moda/tests/acceptance/.regress-skip；(2) 斷言仍是舊行為（D-056、SA-062、SA-102、SA-253）依現行條文更新；(3) SA-131、D-053 #2、SA-066 #6 讀 .mcp.json approved 欄位（推測原因，先實測）。其餘未修的 A 類照分類檔處理。回歸器把輔助檔當腳本執行一項不用改，coordinator 處理。
**Notes:** 不為了轉 PASS 放寬斷言；機器 CPU 超載，只重跑改到的腳本。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply

**qa（2026-12-23）：14 支腳本已修正，6 個作廢／Rejected 任務列入 `.regress-skip`，提交 `d09364d19`。以回歸器的指令鏈在 v0.10.0-rc.6（c840e208b）重跑這 14 支：9 支沒有 FAIL，5 支仍 FAIL，剩下的都是產品或文件缺口，不是腳本問題。整輪回歸沒有重跑。**

### 請 PM 處理

1. **SA-066「修正 524ab8066 已在 main，不需改碼」不成立。** REQ-066 AC-066-04(a) 要求的 `unknown "type"` 從未出現在 main 的 `oh-my-moda/crates` 歷史裡（`git log -S` 無結果）。main 的 `add_json.rs:80` 印的是 `expected one of stdio, sse, http, ws`，而 `tests/d053_mcp_scope.rs:304` 把這段文字寫成預期值。近期的 main 建置（PR 716）D-053 `6a2`、`6b3` 與 SA-066 `4a`、`4b` 也 FAIL。等 rc 部署不會通過，要由 D-053 Redo 改碼並改該測試；SA-066 的 `[no-redo-dispatch]` 理由請更新。
2. **SA-204 也列入略過。** 分類檔列為「不穩定」，但 backlog 狀態是作廢。不同意請刪掉 `.regress-skip` 該行。
3. **分類器看不到使用者原句（D-119，已有單）。** AC-243-03(c) 的「明確要求時放行」要靠它。SA-253 只驗「照分類器判定執行」，缺少原句印 INFO，不計入。

### 略過清單

SA-085、SA-204、SA-207、SA-214、SA-240、SA-060-swe-ommd-handoff-location-defect，都已逐一核對 backlog 狀態欄。SA-205 狀態為 Excluded，沒有 FAIL，未動。

### 腳本修改（rc.6 結果為 PASS/FAIL/SKIP）

| 腳本 | 修改 | rc.6 | 仍 FAIL 的原因 |
|---|---|---|---|
| D-056 | `c`：依 D-064，未設定模型時兩條路徑都不送請求，並印設定提示 | 5/0/0 | |
| SA-062 | 整支改寫：頂層子命令、真實會話 ID、本機 stub；補 AC-062-05 | 8/4/0 | `5a`～`5c` D-127（main 建置已 PASS）；`4b` `--resume` 不認短 ID，SA-082 |
| SA-102 | `4` 改 SKIP（AC-102-04 已作廢） | 6/0/1 | |
| SA-253 | `3b` 依 AC-243-03 拆成 default、auto、bypassPermissions、deny 規則、互動確認 | 17/0/1 | |
| SA-131 | `5` 先實際核准再驗；`P` 改 SKIP（PM 2026-12-20 裁定歸 SA-304；出現伺服器頁面後會恢復判定） | 6/0/1 | |
| D-053 | `2` 先實際核准再 reset | 11/2/0 | `6a2`、`6b3`，見上方第 1 點 |
| SA-066 | `6` 分辨 `approved` 是否為核准依據；`6r` 加驗回答後的狀態。92 秒降為 6 秒 | 8/2/0 | `4a`、`4b`，見上方第 1 點 |
| D-065 | `1b` 改 SKIP（PM 裁定屬 SA-031） | 4/2/1 | `2-*` 訊息文字，D-065；main 建置已 PASS |
| D-018 | 不再跑 cargo test，改為實跑受測執行檔；`5` 由 CI 負責，記 SKIP | 5/0/1 | |
| SA-001、SA-018 | 改用本機 stub，不連真實模型與外部網站 | 7/0/0、5/0/0 | |
| SA-078 | fixture 納入 `tests/acceptance/fixtures/`（SHA256 與腳本常數相符） | 4/0/0 | |
| SA-117 | `1a` 也接受「this call needs approval」；`.git` 不得建立的條件不變 | 14/0/0 | |
| REBRAND-oh-my-jet-1 | `5`、`6` 以版號的 tag 找部署版；缺 tag 或取不到 Release 時 SKIP | 5/3/0 | `3`、`4` 延至 v0.11.0；`6` rc.6 的 `docs/usage.md` 沒有 oh my jet |

### 查證

- **`approved` 推測成立。** 實測 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.6 與 main 建置：v0.9.0 起不寫該欄，手寫 `approved:true` 仍是 Pending；v0.8.0 仍以它為準。只刪掉欄位檢查的話，reset 前後都是 Pending，等於沒有驗到，所以新增共用檔 `mcp_ask.bash`，在啟動詢問時實際回答。
- **沒有放寬斷言。** 用 7 個故意改壞的執行檔（reset 不動作、`mcp get` 改設定檔、權限一律 bypass、stop 不動作、結束後關閉 echo、寫死預設模型、忽略 `--verbose`）跑 8 次，對應條件都 FAIL。SA-066 在 v0.8.0 改寫前後的 FAIL 條號相同。
- **其他版線：** 腳本依適用範圍在 v0.8.0、v0.9.0 與 main 建置跑過；D-065 只跑 rc.6 與 main 建置。SA-062 在 v0.8.0 只有 `1` FAIL：`--bg` 不印會話 ID，後面無法驗。
- 工具在 `/home/ubuntu/Workspace/ommd-sandbox/rcs/`（`reg.sh <ID>` 比照回歸器跑一支；`fake/` 是改壞的執行檔）。

### 未處理

- 輔助檔被當腳本執行（含 `tool_render_lib.py`）由 coordinator 處理。這次新增的共用檔副檔名是 `.bash`，不會被收進去。
- `SA-063 #5a`（uninstall 後目錄殘留）未查，不在本單範圍。

**Done：**（lead 督導結案，2026-12-24）腳本修正 d09364d19 已在 main，6 個略過項目都在 `.regress-skip`。第 1 點由 D-053 Redo 處理（見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-066-redo-lead.md），第 3 點為 D-119。`SA-063 #5a` 未查，留待下一次整輪回歸判讀。

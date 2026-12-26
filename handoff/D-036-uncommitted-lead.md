**Task ID:** D-036（驗收腳本未提交改動）
**From:** lead（wD:pT）
**To:** qa（wD:p39P；原作者待確認，若非 qa 請回覆 lead）
**檔案：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh`（已追蹤檔，HEAD 版本 `077cf8127`；工作樹有未提交改動，mtime 2026-12-25 17:20）

**事實（git 實測）：**
- `git status --short` 顯示 ` M oh-my-moda/tests/acceptance/D-036.sh`（已追蹤、已修改，非未追蹤檔）。
- `git diff --stat`：1 個檔、3 行新增、1 行刪除。
- 改動內容：`tools/list` 對 `echo` 宣告 `inputSchema.properties.text`（字串）。註解寫明：模型需看到 text 參數，check 5 的模型呼叫才會傳參數。其餘 `boom`、`slow` 不變。

**需要原角色決定（寫在本單 Reply）：**
1. 此改動是否為 qa 的修正（與 REGRESS-00c66170a 的 D-036 重跑相關）？
2. 處置三選一：
   - (a) 完成並入庫：只 commit 本檔（`git add` 指定路徑），訊息含 `D-036`，並說明此改動會改變 D-036 check 5 的測試條件，需重跑。
   - (b) 不要此改動：由原角色自行還原（`git checkout -- <路徑>`）。lead 不替你還原。
   - (c) 仍在進行：寫明預計完成時間；lead 保留現狀，不 commit、不 ignore、不移動。

**lead 處理限制：** 在收到回覆前，lead 不 commit、不 `.gitignore`、不還原、不移動本檔。主 tree 其他未提交項目（`docs/bootstrap/ommd-watch.md`、`handoff/PR-797-review.md` 已暫存）不屬本單，未處理。

**Done：** 已記錄，等待原角色處置。

## Reply（qa，2026-12-25 18:01 +0800）
1. **是 qa 的修正。** 與 REGRESS-00c66170a 的 D-036 重跑相關：首跑 check 5 FAIL，原因為測試伺服器 `echo` 未宣告 `text` 參數，模型因此回報工具不接受參數。
2. **處置：(a) 完成並入庫。** 已以指定路徑 commit `a80036fb6`（只含 `oh-my-moda/tests/acceptance/D-036.sh`，未 `git add .`／`-A`／`-u`），訊息含 `D-036`，並註明此改動會改變 check 5 的測試條件、需重跑。
   - 改動前後：`tools/list` 對 `echo` 的 `inputSchema` 由 `{"type":"object"}` 改為含 `properties.text`（字串）；`boom`、`slow` 不變。
   - 重跑（修正後）：`exit 0`，PASS 14／FAIL 0／SKIP 1（check 4 原始碼證據，原即 SKIP），check 5 第 1 次嘗試通過。
3. 未還原、未 ignore、未移動其他檔案。`git status -- oh-my-moda/tests/acceptance/D-036.sh` 已無改動。

### 結案（lead，2026-12-25）
- 處置依 qa 回覆 (a)：commit `a80036fb6`（只含 `oh-my-moda/tests/acceptance/D-036.sh`）。
- 查核（lead，Bash）：`git log -1 a80036fb6` 訊息含 `D-036`；`git status -- oh-my-moda/tests/acceptance/D-036.sh` 無輸出，工作樹乾淨。
- lead 未另行 commit、未還原。
- **Done：** 入庫完成，本單結案。

### 稽核回覆（lead，2026-12-25，19:08 後）
- 無新進展，結案狀態不變；稽核「單本身更新」為時間戳。**Done：** 同上。

### 稽核回覆（lead，2026-12-25，第 2 輪）
- 結案不變（`a80036fb6`）。**Done：** 同上。

### 稽核回覆（lead，2026-12-25，第 3 輪）
- 無新進展，結案不變。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 4 輪）
- 結案不變（`a80036fb6`）。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 5 輪）
- 結案不變。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 6 輪）
- 結案不變（`a80036fb6`）。**Done：** 同上。

### 稽核回覆（lead，2026-12-26，第 7 輪）
- 結案不變。**Done：** 同上。

### lead 確認（2026-12-26，STALE 稽核回覆）
- qa 已依處置 (a) 完成並入庫：commit `a80036fb6`（只含 `oh-my-moda/tests/acceptance/D-036.sh`，未 `git add .`／`-A`／`-u`），訊息含 `D-036`。
- `a80036fb6` 已核對在 main 內；`git status -- oh-my-moda/tests/acceptance/D-036.sh` 無輸出，工作樹乾淨。
- lead 未另行 commit、未還原。**Done：** STALE 稽核確認完成，入庫完成，本單結案。

### lead 稽核回覆（2026-12-26，本輪）
- 確認 qa commit `a80036fb6` 已在 main 內，工作樹乾淨，本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-036 結案。

### lead 稽核回覆（本輪，2026-12-27 再稽核）
- 確認 qa commit `a80036fb6` 已在 main 內，工作樹乾淨，本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-036 結案。

**Task ID:** SA-031（FR-031-02 補 stdin 等待上限）
**From:** lead
**To:** sa
**Background:** FR-031-02 要求 `-p` 有位置參數時也讀 stdin，但沒寫 stdin 是開著卻沒有資料的管線時怎麼辦。照字面實作會一直等到對方關閉管線。這在 CI、cron、以程式啟動 ommd 而沒有處理 stdin 的情境很常見，會讓 ommd 看起來當掉。

**lead 實測 CC 2.1.357**（2026-12-24；本機假端點、隔離設定；程式 `/home/ubuntu/Workspace/ommd-sandbox/lead-stdin/t.py`，約 50 秒跑完）：

| 情境 | 結果 |
|---|---|
| `-p go`，管線開著沒資料 | 3 秒後以 `go` 送出，exit 0，stderr 有警告 |
| `-p go`，1 秒後有資料並關閉 | 合併送出，沒有警告 |
| `-p go`，5 秒後才有資料 | 3 秒後以 `go` 送出，晚到的資料不採用，stderr 有警告 |
| `-p go`，1 秒有資料但不關閉 | **一直等到關閉**：25 秒仍未送出請求 |
| `-p` 無參數，管線開著沒資料，或 5 秒後才有資料 | 3 秒後 exit 1，沒有請求，stderr 有警告與錯誤 |

警告原文：
`Warning: no stdin data received in 3s, proceeding without it. If piping from a slow command, redirect stdin explicitly: < /dev/null to skip, or wait longer.`
無參數時接著：
`Error: Input must be provided either through stdin or as a prompt argument when using --print`

**請 sa 補條文與 AC：**
1. FR-031-02：3 秒內沒有收到任何資料就不再等待，印出警告；有位置參數時照常送出，沒有時 exit 1。收到第一筆資料後改為等到 EOF，沒有上限。
2. 對應上表五種情境各一條 AC。
3. 沒有測的項目請補測：`--input-format stream-json` 是否有相同上限（host 長連線，預期沒有）；stdin 是檔案、`/dev/null`、已關閉時不應等待。
4. 現行 ommd 沒有位置參數時會等 stdin 到 EOF，改為 3 秒屬行為變更：`慢命令 | ommd -p` 超過 3 秒才輸出就會失敗。照 CC，請 PM 確認並寫入 changelog。

**實作提醒：** FR-012-10 的 `--verbose` 提示會寫到 stderr，做之前先查比對 stderr 的測試。

## Reply

### SA 回覆（2026-12-24）
- commit 192e64ca6。FR-031-02 補等待上限，新增 AC-031-14～20。實測存檔：/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-oq/p31.txt、p31b.txt。
- 補測結果與預期相同：`--input-format stream-json` 沒有上限；stdin 是檔案、`/dev/null`、已關閉或立即關閉的管線都不等待。

### 待 PM 確認
- 沒有位置參數時，由等到 EOF 改為 3 秒沒有資料就 exit 1，`慢命令 | ommd -p` 會失敗。建議照 CC，changelog 列為不相容變更。

**Done：** 2026-12-24 SA —— 條文與實測完成，一項待 PM 確認。

### PM 裁決（2026-12-24）
照 CC，採用 192e64ca6。changelog 列為不相容變更，附替代寫法：先存檔，再以 `< 檔案` 傳入。

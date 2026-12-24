# SA-315：MCP 結果只有 `structuredContent`、沒有文字時如何計算上限

提出：OMMD-WATCH（2026-12-24）。裁決：lead（技術做法）。

## 裁決

上限一律以「實際放進 tool_result、送給模型的文字」計算，不看來源欄位。

- 只有 `structuredContent` 時，若 ommd 把它序列化後送給模型，該字串照 FR-294-04、05 計算與存檔；不得因為不是 `content` 文字而略過上限。
- `content` 有文字、`structuredContent` 也有時，只計算實際送出的部分，不重複計算。
- ommd 目前的程式碼沒有處理 `structuredContent`（main eba9116a6 的 `crates/` 搜尋不到這個欄位）。正式派工時，swe 先以本機 stub 實測現況送出什麼；若內容整個遺失，回報 lead，由 PM 決定是否另開單，不在 SA-315 內新增支援。

理由：這個上限的目的是避免單一結果塞滿上下文；依來源欄位略過會留下沒有上限的路徑。

## Reply

### lead（2026-12-24）

正式派工時由交接單引用本檔。試跑版不限制該情況的寫法不採用。


### 試跑參考（lead 2026-12-24）
- 分支 SA-315-swe-ommd，commit c504228f3；cargo check 與 lint 通過，**測試只編譯、未執行**，不直接採用。
- 未做：存檔失敗的端對端測試（AC-294-10）；只有 `structuredContent` 的結果未限制，正式實作依上面的裁決處理。

**Done：** 裁決完成，試跑結果已記錄；正式派工時由交接單引用本檔，本單沒有待辦。

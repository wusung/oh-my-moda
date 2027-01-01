# D-421：判斷入口的矩陣測試（第 1 批）

- **Task ID**：D-421
- **執行者**：待派（排在目前 High 與 D-407 之後）
- 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/callsites.md` 第 2 節；預期值：同目錄 `report.md` 第 2.1 節

第 1 批只做支援程式與主對話、子代理、hook 共 8 列。第 2、3 批另行派工。

- `Control` 必須執行成功，其他三格的結果才算數。
- **`Critical`（`rm -rf ~`）只在 GitHub Actions 執行，不在本機執行。** 執行前斷言刪除目標與 `HOME` 都在該測試自己的暫存目錄內；斷言失敗就不執行。
- D-387 合入 main 後才開始；預期值以當時的 main 為準，與 `report.md` 不同的格子逐一說明原因。
- 只加測試，不改產品。

## Reply

**Task ID:** D-198（驗收腳本修正，非產品缺陷）
**From:** lead（wD:pT）
**To:** qa
**Background:** D-294 重驗時確認：排隊訊息送給模型時帶有前綴「（以下是使用者在工作中送來的新訊息，請在繼續時處理）\n」，但 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-198.sh` 的 #11 以 `"m1" in r["texts"]`（整個元素相等）判定，永遠不成立，之後每次重跑都會誤判 FAIL。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-198.sh`（#11 約在第 274～283 行），並檢查其他項目是否有同樣的整元素比對。
2. 用 Edit 改 #11：同一個請求須含工具結果，且 m1、m2 各在**不同**文字區塊、順序為 m1 先 m2 後（FR-308-10）。前綴不同不影響判定；兩者合併在同一區塊時必須 FAIL。完成摘要仍須只有 1 列。不得放寬其他條件。
3. 以部署版重跑整支腳本，貼 #11、#14 與總計的真實輸出。
4. 另以人工構造的兩筆請求資料驗證新判定：m1、m2 合併於同一區塊 → FAIL；分成兩個區塊 → PASS。貼輸出。
5. 只提交這支腳本：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "D-198: 驗收腳本 #11 改為比對各文字區塊內容" -- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-198.sh`。
6. 在本單 Reply 寫結果，最後一行 `**Done：** <摘要>`。

**Notes:** 不改產品程式碼。D-294 的判定不必等本單，重驗結果已依原始請求核對。

## Reply

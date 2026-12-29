**Task ID:** SA-272
**來源：** REGRESS-e3420b7ef 驗收回歸（部署 e3420b7ef，ommd 0.0.0-main.ge3420b7ef）。SA-272 由 regress-80dd1e665.md 的 PASS 變為 FAIL（新出現失敗）。
**失敗項目**：AC-266-02 ask 參數級規則互動模式未提示確認，工具在詢問前已被呼叫（asked=0 went=0 回答前已呼叫=[]），驗收腳本 oh-my-moda/tests/acceptance/SA-272.sh。

**原因（腳本實測原文）**：
> FAIL 2 ask 參數級規則：互動模式應提示確認（asked=0 went=0 回答前已呼叫=[]）

**建議修正點**：從 main 開 worktree，修復 ask 參數級規則在互動模式下於工具調用前必須提示確認（回答 y 後才執行，且回答前 server 不得收到 tools/call）。驗證：`bash oh-my-moda/tests/acceptance/SA-272.sh <沙盒> ommd`，AC-266-02 須 PASS。

**分類：** 實作缺陷

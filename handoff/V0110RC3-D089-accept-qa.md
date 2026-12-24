**Task ID:** D-089（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** D-089 的 #6（moda 的 `reasoning_content` 解析為 thinking）標 ⏭，理由「黑箱不可見、只能看原始碼」不成立：(a) ⏭ 只限環境限制；(b)「需互動 TTY」不算不可觸達，應以 herdr pane 實操或 `script -qec` 驗證（驗收程序硬規則 (d)）；(c) REQ-323 的 thinking 列寫明 moda 讀取 `reasoning_content` 後照常顯示，表示應有可觀測輸出。部署版 `ommd @ 00c66170a`。本單只補測，不判定。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-089.md（#6 原紀錄）
- REQ-323 的 thinking 列（moda 讀取 reasoning_content 的條文）；`rg 'REQ-323' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`
- ACCEPT-procedure-qa.md 的 (d) 規則

**做法：**
1. 以本機 stub 充當 moda 的 `/chat/completions`，回應同時含 `reasoning_content` = `moda-reason-d089` 與文字（例如 `ok-d089`）。假金鑰、127.0.0.1、隔離 HOME。
2. 以互動模式的 moda 路徑執行：優先 herdr pane 實操，或 `script -qec "timeout 60 <ommd 指令>" /dev/null` 搭配延遲送鍵。送出一則訊息後等待回覆。
3. 擷取畫面或輸出，檢查是否出現 `moda-reason-d089`（thinking 內容）。**貼真實輸出**，並以 grep 記錄結果。
4. 同時以 `-p` 執行一次，記錄 stdout／stderr 是否出現 thinking 內容，並說明與互動模式的差異。
5. 若實測後確認 moda 路徑沒有任何顯示出口：直接寫明證據（實際畫面、grep 結果、stub 收到的請求摘要），不要以 ⏭ 代替。PM 再判定是 REQ 待釐清或實作缺陷。

**產出：** 在 `docs/acceptance/D-089.md` 追加 `## 重驗` 段，含真實輸出與「僅補測、未判定」標示。腳本與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。**

## Reply

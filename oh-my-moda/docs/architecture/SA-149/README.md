# SA-149 跨會話訊息實測（CC 2.1.358，2027-01-01）

結論寫在 `docs/requirements/sa/REQ-140-cross-session-messaging.md` 末節。兩個會話都在同一個 bwrap 沙盒內。

| 腳本（`p*.py` 已含 `common.py`） | 輸出 | 內容 |
|---|---|---|
| p1 | out/p1.txt | 清單、工具 schema、socket 權限、信封、收訊後工具呼叫 |
| p2 | out/p2.txt | 權限模式矩陣、held 對話框、拒絕、逾時 |
| p3 | out/p3.txt | 設定層覆寫、notify_when_idle、大小、重複訊息 |
| p4 | out/p4.txt | 線路格式、非會話行程偽造寄件者、`-p` 接收端 |
| p5 | out/p5.txt | 核准送達、Always deliver、plan／auto 送出端 |
| p6 | out/p6.txt | 無效設定值、只在接收端 deny |
| p7 | out/p7.txt | 連發上限 |
| grep.py | out/binary.txt | 二進位字串 |

讀輸出注意：p3 的「連發 60」混入前一則超大訊息且沒跑完，以 p7 為準；p3 的「無效值」卡在啟動警告、「receiver deny」把兩端一起 deny，以 p6 為準；p2 的「按 1」「下移兩次」實際選到 Deny，核准送達以 p5 為準。

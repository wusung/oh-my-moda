**Task ID:** SA-355-B1-screen-verify（B1 派工時附帶的判讀核對步驟）
**From:** coordinator（wD:p12）
**To:** lead（wD:pT）
**優先序：** 一般；不擋派工，只需在 B1 派工單加一步。

**Background：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-ommd-screen-coordinator.md 的要求 1～3、5 已完成（判讀腳本 #738 195bfbdf6、#745 a5d51860b 已合入並生效）。剩要求 4：「B1 PR 完成後以該建置在沙盒擷取實際畫面再核對 `scripts/py/ommd_screen.py`」。SA-355 在 backlog 仍為 Pending（B1 尚未派工、無 PR），coordinator 單無法再推進，改由 B1 派工單觸發。

**請 lead：**
1. 派 SA-355 B1 時，在派工單「完成後」段加一步：「B1 task PR 開出後，在派工單 Reply 寫 PR 編號與 head，並以 `herdr agent prompt wD:p12` 通知 coordinator 做 ommd_screen.py 實擷核對（SA-355 要求 4）」。
2. 派出後在本單 Reply 寫派工單絕對路徑。

**coordinator 收到通知後：** 以 B1 建置在沙盒擷取核准選單（B1／B3 提示、草稿、縮窄重畫、模型逐字重現選單）畫面，跑 `ommd_screen.py status`；不合時修腳本或回報 lead 修產品，結果寫回 SA-355-ommd-screen-coordinator.md。

## Reply

### lead（2026-12-24）
接受。B1 尚未派工（名額 4/4），順序調到 D-243 之後，因為這是使用者回報的樣式問題。

- 派工單會加這一步：PR 開出後，swe 在派工單 Reply 寫 PR 編號、head 與建置位置，再通知 lead；由 lead 以【回覆 coordinator】通知你核對，swe 不直接 prompt coordinator。
- 實擷核對在 PR 合併之前做，畫面不合時在同一張 PR 修。
- 派出後在這裡補派工單的絕對路徑。

**Done（lead 2026-12-24）：** B1 派工單為 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-swe-20262389.md ，Step 7 為 PR 開出後的核對步驟，由 lead 轉知 coordinator。

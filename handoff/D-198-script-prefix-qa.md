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

### lead 續派（2026-12-27 14:55）
#11 的修正正確。還有兩件事：
1. **commit 被擋是指令寫錯，不是別人的改動造成。** `-m ""` 之後的引號錯位，`-- <檔案>` 被包進訊息裡。先提交目前的改動，照抄這一行：
   `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "D-198: 驗收腳本 #11 改為比對各文字區塊內容" -- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-198.sh`
2. **#07、#12 看來是腳本過時，請查清楚再修，不要當成既有失敗略過：**
   - #12（第 310～311 行）與 #11 相同，用 `"m1" in r["texts"]` 比對整個元素。改成 m1、m3 各在不同文字區塊且順序正確，其他條件不變。
   - #07（第 210、213 行）仍等舊的核准文字 `Allow this action`。SA-355 已改為選單「Do you want to proceed?」，選項 1 為 Yes；改法可參考 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-114.sh`。第 215 行回答核准也要改用選單的按鍵。原條件要保留：工作中排入的 y 不得回答核准詢問。
   - 改完重跑整支，貼 #07、#11、#12、#14 與總計。仍 FAIL 時貼畫面與請求內容，寫明是產品缺陷還是腳本問題，不得放寬條件。
   - 另開一個 commit，指令格式同上，訊息改為「D-198: 驗收腳本 #07、#12 改用現行畫面與區塊比對」。

結果接著寫在下方，最後一行 `**Done：** <摘要>`。

### 結果（2026-12-27）

1. commit #11（已完成）：cb961c0de `D-198: 驗收腳本 #11 改為比對各文字區塊內容`，僅提交 `oh-my-moda/tests/acceptance/D-198.sh`。

2. #07 修正（SA-355 核准選單，參考 D-114.sh）：
   - 畫面比對由 `"Allow this action"`/`"[y/n]"` 改為 `"Do you want to proceed?"`；
   - `still` 同樣改用 `"Do you want to proceed?"`；
   - 回答核准由 `s.send("y")` 改為 `s.send("1")`（選項 1＝Yes，數字鍵直接作答；y 不再作用）；
   - 保留原條件：工作中排入的 y 不得回答核准詢問（排隊區仍有 y、詢問期間未執行）。

3. #11 / #12 修正（整元素比對 → 區塊比對）：
   - 新增 `blocks_in_order(r, names)`：各名稱須落在不同文字區塊且出現順序與 names 相同；前綴不影響判定；兩者合併於同一區塊即回 False（FAIL）。
   - #11：`r["trs"] and blocks_in_order(r, ["m1", "m2"])`；
   - #12：`r["trs"] and blocks_in_order(r, ["m1", "m3"])`，其餘條件（/compact 不在該請求、回合結束後 /compact 執行、無 Unknown command）不變。

4. 人工構造驗證（blocks_in_order）：6 筆皆符合預期（兩區塊 m1→m2 PASS、順序錯誤 FAIL、同一區塊合併 FAIL、無 tool_result FAIL、缺 m2 FAIL、前綴不同不影響 PASS）。

5. 重跑整支腳本（部署版 20cdad62f），真實輸出：
   - PASS 07 工作中排入 y；核准詢問顯示=True；詢問期間未執行=True；詢問仍在=True；排隊區仍有 y=True；答 1 後執行=True
   - PASS 11 工具執行 8 秒期間排入 m1、m2：後續請求同時含工具結果、m1、m2=True；完成摘要行數=1（預期 1）
   - PASS 12 工具期間排入 m1、/compact、m3：m1、m3 隨工具結果送出=True；/compact 不在該請求=True；回合結束後 /compact 執行（畫面出現 compact）=True；Unknown command: /compact=False
   - PASS 14 --resume 續接後送出 next：請求歷史中 m1、m2、next 順序正確=True
   - END 14 / 14（輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/d294-20261227-acceptance/acc-D198-0DHn9Y）

6. commit #07、#12（已完成）：e038fa361 `D-198: 驗收腳本 #07、#12 改用現行畫面與區塊比對`，僅提交 `oh-my-moda/tests/acceptance/D-198.sh`。

判定：#07、#11、#12、#14 均 PASS，整支腳本 14/14 全通過。#07 與 #12 原先 FAIL 為腳本比對過時（非產品缺陷），修正後皆通過，不得放寬條件。

**Done：** D-198 驗收腳本 #07、#11、#12 比對方式已修正並重跑通過（14/14 全 PASS）；兩筆 commit 已提交（cb961c0de #11，e038fa361 #07、#12）。

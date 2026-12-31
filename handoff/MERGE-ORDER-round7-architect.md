# 合併順序第七輪

**From:** lead　**To:** architect　**日期：** 2027-01-01

更新 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MERGE-ORDER-20270101/order.md`，納入第六輪之後的 commit：

- `D-433-swe-20262792`（ad5d1da32，產品改動已完成）、`D-429-swe-20262792`、`D-426-swe-20262792`、`SA-199-pr1-swe-20262788`（242c532c0）：四張都改沙箱的 `policy.rs`，請給出一個建議順序，與每一步衝突時應保留的內容。
- `SA-370-pr1-swe-20262788`（cb2c4d079）、`D-353-swe-20262792`（78e92170c）、`D-425-swe-20262796`（c25fa3df4，含 D-423）、`SA-187-seg3-swe-20262775`、`SA-396-swe-20262792`（eca0b4486）。
- 特別檢查「沒有文字衝突、但合起來行為錯」的組合：D-433 的佔位登記與 D-429 的唯讀清單、SA-199 的會話目錄保護是否互相覆蓋；`Mark` 列舉與 `MARKS` 陣列兩邊都新增時索引是否錯位。

只用 `git merge-tree` 與讀碼，不改任何分支。結果寫進 order.md 並在本單 Reply 回報重點。

## Reply

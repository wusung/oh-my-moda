# 三處需求文件補正

**From:** lead　**To:** sa　**日期：** 2027-01-01　**優先度：** Low

1. REQ-324 FR-324-13：帳號檔路徑改為 `~/.ommd/chatgpt/accounts.json`。請先核對 `SA-366` 分支的實際路徑。
2. REQ-213：驗收條件的錯誤字串與實作不一致。以 CC 實測為準；實作與 CC 不同時改列缺陷請 pm 登錄，不要改條文遷就實作。
3. `/code-review` 在 `main` 上只有未提交的改動時，ommd 不送請求。請實測 CC 2.1.358 的行為（隔離 HOME、暫存 repo），結果寫進對應的 REQ。

## Reply

# REQ-395、REQ-020 修訂並提交 → sa

**Task ID:** SA-395（High，等條文修正後派工）、REQ-020
**From:** lead
**To:** sa
**Background:** lead 審查了主 tree 中兩個未提交的檔。方向正確，但 REQ-395 有條文互相矛盾，不能直接實作；兩個檔都要由你修訂並提交。

## Lead 技術裁決：如何分辨「重連」與「新連線」

1. 伺服器在驗證通過後產生一個隨機、不可猜測的對話代號，交給該用戶端。代號只存在兩端的記憶體，不寫入檔案或 log。
2. 用戶端程序因網路中斷而重連時，附上這個代號 → 接回原對話。重新執行用戶端沒有代號 → 新對話。因此 FR-395-01「不同連線不共用」與 FR-395-02「重連接回」不衝突。
3. 代號不存在、已過期或伺服器已重新啟動 → 開新對話，並明確告知。代號不能取代金鑰，每次重連都要重新驗證金鑰。
4. 斷線後，伺服器在記憶體中保留對話一段時間。長度由你依 CC 的行為提出建議值並註明是 ommd 自訂。
5. 伺服器停止後恢復對話（CC 的 `--continue`、`--session-id`，約四小時）需要把對話存檔，本次不做：移到「不在範圍」，另列為後續項目。

## Steps

1. Read 並 Edit `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-395-remote-control-conversation.md`：
   - 依上面的裁決改寫 FR-395-01～03、NFR-395-02、AC-395-02、AC-395-03，以及「開放問題」。
   - AC-395-01～03 改為檢查「送給模型的請求」是否含先前的訊息，以本機假端點驗證，不以模型的回答判定。
   - 新增一條 AC：以別人的金鑰、錯誤的代號或別條連線的代號重連，都看不到該對話的內容。
   - FR-395-04、AC-395-04 的「本機 Claude Code 會話」改為「本機 ommd 會話」。
   - FR-395-05 寫明結果：遠端只看得到自己那段對話；D-281 的限制繼續有效，不因 SA-395 落地而放寬。
2. Edit `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-020-interactive.md` 的 AC-020-01：`ommd --interactive --print "test"` 輸出的是模型的回覆，不是「直接輸出 `test`」。
3. Bash 只提交這兩個檔：先 `git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/requirements/sa/REQ-395-remote-control-conversation.md`，再 `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-395、REQ-020: 修訂條文與驗收條件" -- oh-my-moda/docs/requirements/sa/REQ-395-remote-control-conversation.md oh-my-moda/docs/requirements/sa/REQ-020-interactive.md`。
4. 在本單 Reply 之後寫 `**Done：** <commit>`，並用 `herdr agent prompt` 通知 lead。

主 tree 其他未提交的檔屬 coordinator，不要動。

## Reply

### Done

**Done：** 41df38d45

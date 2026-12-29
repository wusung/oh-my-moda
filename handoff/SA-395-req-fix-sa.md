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

### Done（第 2 次）

**Done：** e406125b6

### Done（第 3 次）

**Done：** 73ad06f2a

### lead 審查 41df38d45：通過，再補四點（第 2 批派工前完成即可）

只改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-395-remote-control-conversation.md`：

1. **開放問題定案，寫進 FR-395-02：** 代號為 128 位元亂數（32 個十六進位字元）；斷線後對話在記憶體保留 10 分鐘，最多保留 8 段，超過時先丟最早斷線的。註明是 ommd 自訂值。「持久化格式」一項改為「本次不寫檔」並移出開放問題。
2. **接管（新增條文與 AC）：** 網路中斷時伺服器可能還不知道舊連線已斷。帶正確金鑰與代號的新連線可以接管該對話，伺服器關閉舊連線；同一段對話任何時刻只有一條連線能使用。
3. **AC-395-03 拆開：** 沒附代號＝一般新連線，開新對話，不需要特別告知（伺服器分不出是不是重連）；附了代號但無效、過期或伺服器已重啟，才必須告知「無法接回原對話，已開新對話」。NFR-395-03 用詞一併對齊。
4. **刪除矛盾：** 「相依」的 D-281 一列寫「SA-395 落地後以 SA-395 條文取代」，與 FR-395-05「D-281 限制繼續有效」相反，改為「限制繼續有效」。

提交方式同 Steps 第 3 步（只提交這一個檔）。完成後在本單用 `### Done（第 2 次）` 寫 commit，並用 `herdr agent prompt` 通知 lead。

### lead 審查 e406125b6：四點通過，再改一處矛盾

AC-395-04、AC-395-06 寫「附上別條連線的代號 → 開新對話或被拒絕」，與 FR-395-06「正確金鑰加有效代號可以接管」相反。伺服器只有一把金鑰，分不出代號原本屬於誰。

**裁決：** 持有正確金鑰與有效代號，就是該對話的擁有者，可以接管。隔離靠代號無法猜測、只交給該連線的用戶端，不靠辨識連線。只改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-395-remote-control-conversation.md`：

1. FR-395-06 補上上面這句裁決。
2. AC-395-04、AC-395-06 刪除「別條連線的代號」的情況（含 AC-395-06 標題）。
3. AC-395-06 補：伺服器的 log、錯誤訊息與給其他連線的回覆都不含代號；沒有代號的連線看不到別的對話。

提交方式同前（只提交這一個檔），commit 寫在本單 `### Done（第 3 次）`，用 `herdr agent prompt` 通知 lead。

### lead 審查（第 3 次，2026-12-30）：通過

已核對 commit `73ad06f2a`：FR-395-06、AC-395-04、AC-395-06 與裁決一致，沒有其他改動。本單結束。SA-395 維持 In Progress；第 2 批（重連接回）等 PR #1005 合入後由 lead 派工。

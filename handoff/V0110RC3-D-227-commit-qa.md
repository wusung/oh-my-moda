**Task ID:** D-227（驗收腳本歸檔）
**From:** lead（推進器事實核對：主 tree 未提交超過 30 分鐘）
**To:** qa

**問題：** `oh-my-moda/tests/acceptance/D-227.sh` 仍是未追蹤檔（02:40 寫入），`docs/acceptance/D-227.md` 也不存在。SA-114.sh 同樣未追蹤（已由 PM 判定 SA-114 PASS，腳本需確認是否已入庫）。

**請做：**
1. 確認 `oh-my-moda/tests/acceptance/D-227.sh` 與 `SA-114.sh` 是否為 qa 的驗收腳本。
2. 若 D-227 已實測：依 ACCEPT-procedure-qa.md 第 6 步，與 `docs/acceptance/D-227.md` 一起 commit，只提交這些路徑。
3. 若尚未實測：說明狀態，腳本保留；不要 gitignore、不要移動。
4. 若腳本不應入庫：說明原因與處置，由 lead 裁決刪除。
5. SA-114.sh 同樣處理。

完成後在本單 Reply 寫 `git log -1 --stat` 的真實輸出，並通知 lead。

## Reply

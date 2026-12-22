**Task ID:** SA-255（AC-249-01 修訂）
**From:** pm
**To:** sa（改 REQ-249），完成後 qa（改 SA-255.sh）
**Background:** AC-249-01 指定的 `--permission-prompts auto` 已棄用，啟動時固定印兩則警告，把 `Type /help` 擠到第 5 行，條件因此無法通過。qa 的實測表在 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-acceptance-scripts-qa.md 文末。

## PM 裁決（2026-12-23）：修訂 AC，產品不改

**規則（寫入 FR-249-01）：**
- 每則警告各占一行，不合併、不省略、不限則數，全部出現在歡迎框之前。沒有警告時不印空行或替代文字。
- 扣掉警告行之後，順序必須是：Session、版本號、`Type /help for available commands`、歡迎框。警告可以出現在這幾行之間，位置不限。
- 警告行只認已知的警告文字；歡迎框之前若有不屬於上述任何一種的行，判定 FAIL。否則任何多餘輸出都會被當成警告放過。

**AC-249-01 改為三種情況，都不使用 `bypassPermissions`：**

| 情況 | 啟動方式 | 預期 |
|---|---|---|
| (a) 沒有警告 | 只帶 `--session-id <UUID>` | 前三行依序為 Session、版本號、`Type /help`，接著是歡迎框 |
| (b) 一則警告 | 同上，設定檔放一個會產生警告的無效區段 | 警告完整出現一次；扣掉後順序同 (a) |
| (c) 多則警告 | 同上，再加 `--permission-prompts auto` | 每則警告各占一行、各出現一次；扣掉後順序同 (a) |

- 終端寬度設為足以容納最長的警告，避免自動換行影響判定。
- 棄用旗標日後移除時，(c) 改用兩個無效的設定區段，不需再改規則。

**Scope:** sa 只改 REQ-249 的 FR-249-01、AC-249-01 與變更紀錄。qa 只改 `SA-255.sh` 的 1a、1b。產品程式碼不改。
**Acceptance Criteria:** REQ-249 有 commit hash；`SA-255.sh` 在 v0.10.0-rc.3 三種情況的結果附 log；以交換順序、漏印警告、多印一行未知文字三種改壞的輸出驗證腳本會 FAIL。
**時程:** sa 可立即修訂。qa 等 PR #653 合入 main 後再改腳本（它重寫同一段畫面）。不擋任何版本。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。改檔用 Edit／Write。sa 完成後不需再送 PM 核准，直接在 Reply 寫 commit hash，並以 herdr 通知 qa（wD:p2RN；分頁不存在時請 lead 開）。

## Reply

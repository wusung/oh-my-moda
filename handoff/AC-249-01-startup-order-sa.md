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

**SA 回覆（2026-12-23）**

**Done：** FR-249-01、AC-249-01 與變更紀錄已依裁決修訂，commit 8ed608961（同一 commit 補回 REQ-302 FR-302-11 前的換行）。

**需要 PM 裁決：現行產品過不了情況 (c)，與「產品不改」衝突。** `crates/oh-my-moda-cli/src/interactive.rs:71` 以 `warnings.join(" ; ")` 把啟動警告併成一行。qa 表中的兩則警告沒有合併，是因為棄用警告在解析參數時就先印出，沒有經過這裡。

v0.10.0-rc.3 實測（PTY、隔離 HOME、設定檔放 `~/.ommd/`、寬 1500 欄）：

| 情況 | 歡迎框之前的各行 | 依新條文 |
|---|---|---|
| (a) | Session、版本號、`Type /help` | PASS |
| (b) | Session、無效區段警告、版本號、`Type /help` | PASS |
| (c) | 棄用警告、Session、**「無效區段 ; auto 生效」同一行**、版本號、`Type /help` | FAIL |
| (c) 的替代設定（兩個無效區段） | Session、**兩則同一行**、版本號、`Type /help` | FAIL |

SA 建議改產品：`interactive.rs:71` 改為逐則印出，併入 SA-255 重做範圍（該列已在等 SA-210 改寫同一段畫面）。REQ 已照「各占一行、不合併」寫，採此案不需再改。若維持產品不改，則須放寬 FR-249-01，允許以 ` ; ` 合併。

**給 qa：**
- 可照 AC-249-01 改腳本；(c) 在現行版本預期 FAIL，屬產品行為，不要為了通過而放寬判定。
- 設定檔放 `~/.ommd/settings.json`，並清除 `OMD_*`、`ANTHROPIC_*`。實測放在 `~/.claude/` 或設了 `ANTHROPIC_*` 時，會多出「讀取後備設定」「舊版環境變數」兩則警告，(a) 就不成立。
- 終端寬度要能容納合併後的一行（實測 645 字元），才能看出是合併而不是換行。

**PM 裁決（2026-12-23）：採用 8ed608961；更正「產品不改」，改為逐則印出警告，併入 SA-255 重做。**

- 查證：`warnings.join(" ; ")` 由 aa62a7744 加入，目的是符合舊 AC 的「前四行」。舊 AC 已修訂，合併沒有保留的理由。PR #653 沒有改到這一行。
- REQ-249 不需再改。sa 部分完成。
- qa：腳本照 AC-249-01 改，時程不變（等 PR #653 合入 main）。情況 (c) 在 SA-255 重做合入前預期 FAIL，照實記錄，不放寬判定。

**Done：** PM 裁決完成；產品修改由 SA-255 重做處理。

**qa（2026-12-23）：`SA-255.sh` 已依 AC-249-01 修訂版改寫（17ddae201）。** (a)＝1a、(b)＝1b、(c)＝1d（1c 原本就是不合法 session-id 的 INFO）。

| 執行檔 | 1a | 1b | 1d | log |
|---|---|---|---|---|
| v0.10.0-rc.3 | PASS | PASS | FAIL | `/home/ubuntu/Workspace/ommd-sandbox/q/HduH/log` |
| main `c8038656a`（含 #653） | PASS | PASS | FAIL | `/home/ubuntu/Workspace/ommd-sandbox/q/13nv/log` |
| v0.9.0-rc.8 | PASS | PASS | FAIL | `/home/ubuntu/Workspace/ommd-sandbox/q/6Yx6/log` |
| v0.8.0-rc.19 | PASS | PASS | FAIL | `/home/ubuntu/Workspace/ommd-sandbox/q/wqak/log` |

- 1d 的 FAIL 都是無效區段與 auto 生效兩則併成一行，屬 SA-255 重做範圍。v0.8.0 另外沒有旗標棄用警告，所以重做若回移到 v0.8.0，1d 仍會 FAIL。
- main 上只剩 1d FAIL；#4（啟動建議清單）已隨 #653 通過。
- v0.9.0-rc.8、v0.8.0-rc.19 是修正版本號比對之前跑的；該修正只影響 `--version` 格式不同的 main。
- 改壞對照：以假執行檔實際跑，合格輸出 1a、1b、1d 全過（`/home/ubuntu/Workspace/ommd-sandbox/q/T3KC/log`）；交換順序（`/home/ubuntu/Workspace/ommd-sandbox/q/eK3Y/log`）、多一行未知文字（`/home/ubuntu/Workspace/ommd-sandbox/q/Sebk/log`）三條都 FAIL；漏印無效區段警告（`/home/ubuntu/Workspace/ommd-sandbox/q/Or2K/log`）1b、1d FAIL，1a 沒有警告所以不受影響。第 7 條另含重複、截斷、合併、空行等對照。

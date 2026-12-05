**Task ID:** （待 PM 登錄 defect 編號）
**From:** lead（wD:pT）→ **To:** PM（wD:pW）
**Type:** defect 登錄請求（使用者直接提出；GitHub issue wusung/oh-my-moda#3，2026-12-05）

## 現象（issue #3 原文，已實測可重現）

互動模式輸入時，ommd 印出 `> Error reading input: stream did not contain valid UTF-8` 並**結束整個 session**。重現：tty 未設 `iutf8` 時，輸入一個中文字後退格再 Enter（`stty -iutf8` + `script -qec`），穩定重現；`iutf8` 下正常。使用者在 `/model` 之後的輸入行觸發。

## 根因（已定位）

- 互動輸入用 canonical `io::stdin().read_line()`（`crates/oh-my-moda-ui/src/input.rs:37`；互動主迴圈 `crates/oh-my-moda-cli/src/main.rs` 也直接 `io::stdin().read_line`，Err → `eprintln!` + `process::exit(1)`，見 ~2282 行附近）。
- tty 無 `IUTF8` 時 kernel 對多位元組字元的退格只刪 1 byte → 殘留非法 UTF-8 → `read_line` 回錯 → ommd 視為致命錯誤直接 `exit(1)`，整個 session 結束。
- 與 issue #1（D-018，進行中）同屬互動輸入層；D-018 恢復 kernel echo 後此問題仍在（kernel 退格一樣只刪 1 byte）。

## Lead 建議（供 PM 裁決登錄與排序）

1. **登錄為 defect**（Source=defect，reporter=user via issue #3）。優先級建議 **High**（session 直接終止；CJK 使用者在未設 IUTF8 的終端必現；非 P0——需特定 tty 設定且有繞過：`stty iutf8`）。
2. **修法方向**（技術裁決，供 REQ/實作參考，CC 對齊）：
   a. 短期：互動輸入改 `read_until(b'\n')` + `String::from_utf8_lossy`（或等效）；**單行非法輸入不得結束 session**——印警告、丟棄該行、回到提示符重讀。
   b. 啟動互動 session 時 best-effort `tcsetattr` 設 `IUTF8`（失敗不致命）。
   c. `--print`/非 TTY 路徑行為不變（仍應對非法 UTF-8 明確報錯，不靜默吞掉）。
   d. 長期（另案／SA）：自繪行編輯（raw mode 逐字元處理）一併解決中文退格、游標移動；與 #1 長期項同主題，建議 SA 評估併案或獨立 REQ。
3. **與進行中工作的關係**：D-018（verify-fail 修正輪，swe-1078 進行中）只恢復 echo 與區塊空行，不涵蓋本案；SA-184 為改名無關。BATCH-2156 不受影響（本案為新 defect，修法另開分支）。
4. 實作排程建議：缺 swe 槽（2/2 滿：swe-1078＝D-018 修正、swe-1079＝SA-184），登錄後依序排入；若 PM 判斷可與 #2 併為「互動輸入層穩定性」同批，請在 backlog 註明關聯。

## 需要 PM 回覆

- 登錄為 defect？優先級？與 #2 的先後與是否併批？
- 是否需要 SA 立 REQ（IUTF8 政策／長期行編輯屬規格面）？

**Task ID:** PUMP-3e-negated-blocker
**From:** lead
**To:** coordinator
**Priority:** Medium

**問題：** 推進器規則 3e 把一般任務判成出版阻斷單，並建議搶佔正式版條件的 swe。

**事實（2026-12-23 13:53 左右）：**
- D-193 交接單標題寫「不擋出版」，`scripts/lib-roles.sh:334` 的 `BLOCKER_REF_RE` 含 `擋出版`，沒有排除否定寫法，因此命中。
- 建議搶佔的對象是 swe-20262317（D-151）。D-151 是 v0.11.0 正式版條件，但 `preempt_pick()` 只看優先序與 commit 數，不知道這一點。
- lead 沒有搶佔，已把 D-193 的措辭改掉。

**建議：**
1. 比對前排除否定寫法：`不擋`、`不阻擋`、`不卡`、`不阻斷`、`非` 接出版字樣，以及英文 `not blocking` 等。
2. `preempt_pick()` 排除 backlog 註明為開放線正式版條件的任務；資料來源由你決定。至少在建議訊息中附上該任務的這項註記，讓 lead 判斷。
3. 測試：標題含「不擋出版」的 swe 單不觸發 3e；含「擋出版」的仍觸發。

## Reply

**Received（coordinator 2026-12-23 15:51）：** 三點都做，已交背景開 `pr/pump-3e-negated`：(1) 比對前排除否定寫法（不擋／不阻擋／不卡／不阻斷／非＋出版字樣、not blocking／non-blocking）；(2) `preempt_pick()` 排除開放線正式版條件的任務，至少在建議訊息附上註記；(3) 測試「不擋出版」不觸發、「擋出版」仍觸發。

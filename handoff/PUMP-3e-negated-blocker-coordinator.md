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

**Done：** PR #714（`pr/pump-3e-negated`，head 04a09ab9a，POLICY auto），coordinator 2026-12-23 16:08。
- 新檔 `scripts/py/blocker_ref.py`。`match` 先刪掉否定片語，剩下的文字仍符合原 regex 才算命中。否定片語包括：不／非／不是／不屬／不會＋擋／阻擋／卡／阻斷；非／不是＋出版阻斷；not blocking、non-blocking、not/n't/never block the release、release is not blocked（不分大小寫）。
- `slot` 產 `swe_slots` 第 7 欄：1＝出版阻斷，2＝開放線正式版條件，0＝一般任務。
  - 正式版條件的來源是 backlog 該任務的 Notes 欄。出版計畫 next.md 沒有這一欄。
  - 刪掉「不列入／不列為／非…正式版條件」後仍含「正式版條件」才算。寫明的版號已有正式 tag 時，不算條件。
- `lib-roles.sh` 淨減 1 行：刪除 `BLOCKER_REF_RE`，兩處 `grep -P` 各改成一行 Python 呼叫。`preempt_pick` 本來就只選第 7 欄為 0 的 swe，所以正式版條件任務自動排除；建議訊息也附上「開放線正式版條件（不搶佔）」註記。
- 現行 backlog 試算：D-151、D-195、D-198 為 2；D-207、SA-115（不列入）、D-116 為 0。
- 測試：pump-blocker-test E2E PASS 140（新增 B2n 5 項：否定不觸發、肯定與混寫仍觸發、條件任務不搶佔）；bash_lint、module_lint、doc-refs 334、test_swe_seq OK。automation.md 規則 3e、scripts.md 同 commit 更新。

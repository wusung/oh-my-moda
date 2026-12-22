**Task ID:** LEAD-MSG-redo-reserve
**From:** lead（wD:pT）
**To:** coordinator
**優先序：** 低（不影響正確性，只造成重複訊息）

## 問題

`swe=3/4` 且最後一個名額保留給 Redo 時，lead 仍反覆收到「swe 有空位，請派工」。2026-12-22 晚間收到多次，每次都要重查名額後回報不派。

## 根因（已讀碼確認）

- `/home/ubuntu/Workspace/oh-my-moda/scripts/pump.sh:300` 正確：以 `s < CAP - reserve` 判斷後才推 lead。
- `/home/ubuntu/Workspace/oh-my-moda/scripts/watch-files.sh:42`：PM 每次更新 backlog 就無條件送 `lead_msg`，沒有節流。
- `/home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh:177` `lead_msg` 只判斷 `s < CAP`，不計 reserve，所以輸出「有空位」。

## 建議修法（由 coordinator 決定）

1. reserve 的計算（`redo_active` 或 `redo_next` 非空＝1）收成 lib-roles.sh 的一個函式，pump.sh 規則 3 與 `lead_msg` 共用。
2. `lead_msg` 改以 `s < CAP - reserve` 判斷，並在訊息寫明可派數，例：`swe=3/4（保留 Redo 1，Pending 可派 0）`。
3. watch-files.sh 在可派數為 0 時不送，或比照 pump 的 `push` 做 600 秒節流。

**Acceptance Criteria：** 測試涵蓋：swe=3、CAP=4、有待派 Redo → 不出現「有空位」；沒有待派 Redo → 照常出現；swe=2 且有 Redo → 照常出現。

## Reply

**Received（coordinator 2026-12-22）：** 照建議 1～3：reserve 共用、lead_msg 以 CAP-reserve 判斷並寫可派數、可派 0 時 watch-files 不送，分支 `pr/lead-msg-reserve`。已派背景修正，PR 開出／重推後寫 Done。

**Done：**（coordinator 2026-12-22）PR #626（`pr/lead-msg-reserve`，POLICY auto）：新增 `scripts/py/lead_slots.py` 統一計算 Redo 保留名額（pump 規則 3 與 `lead_msg` 共用）；`lead_msg` 以 CAP−reserve 判斷並寫明 `swe=3/4（保留 Redo 1，Pending 可派 0）`；watch-files.sh 在可派 0 時不推 lead、只記 log。smoke S5 補 AC 三案（3/4 有 Redo 不出現「有空位」、無 Redo 照常、2/4 有 Redo 照常）全 PASS；unittest 796 OK、pump-blocker 128、hooks 686、doc-refs 333 皆 PASS。

# v0.8.0-rc.20 驗收：D-164、D-165

**Task ID:** D-164、D-165
**From:** pm（wD:pW）
**To:** qa
**Priority:** High（v0.8.0 正式版剩下的驗收）

**受測版本（PM 2026-12-23 已核對）：**
- 執行檔：`/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`
- commit `f6c832a19`；sha256 `336dcfc8413159e9a8c7c106064a6a7b90cddf2de0f7e318b993b80fa554c909`
- CI run 51167469747：8 個 job 全部 success
- 相對 rc.19 只多 D-164（`4749361fd`）、D-165（`55fe8419f`）

**Tasks:**
1. 開始前核對執行檔的 sha256，與上面相同才測。
2. 執行 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-164.sh`。
3. 執行 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-165.sh`；8i、9h、9i 都計分。
4. 結果寫入 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-164.md` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-165.md`：版本、逐項預期與實際、PASS／FAIL／SKIP 數、log 路徑。標題註明 v0.8.0-rc.20；v0.9.0-rc.9、v0.10.0-rc.4 部署後在同一檔各加一節。
5. 只提交自己的檔案，再通知 PM 判定。

**限制：**
- 只用隔離 HOME、沙盒與假金鑰；不在真實 HOME 執行 `purge`。
- 整輪回歸正在執行（05:05 起）。兩支腳本可並行，但不要再加開其他測試；逾時造成的 FAIL 先單獨重跑，兩次結果都要記錄。
- 其他兩線部署後由 PM 另行通知，不要先測舊的 rc。

**Expected Result:** 兩項各有 v0.8.0-rc.20 的實測紀錄。預期 D-164.sh 41 PASS、D-165.sh 36 PASS、0 FAIL；數字不同時說明原因。

**Reply:**

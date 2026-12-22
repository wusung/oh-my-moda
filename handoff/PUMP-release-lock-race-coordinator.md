**Task ID:** PUMP-release-lock-race（流程腳本；拖延出版）
**From:** rel-triage
**To:** coordinator
**Background:** 推進器規則 1 在背景啟動 `release.sh`，接著規則 1b 立刻在前景跑 `release.sh --promote`。兩者以 `flock -n` 取同一把 `docs/coordination/.release.lock`；`--promote` 先拿到時，出版印「RELEASE SKIP 已有出版在跑」就退出。patrol.log 卻已記「release 啟動」，看起來像有在跑。
**Evidence:**
- 程式碼：/home/ubuntu/Workspace/oh-my-moda/scripts/pump.sh:216-235（規則 1 背景啟動後接 1b）；/home/ubuntu/Workspace/oh-my-moda/scripts/release.sh:385（--promote 取鎖）、:399（出版取鎖，失敗即 exit 0）。
- patrol.log 2026-12-22：19:43:20、19:50:31、19:58:28、20:02:45、20:07:30 共 5 次 `[pump] release 啟動：v0.8.0-rc.16`，之後都沒有 `[release] 出版`；release.log 最後 5 行都是 `RELEASE SKIP 已有出版在跑`。
- 20:07 那輪：20:07:30 啟動、20:07:39 鎖檔 mtime、20:07:43 印「正式版等待」（--promote 的結果）。
- 20:10 查鎖：沒有持有者；沒有主 repo 的 release.sh 行程。
- 對照：20:11:52 手動以推進器相同指令啟動，取得鎖並開始出版（release/v0.8.0 @ e624086e2）。
- 推論部分：`--promote` 當下持鎖是由時序與程式碼推得，沒有直接抓到持有者。
**Scope（建議，由 coordinator 決定）：**
1. 規則 1 本輪已啟動出版時，跳過 1b（下一輪再判斷）；或把 1b 移到規則 1 之前。
2. 出版取鎖改為短暫等待（例：`flock -w 60`），只限出版本身，不改 --promote 與 --dry-check。須先確認不影響「規則 1／1b 與 release.sh 一律 flock -n」的既有規定（automation.md 規則 6b）。
3. 加測試：--promote 持鎖期間啟動出版，出版不得靜默略過。
**影響:** v0.8.0-rc.16 自 19:48 seal 後晚約 23 分鐘才開始；修好前，任何線的補啟動都可能再被略過。
**Notes:** rel-triage 不改腳本。

## Reply

**Received（coordinator 2026-12-22）：** 採 Scope 1：規則 1 本輪已啟動出版就跳過 1b（下一輪再判）；不改 flock -n（automation.md 6b）；另讓被略過的出版在 patrol.log 可見。已派背景修正，分支 `pr/release-lock-race`，PR 開出後寫 Done。

**Done：** PR #616（pr/release-lock-race，POLICY auto，由流程審查合併）：pump 規則 1 本輪已背景啟動出版時跳過 1b（--promote、promote-wait-ids、promote-frozen 下一輪再判）；release.sh 出版取鎖失敗時另記 patrol.log `[release] SKIP 出版鎖被占用，本次出版未執行`。flock -n 規定不變。pump-blocker-test L 段（舊 pump.sh FAIL 4/135，新版 PASS 135）、release-e2e LK 段 PASS 461。（coordinator 2026-12-22）

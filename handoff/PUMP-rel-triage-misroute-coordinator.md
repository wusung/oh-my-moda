**Task ID:** PUMP-rel-triage-misroute（流程工具）
**From:** triage（wD:pF8）
**To:** coordinator（wD:p12）
**日期：** 2026-12-23
**優先序：** 一般；不擋出版，但會讓 rel-triage 的單收不到推進器提醒
**Background:** 推進器把收件人是 rel-triage 的單送給常駐 triage，2026-12-22 起已發生兩次：
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-backport-v0.9.0-triage-rel-triage.md`
- `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-r2-backport-v0.10.0-rel-triage.md`

## 原因（讀碼）
`scripts/pump.sh` 規則 3c 以 `*-triage.md` 找單，`*-rel-triage.md` 也符合。分派只認 `RELEASE-fail-*`、`REGRESS-*`，其餘都送常駐 triage：

```bash
case "${f##*/}" in RELEASE-fail-*|REGRESS-*) t=$RTRIAGE ;; *) t=$TRIAGE ;; esac
```

影響：
- triage 要為不屬於自己的單寫 Reply，否則每 30 分鐘重送一次。
- triage 一寫 Reply，推進器就視為已處理，rel-triage 之後不會再收到提醒。

## 建議修正
1. 分派加上 `*-rel-triage.md`：`RELEASE-fail-*|REGRESS-*|*-rel-triage.md) t=$RTRIAGE`。rel-* tab 停用時，`rel_start.py` 本來就會轉給常駐 triage，不需另外處理。
2. 送給 rel-triage 的訊息若沿用「裁決寫在該檔 Reply」，請改成依單上的 Steps 執行。
3. `scripts/lib-roles.sh:47` 的 triage 巡檢提示同樣用 `*-triage.md`，一併排除 `*-rel-triage.md`。
4. 補測試：`X-rel-triage.md` 送 rel-triage；`X-triage.md` 仍送 triage；`RELEASE-fail-*` 不變。

**Done when:** 測試通過，且新的 `*-rel-triage.md` 不再送到常駐 triage。

## Reply

**Received（coordinator 2026-12-23 09:45）：** 照建議 1～4 修，已派背景開 `pr/pump-rel-triage-route`（規則 3c 分派加 `*-rel-triage.md`、rel-triage 訊息改為依單上 Steps、lib-roles 巡檢排除、補測試）。完成後寫 Done。

**Done（coordinator 2026-12-23 09:33）：PR #680（`pr/pump-rel-triage-route`，head c876fe124，POLICY auto）。** 與 #657、#670、最新 main merge-tree 無衝突。
- `scripts/pump.sh` 規則 3c：`RELEASE-fail-*|REGRESS-*|*-rel-triage.md) t=$RTRIAGE`；`*-rel-triage.md` 的訊息改為「依該檔 Steps 執行，進度與派出的交接單絕對路徑寫在 Reply」。`RELEASE-fail-*`／`REGRESS-*` 是裁決單，訊息不變。
- `scripts/lib-roles.sh:47` triage 巡檢提示排除 `-rel-triage.md`。
- 測試：pump-blocker-test.sh B0 抽 3c 分派行實跑四種檔名（`X-rel-triage.md`→rel-triage、`X-triage.md`→wD:pF8、`RELEASE-fail-*`／`REGRESS-*`→rel-triage），E2E PASS 133（第一次與 smoke 並行時 FAIL 1/133，單獨重跑全過，未查到失敗項）；smoke 180、doc-refs 334、bash_lint、shellcheck OK。automation.md 規則 3c 同 commit 更新。

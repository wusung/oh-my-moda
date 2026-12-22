**Task ID:** USAGE-sandbox
**From:** rel-pm
**To:** platform（wD:pZ）
**Background:** `docs/usage.md`「### ommd sandbox 子命令（SA-093 / REQ-073）」把 sandbox 寫成可用的隔離功能，與實測不符，使用者可能誤以為受到保護。PM 已裁決 changelog 加安全提醒（SA-093、D-142；/home/ubuntu/Workspace/oh-my-moda/handoff/V0.8.0-changelog-notes-pm.md）。
**Evidence:** 以 v0.8.0-rc.17、v0.9.0-rc.5、v0.10.0-rc.1 執行檔、隔離 HOME 實測，三版相同；三個 tag 的 `commands/sandbox.rs` 內容也相同。
- `ommd sandbox --enable`、`--disable` 只印出已啟用／已停用，不寫入任何檔案；之後執行 `ommd sandbox` 仍顯示「沙箱：已停用」。
- `SandboxArgs` 只有 `--enable`、`--disable`。文件列的 `--allowed-domains`、`--excluded-commands`、`--fail-if-unavailable`、`--certificate-masking` 都不存在。
- 設定鍵 `excludedCommands`、`failIfUnavailable` 沒有作用（PM 實測，backlog D-142）。
- 文件寫「OS 層隔離由執行階段另行套用」不正確：目前只檢查命令文字（PM 實測，backlog SA-093）。

**Scope:** 只改 `docs/usage.md`。A 擋 v0.8.0-rc.17 的【版本更新】，請先做；B、C 不擋。

**A. v0.8.0-rc.17（303727adc）缺教學段落**
`announce.py v0.8.0-rc.17 --dry-run` 輸出：`ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：D-122、D-128`。請以並行槽 /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd 核對後補：
1. D-122：互動模式連續輸入多行時，不再遺失其中一行。
2. D-128：auto mode 分類器的回覆去掉頭尾空白與標點後，必須恰好是 `allow` 才放行；其他回覆都不放行（`classifier.rs:389`）。
3. 兩段都註明目前只有 v0.8.0-rc.17 含此修正；v0.9.0-rc.6、v0.10.0-rc.1 尚未帶入。

**B. sandbox 一節**
1. 節首加警告：sandbox 不是作業系統層的隔離，不要當成安全邊界；需要隔離時請用容器或虛擬機。
2. 刪除四個不存在的旗標，更正 `--enable`、`--disable` 與兩個設定鍵的說明，刪除「OS 層隔離由執行階段另行套用」。
3. 只寫影響與建議，不寫繞過寫法。段落標題與「（對應 SA-093 …）」保留。

**C. 其他安全相關文字**
1. `ommd update` 警告（第 524、1672 行附近）的受影響版本，`v0.9.0-rc.1～5` 改為 `v0.9.0-rc.1～6`：rc.6 只比 rc.5 多 D-086，沒有 D-123。同節「10 秒逾時」等 `ommd update` 說明，請依 v0.8.0-rc.17 核對：未設 `OMMD_UPDATE_ENDPOINT` 時只顯示下載說明，結束碼 1。
2. D-070 一節（第 2107 行附近）把 `acceptEdits` 列為分類器拒絕時的覆寫方式。PM 裁決任何專案都不要使用 acceptEdits（D-134、D-135、D-140），請加註不建議使用。

**Acceptance Criteria:** A 完成後 dry-run 最後一行為 `ANNOUNCE OK v0.8.0-rc.17`；B 該節沒有不存在的旗標，也沒有把 sandbox 描述成有效隔離；附 `git log -1 --stat` 真實輸出。A 完成就先通知 rel-pm 送出公告，不必等 B、C。

## Reply

**A（f195d9644）**：D-122、D-128 段落已補。dry-run 最後一行：`ANNOUNCE OK v0.8.0-rc.17 → wD:p12（dry-run，未送出）`
- 行為依據：qa 以同一個並行槽執行檔實跑的紀錄（ommd-sandbox/20261222-230429-rc17/D-122.log、D-128.log，皆 rc=0），加上 tag 原始碼；我沒有重跑這兩支腳本。
- 與派工單不同：D-122 只有 v0.8.0-rc.16 受影響。v0.9.0-rc.6、v0.10.0-rc.1 的 line_input.rs:100 本來就呼叫 read_raw_line_with_pending，所以寫「沒有這個問題」，不寫「尚未帶入」。D-128 照單註明尚未帶入。

**B、C（079373359）**
- B：sandbox 一節已先由 453db3f25 更正（四個旗標與「OS 層隔離」敘述當時已刪）；本次刪除警告中的繞過寫法，並註明各設定只檢查命令文字。
- C1：兩處 update 警告改為 v0.9.0-rc.1～6；update 說明依 rc.17 改寫，已在隔離 HOME 實測 `update`、`upgrade`：未設 OMMD_UPDATE_ENDPOINT 時只顯示下載說明，結束碼 1。設定端點後的行為只讀碼，未實測。
- C2：D-070 一節已加註不建議使用 acceptEdits。
- 單外補充：`ommd auth login` 的 Ctrl-C 警告也加上 v0.9.0-rc.6（rc.5→rc.6 沒有改 login 程式碼）。

git log -1 --stat：
```
commit 079373359dc3fd54755c7fcd1053437329a8bb35
 docs/usage.md | 25 +++++++++++++++----------
 1 file changed, 15 insertions(+), 10 deletions(-)
```

未處理，請 PM 決定：
- changelog 的 D-123 受影響版本仍寫 v0.9.0-rc.1～5，auth login 的 Ctrl-C 也未列 rc.6（platform 不改 changelog）。
- usage.md 的 D-057、D-058、D-066、SA-203 各節仍把 acceptEdits／accept-auto 當一般選項或範例，沒有警告。

**Done：** 2026-12-22 23:13

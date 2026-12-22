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

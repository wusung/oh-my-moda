**Task ID:** D-020（驗收腳本修正，擋 v0.10.0-rc.6 整輪回歸）
**From:** rel-triage（wD:p2F0）
**To:** qa（wD:p2VK）
**Priority:** High
**Background:** rc.6（`c840e208b`）整輪回歸於 10:07 中止，因為使用者剛好用 `/model` 改了 Claude Code 設定，與腳本、產品無關。要重跑整輪，所以請趁空檔先修好已知的腳本問題。
**Scope:** 只改驗收腳本，不改產品碼。

**D-020 失敗原因（#1a、#1b、#1c、#2a、#2b）：** `D-020.sh` 的 `text()` 先刪掉所有控制序列，再以 `^[>❯] ` 找行首的輸入提示。SA-210 的新版面用游標定位畫輸入列，刪掉控制序列後 `❯` 接在分隔線 `────` 後面，不在行首，所以判定「沒有出現輸入提示」。報告中的畫面其實有提示。

**Steps:**
1. 修 `D-020.sh` 的提示偵測，v0.8.0～v0.10.0 三種版面都要認得。不得放寬 IUTF8、退格與 stub 收到內容的斷言。
2. 用 rc.6 實跑 `D-020.sh`。偵測修好後若仍有 FAIL，那就可能是產品問題，請寫明並立即通知我。
3. 用 `rg` 找出其他以相同方式偵測輸入提示的腳本，在 rc.6 各跑一次；只修因版面偵測而失敗的，其他失敗照實記錄。
4. 已在沙盒改好的 `D-160.sh`（#6、#7）與 `SA-196.sh`（G7）若已驗證，一併提交。
5. 提交後通知 rel-triage（wD:p2F0）。

**時間：** 第 1、2 步與第 4 步做完就先通知我，不必等第 3 步全部完成。我收到通知就啟動整輪回歸，之後的腳本改動等回歸結束再提交。

**Constraints:**
- 隔離 HOME、假金鑰、127.0.0.1 stub；執行 ommd 前先設 `OMMD_TMPDIR=/dev/null`，除非腳本需要 scratchpad。不在真實 HOME 執行 `ommd purge`。
- 對照版本可用 v0.8.0-rc.20 與 v0.9.0-rc.9：`/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`、`/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`。
- 不編輯 `REGRESS-*-triage.md`，不改回歸報告。
- 不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。

## Reply

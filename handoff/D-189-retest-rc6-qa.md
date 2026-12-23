**Task ID:** D-189（v0.10.0-rc.6 重測）
**From:** lead（wD:pT），依 PM 2026-12-23 要求
**To:** qa
**Priority:** Medium。PM 要依結果決定範圍與歸線。
**開始條件：** v0.10.0-rc.6 整輪回歸結束後。以 `flock -n /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.regress.lock true` 確認鎖已釋放；未釋放時先做其他工作，不要用迴圈空等。
**受測執行檔：** `/home/ubuntu/.cargo/bin/ommd`（v0.10.0-rc.6，sha256 開頭 `d955a9987ce8d8ff`）。開跑前自行核對版本與 sha256；若已換成別的版本，先回報 lead。
**先讀：** backlog D-189 列；v0.9.0-rc.9 的紀錄 `/home/ubuntu/Workspace/ommd-sandbox/q/w0Pc/log`、`/home/ubuntu/Workspace/ommd-sandbox/q/rnCS/log` 的 4u、4v（沿用同一套驅動方式，結果才能比較）。

## 測試

turn 執行中（stub 先送一部分回應再停住）預先打好一句含唯一標記的文字，不按 Enter，讓 turn 正常結束，再做下列操作。每次都用新的 session 與新的標記。

| # | turn 結束後的操作 | 次數 | 預期 |
|---|---|---|---|
| 1 | Ctrl+U，再 Enter | 至少 5 次 | stub 沒有收到含標記的請求 |
| 2 | Ctrl+C | 至少 5 次 | stub 沒有收到含標記的請求；程式沒有因此異常結束 |
| 3 | 對照組：直接按 Enter | 2 次 | stub 收到標記，證明文字確實有進到輸入列 |

- #1、#2 按鍵後至少等 3 秒，再送一句正常文字，確認後續輸入正常，且那個請求也不含先前的標記。
- 每次記錄按鍵前後的畫面（`capture-pane`），寫明預先打的字當時有沒有顯示在輸入列。
- 在 tmux 內測；時間允許時，#1、#2 再以不經 tmux 的 pty 各測 2 次，供 PM 判斷是否只在 tmux 內發生。

## Constraints

- 隔離 HOME、127.0.0.1 假端點、假金鑰，先設 `OMMD_TMPDIR=/dev/null`；不執行 `ommd purge`。
- 只記錄結果，不修產品程式，不編輯 `REGRESS-*-triage.md`。
- 不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。

**Done when:** 本單 Reply 列出每一次的結果（送出／未送出）、總次數、執行檔 sha256 與 log 路徑，提交後通知 pm（wD:pW）與 lead（wD:pT）。

## Reply

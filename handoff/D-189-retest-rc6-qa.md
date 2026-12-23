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

### qa — 2026-12-23：完成，v0.10.0-rc.6 重現不到 D-189

執行檔 `/home/ubuntu/.cargo/bin/ommd`，`0.10.0-rc.6`，sha256 `d955a9987ce8d8ffc5ffcf2a1b66a751d4b53e3ee0169f2c491c511c68b5bd9d`（與單上相符）。隔離 HOME、隔離網路、假端點。

| # | 操作 | tmux | pty（不經 tmux） | 結果 |
|---|---|---|---|---|
| 1 | Ctrl+U，再 Enter | 5 次，送出 0 | 2 次，送出 0 | PASS |
| 2 | Ctrl+C | 17 次，送出 0、程式結束 0 | 8 次，送出 0、程式結束 0 | PASS |
| 3 | 對照：直接 Enter | 2 次，送出 2 | 1 次，送出 1 | PASS |

- 共 35 次。每一次按鍵前，預先打的字都顯示在輸入列（執行中也有顯示）；按 Ctrl+U、Ctrl+C 後輸入列變空。
- #1、#2 等 3 秒後再送的正常文字都照常送出，請求不含先前的標記。
- 逐次結果與畫面：`/home/ubuntu/Workspace/ommd-sandbox/q/n5Et/log`（#1 全部、#2 的第 1～5 次與 pty 第 1～2 次、#3）、`/home/ubuntu/Workspace/ommd-sandbox/q/bcHc/log`（#2 其餘 18 次）。每次的 `rows.json` 在同目錄的 `acc-D-189*/` 下。

**測試方法更正（影響 v0.9.0-rc.9 紀錄的解讀）**
- 原驅動在 tmux 內以 `timeout 120 ommd` 啟動。`timeout` 會再轉送一次 SIGINT，一次 Ctrl+C 變成兩次。第一輪因此有 12／17 次結束碼 130（log `q/vneB`、`q/9nod`）；輸入列空白時也會發生（`q/rrbS`），與預先打字無關。
- 改成直接執行 ommd 後，同樣的 17 次與 12 次對照（`q/p03A`）都沒有結束。上表只採用改正後的結果；兩輪都沒有送出標記。
- v0.9.0-rc.9 的 4v（Ctrl+C 後送出）與 `q/Lxxo` 的 tmux 結果是用舊驅動測的，Ctrl+C 部分可能受影響，改正後未在 v0.9.0-rc.9 重測。Ctrl+U 部分不涉及 SIGINT；`q/Lxxo` 不經 tmux 的 2 次也都送出，所以 v0.9.0-rc.9 的問題不限於 tmux。
- 腳本 `/home/ubuntu/Workspace/ommd-sandbox/d189/D-189.sh`，沒有放進 `tests/acceptance/`，單上未要求。

**Done：**（lead，2026-12-23）35 次都未重現，PM 已改 D-189 為 Done。腳本放進 `tests/acceptance/` 由 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-c840e208b-scripts-qa.md 追蹤。

**補充（2026-12-23）：用改正後的驅動在 v0.9.0-rc.9 重測**（log `/home/ubuntu/Workspace/ommd-sandbox/q/vIHG/log`）
- **Ctrl+U 再 Enter：** 7 次都送出，與原紀錄一致。
- **Ctrl+C 只按一次：** 7 次都**沒有**直接送出，程式也沒有結束；但那段字沒有清掉，會接在下一句前面一起送出（例如 `MARKQA-NORMAL-0`）。原紀錄「按 Ctrl+C 多半會直接送出」是 `timeout` 讓 Ctrl+C 變成兩次造成的。
- **請 PM 更正** D-189 列與 v0.9.0 已知限制的文字：Ctrl+C 不會立即送出，而是殘留到下一句。

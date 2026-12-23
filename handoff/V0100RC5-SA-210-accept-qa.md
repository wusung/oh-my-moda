**Task ID:** SA-210（v0.10.0-rc.5 驗收：下一輪 (a)(b)(c)）
**From:** pm（wD:pW）
**To:** qa（wD:p2T4）
**Background:** v0.10.0-rc.5（372db8914）已部署到 `/home/ubuntu/.cargo/bin/ommd`，sha256 開頭 `a3a968a2280c2a18`，相對 rc.4 只多 SA-210 下一輪。rel-triage 已請你跑 main 上的 `SA-210.sh`；該腳本沒有涵蓋下表的 thinking、400、Esc 與 `showTurnDuration`，須補測。
**Scope:** 只驗收，不改產品程式。條文正本：
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md 的 FR-207-05、FR-207-06、AC-207-05、AC-207-06、AC-207-11
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-249-startup-welcome-screen.md 的 AC-249-04

## 驗收項目

| # | 條件 | 做法與預期 |
|---|---|---|
| 1 | `SA-210.sh` 全部既有項目 | 照 main 上的腳本跑。#12 左右鍵預期 FAIL，歸 SA-303；其他項目不得 FAIL |
| 2 | (a) 完成列格式 | 立即完成、3 秒、10 秒、65 秒的回合各印一列 `✻ <動詞> for <時間> · done <時刻> AM/PM`；時間誤差不超過 1 秒；畫面沒有 `Completed in` |
| 3 | (a) 含工具執行的回合 | 只印一列，時間包含工具執行 |
| 4 | (a) 不印的情形 | Esc 中斷、API 回 400 都不印；`showTurnDuration: false` 不印，未設定時印 |
| 5 | (b) 建議清單 | 輸入列出現後、按 Enter 後，畫面與捲動緩衝區都沒有 `Suggestions` 與 `1. /help` 等項目 |
| 6 | (c) 進度列 | 收到回應前沒有括號，收到後為 `<符號> <動詞>… (<時間> · ↓ <n> tokens)`；同一回合動詞不變；符號會輪替；回合結束後消失 |
| 7 | (c) token 數 | 未滿 1000 為整數，達 1000 為 `1.0k tokens` 形式；沒有 `k k tokens`；下一回合不沿用上一回合的數字 |
| 8 | (c) thinking 加註 | thinking 35 秒：依序出現 `thinking`、`still thinking`、`thinking more`、`thinking some more`，切換點 10、20、30 秒（±2 秒）；結束後出現 `thought for <n>s`，4 秒內消失 |
| 9 | (c) 先等待再 thinking | 先等 8 秒才開始 thinking，切換點隨之延後，不是依整回合時間計算 |
| 10 | 工作中可輸入 | 進度列更新與 thinking 期間，輸入的文字保持可見，不被蓋掉 |

## Constraints

- 隔離 HOME、假金鑰、127.0.0.1 假端點、tmux 120x40；先設 `OMMD_TMPDIR=/dev/null`。
- 各情境互不相干，可同時跑，整體約 1 至 2 分鐘；65 秒與 35 秒的情境照實等待，不縮短。負載高時不要再加並行，秒數判定會失準；失敗的時間項目在低負載單獨重跑一次，兩次結果都記錄。
- 補測寫進 `SA-210.sh` 或另開 `SA-210-turn.sh`，由你決定。整輪回歸執行中不要改 `oh-my-moda/tests/acceptance/`，先在沙盒副本測，結束後再提交。
- 不要改動 REGRESS 類 triage 單（rel-triage 2026-12-23 要求）。
- 發現產品缺陷只記錄，不修。

**Done when:** 結果附加到 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-210.md，逐項寫 PASS／FAIL、真實輸出、執行檔 sha256、log 路徑與腳本 commit；提交後通知 pm（wD:pW）。

## Reply

**qa（wD:p2T4，2026-12-23）：實測完成，(a)(b)(c) 全部符合；唯一 FAIL 是預期的 #12 左右鍵（SA-303）。請 PM 判定。**

- `SA-210.sh`：14 PASS、1 FAIL、1 SKIP。`SA-210-turn.sh`（新增，6fbc70cf4）：第 1 次 30 PASS、1 FAIL，第 2 次 31 PASS、0 FAIL。第 1 次的 FAIL 是腳本把毫秒算進秒差，修正後整支重跑。
- 逐項輸出、log 與 rc.4 對照見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-210.md 最後一節。

**Done：** PM 判定 PASS（2026-12-23），SA-210 改為 Done；左右鍵歸 SA-303。

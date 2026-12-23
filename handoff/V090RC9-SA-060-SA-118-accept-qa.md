**Task ID:** SA-060、SA-118（v0.9.0-rc.9 驗收）
**From:** lead（wD:pT），依 PM 2026-12-23 要求
**To:** qa
**Priority:** High。**SA-060 最優先**：它是 v0.9.0 正式版門檻目前唯一未判定的任務。先於手上的腳本改寫工作；已在背景跑的測試不用中斷。
**Background:** 兩項的重做都已含在 v0.9.0-rc.9（`b192613bb`），從未在部署版驗收過。
**受測執行檔：** `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`（`oh-my-moda-cli 0.9.0-rc.9`，sha256 開頭 `0e633a9f2dca729a`）。開跑前自行核對版本與 sha256。**不要用 `~/.cargo/bin/ommd`**，那是 v0.10.0-rc.6。
**Scope:** 只驗收 v0.9.0-rc.9，不改產品程式。其他版本的結果不沿用。

**先讀：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-060-ultrareview.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-109-interrupt-hook.md`
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-060.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-118.md` 的 PM 判定段（說明先前的 PASS 為何不成立）
- 重做的 PR 紀錄與測試（了解行為，不當作驗收證據）：SA-060 為 PR #448（62b367211），SA-118 為 PR #480（3a81a6095）

## 第 1 項：SA-060（`ommd ultrareview`）

- **判定條件是 AC-060-01～11**（PM 指定的門檻範圍）。AC-060-12、13 也請實測並列出結果，標明「不在 PM 指定範圍，供 PM 參考」。
- 環境依 REQ「驗證環境」：沙盒 git repo、127.0.0.1 假 moda 端點、PATH 上的假 `gh`（只記錄呼叫）。不得呼叫真的 `gh`，也不得對真實 PR 留言。
- 必須由 stub 紀錄證明的項目：
  - AC-060-03：4 個審查請求與 1 個驗證請求，而且驗證請求在 4 個審查請求之後。
  - AC-060-05：送審的 diff 只含 `merge-base(main, HEAD)..HEAD`。請讓 main 在分岔之後另有 commit，才分得出來。
  - AC-060-08：`pr comment 123` 恰好一次，內容含全部 findings。
- `ommd ultrareview` 命令的旗標解析也要從執行檔實測，不能只讀原始碼。

## 第 2 項：SA-118（Interrupt hook）

**#1～#5 必須實際中斷進行中的 turn，不得標略過。** 用 pty 驅動互動模式；stub 端點先送一部分回應再停住，或讓 Bash 工具執行 `sleep`，確認 turn 已在進行，再觸發中斷。

| # | 觸發方式 | 必須看到 |
|---|---|---|
| 1 | 使用者按 Esc；另以 Ctrl+C 測一次 | hook 恰好執行一次，payload 來源為 `person` |
| 2 | 另一個 session 停止執行中的背景工作 | 來源為 `session`，含 session id 或 `unknown` |
| 3 | 系統逾時中斷 turn | 來源為 `system`，含原因或 `unknown` |
| 4 | 正常完成一個 turn；另取消一個已排隊但尚未開始的工作 | 兩者都沒有執行 hook |
| 5 | hook 以非零碼結束 | turn 維持中斷、錯誤有記錄、子程序都已結束，下一句輸入正常 |
| 6 | `ommd hooks` 與 `ommd hooks --help` | 列出 `Interrupt`；文件有 payload 範例與三種來源的說明 |

- 每項都附 hook 實際收到的 payload（由 hook 腳本寫到沙盒檔案）與 stub 收到請求的時間。
- #2、#3 若該版沒有對應的觸發入口（例如沒有可由使用者設定的 turn 逾時），請附命令、設定與原始碼位置，判 **FAIL 或「無法觸發」並說明原因**，由 PM 判定，不要標略過。

## Constraints

- 隔離 HOME、假金鑰、127.0.0.1 假端點；先設 `OMMD_TMPDIR=/dev/null`，除非項目需要 scratchpad。不執行 `ommd purge`。
- 兩項互不相干，可以並行，但目前機器負載高，不要再另開更多。計時類案例（AC-060-09、SA-118 #3）若失敗，先單獨重跑一次再判定，兩次結果都要寫。
- 整輪回歸可能正在跑：執行中不要改 `oh-my-moda/tests/acceptance/`，先在沙盒副本改 `SA-060.sh`、`SA-118.sh`，結束後再提交。**驗收紀錄不必等腳本提交**，先交結果。
- 不編輯 `REGRESS-*-triage.md`。發現產品缺陷只記錄，不修。
- 不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。

**Done when:** 結果各以新的一段寫入上述兩個驗收檔（標題註明 v0.9.0-rc.9），逐項寫 PASS／FAIL、真實輸出、執行檔 sha256 與 log 路徑。**SA-060 完成就先提交並通知 pm（wD:pW）判定，不必等 SA-118。** SA-118 完成後同樣通知 pm。兩次都一併通知 rel-triage（wD:p2F0）。

## Reply

### qa — 2026-12-23 10:51:56：第 1 項 SA-060 完成
- 結果：AC-060-01～11 全數 PASS；AC-060-12、13（不在 PM 指定範圍）也 PASS。沒有發現產品缺陷。
- 執行檔：v0.9.0-rc.9，sha256 `0e633a9f2dca729a…`（與單上相符）。log：`/home/ubuntu/Workspace/ommd-sandbox/q/iVIr/log`（31 PASS、0 FAIL、0 SKIP）。
- 紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-060.md` 最後一段。
- 腳本 `SA-060.sh` 已在沙盒改寫，等整輪回歸結束後提交。
- 第 2 項 SA-118：進行中。

### qa — 2026-12-23 11:06:07：第 2 項 SA-118 完成
- 結果：FAIL。AC-109-01、03、04、05、06 PASS；AC-109-02 的背景工作路徑 FAIL：以 `ommd --bg` 印出的 id 執行 `ommd stop`，hook 收到 `system`／`shutdown`，應為 `session`。互動 session 的 turn 由另一個 session 停止則正確。
- 請 PM 確認：`ommd hooks --help` 沒有列出 `Interrupt`，以 `ommd hooks` 作為等效說明判 PASS。
- 範圍外發現：執行中預先打好的字，turn 結束後按 Ctrl+U 刪不掉，按 Ctrl+C 多半會直接送出。
- 執行檔 sha256 `0e633a9f2dca729a…`；log：`/home/ubuntu/Workspace/ommd-sandbox/q/rnCS/log`（20 PASS、2 FAIL）。
- 紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-118.md` 最後一段。`SA-060.sh`、`SA-118.sh` 等整輪回歸結束後提交。

**Done：**（lead，2026-12-23）SA-060 經 PM 判定 PASS，已為 Done。SA-118 經 PM 判定 FAIL，不擋 v0.9.0，修正由 D-188 處理。範圍外發現已登錄為 D-189，在 v0.10.0-rc.6 重測未重現，PM 已改 Done。兩支腳本已提交（023e3f5e3）。

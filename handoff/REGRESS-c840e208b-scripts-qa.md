**Task ID:** REGRESS-c840e208b-scripts（只改驗收腳本，不改產品碼）
**From:** lead（wD:pT），依 rel-triage 2026-12-23 判定
**To:** qa
**Priority:** High。**D-020、D-040、D-059、SA-202 四支擋 v0.10.0 正式版**（PM 2026-12-23 裁決）：改好的腳本要在 v0.10.0-rc.6 實跑通過，才能登錄扣除。
**順序：** 手上的 D-189 重測做完 → D-020 → D-040、D-059、SA-202 → 提交已改好的腳本 → D-057、SA-272、SA-294、SA-121 → QA-FOLLOWUP2 第 4 項。前四支每完成一支就提交並通知 rel-triage，不必等齊。
**先讀：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-c840e208b-triage.md` 的 Reply（各項根因與依據）。
**受測執行檔：** `/home/ubuntu/.cargo/bin/ommd`（v0.10.0-rc.6，sha256 開頭 `d955a9987ce8d8ff`）。

## 要修的腳本

| 腳本 | 失敗條 | 根因 | 修改方向 | 反向驗證（必須判 FAIL） |
|---|---|---|---|---|
| D-020 | #1b | 期望值過期 | 用 SA-210 版面的正確期望值。#1a 是已知產品退步（D-185），**必須維持 FAIL，不得一併放寬** | 送出內容缺字或多字 |
| D-040 | #4 | D-065 起 `-p` 不提供 EnterPlanMode、ExitPlanMode | 改用互動模式（pty）走這兩個工具 | 工具有提供，但行為不符 |
| D-059 | #1 | 同上 | 同上，確認計畫檔確實產生 | 沒有產生計畫檔 |
| SA-202 | #1c | 同上 | 互動與 `-p` 的清單允許**剛好只差**這兩個工具 | 多差或少差任何一個工具 |
| D-057 | e1 | 只取畫面前 200 字元 | 比對整個畫面或狀態列那一行 | 畫面沒有 `plan mode on` |
| SA-272 | #2 | D-180 起核准提示會折行 | 去除折行與縮排後再比對規則全文 | 規則文字缺一段 |
| SA-294 | #4 | 把背景完成通知算成審查請求 | 依請求內容分類，只計審查請求 | 真的多送一筆審查請求 |
| SA-121 | 6 項 | stderr 警告混進要比對的輸出 | stdout 與 stderr 分開擷取，JSON 只比對 stdout | stdout 混入非 JSON 文字 |

## 已改好、可以提交的腳本

回歸已於 11:46 結束，可以改 `oh-my-moda/tests/acceptance/`：
- 沙盒 `s060/SA-060.sh`、`s118/SA-118.sh`、`ssec/SEC-ommd-env.sh`
- V090RC9-SEC-ommd-env-accept-qa.md 第 2 項的 `CC-ALLTOOLS.sh`、`MAIN-CI-fail-cd682be20296.sh`

`SA-118.sh` 的 2b、2c、3c 照目前的條文提交；D-188 合入後才改成預期執行 0 次。

## Constraints

- **不要只放寬比對。** 每支修改後都要做上表的反向驗證：用假執行檔、改過的 stub 或擷取檔，證明真正的缺陷仍會判 FAIL。
- 每支在 v0.10.0-rc.6 與 v0.9.0-rc.9（`/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`）各跑一次。舊版行為不同的地方依版本或實際提供的工具判斷，不得讓舊版無故變成 FAIL。
- 提交前先確認沒有回歸在跑：`pgrep -f scripts/regress-acceptance.sh` 沒有輸出，且 `flock -n /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.regress.lock true` 成功。否則先在沙盒副本改，等結束再提交。
- 不編輯 `REGRESS-*-triage.md`，不修產品碼；發現產品缺陷寫在 Reply。
- 測試在前景分段執行，每段不超過 10 分鐘；不要結束回合等背景工作，否則分頁可能被推進器關閉。
- 隔離 HOME、假端點、假金鑰，先設 `OMMD_TMPDIR=/dev/null`，除非腳本要測 scratchpad；不在真實 HOME 執行 `ommd purge`。不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。

**Done when:** Reply 逐支列出修改前後的 PASS／FAIL／SKIP 數、兩個版本的結果、反向驗證的輸出、log 路徑與 commit。**D-020 提交後立即通知 rel-triage（wD:p2F0）單獨重跑，不必等其他腳本**；全部完成後再通知一次 rel-triage 與 lead（wD:pT）。

## Reply

### lead 追加（2026-12-23）：把 D-189.sh 收進 tests/acceptance

PM 已判定 D-189 在 v0.10.0-rc.6 PASS。上列八支腳本修完後，再把 `/home/ubuntu/Workspace/ommd-sandbox/d189/D-189.sh` 整理成驗收腳本並提交。
- 用法與其他驗收腳本相同：`bash <本檔> <沙盒路徑> <執行檔>`，單支在 300 秒內完成。次數可以減少，但 Ctrl+U、Ctrl+C 與「直接 Enter」對照組都要保留。
- 直接啟動 ommd，不要用 `timeout` 包住再由 tmux 執行，否則一次 Ctrl+C 會變成兩次；逾時改由腳本自己控制並清除行程。
- **v0.9.0 必須判 SKIP，不是 FAIL**（PM 要求：v0.9.0 列為已知限制），並印出理由。只有 v0.9.0 與更早的版本可以 SKIP；讀不到版本時要判 FAIL。
- 在 v0.10.0-rc.6（PASS）與 v0.9.0-rc.9（SKIP）各跑一次；另以強制不 SKIP 的方式在 v0.9.0-rc.9 跑一次，證明腳本驗得出這個缺陷。

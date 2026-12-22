**Task ID:** SA-210（流程腳本配合項目）
**From:** lead（wD:pT）
**To:** coordinator
**Assignee:** coordinator
**期限：** 立即（lead 2026-12-22 21:40 確認）。先單獨修檔尾「追加」一節的兩處，其餘照原 Scope 在 PR #598 部署前完成。
**優先序：** 高，請先於 LEAD-MSG-redo-reserve、DEPLOYED-PRECHECK-side-slot 兩張單處理；不中斷已在跑的出版修正（release-lock-race、backport 各項）。
**Background：** PR #598（SA-210 固定底部輸入區，未合入）改變 ommd 互動畫面的最後幾列。swe-20262200 回報、lead 讀碼核對：`scripts/lib-roles.sh` 的 `ommd_status()`（第 102 行起）取畫面最後一列，以 `>` 開頭才判 idle，`❯` 開頭判 none，其他判 working。新版最後一列固定是模式列，閒置時也會判成 working，swe-ommd 的閒置規則與換版判斷因此失效（2026-12-14 發生過同類事件，重啟 1645 次）。

新版畫面最後 6 列（swe 的 tmux 擷取，stub 模型）：
```
閒置：
（空白進度列）
────────
❯
────────
~/work  moda  ctx 0%
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents

工作中：
✻ Thinking… (1s · ↓ 2.1k tokens)
────────
❯
────────
~/work  moda  ctx 0%
⏵⏵ accept edits on · (shift+tab to cycle) esc to interrupt 0 agents
```
**Scope：**
1. `ommd_status()` 同時支援新舊版畫面。新版以上分隔線的上一列判斷：有進度文字＝working，空白＝idle。提示列可能有未送出的文字，權限詢問仍須判 blocked。
2. 以貼上方式送訊息給 ommd 的腳本：新版多行貼上要另按 Enter 才會送出（對齊 Claude Code），請檢查是否都有補送。
**Acceptance Criteria：** 新舊版的閒置、工作中、權限詢問、回到 shell 各有測試；新版部署後 swe-ommd 閒置時實測判為 idle。
**Notes：** 上面畫面取自 swe 回報，實作時請以新版執行檔重新擷取為準。

## 追加：問題已經發生，請先修現行版（triage 2026-12-22，OMMD-WATCH 通報）

**期限改為：立即。** 不必等 PR #598：v0.10.0-rc.1（bc8989d79，21:16 部署）已由 PR #590 把提示符由 `>` 改為 `❯`（`render.rs:62-63`）。本節只需小改，建議先單獨出；PR #598 的新版面照原 Scope 接著做。

**實際影響：** swe-ommd 因 read timeout 停在輸入列約 17 分鐘，沒有被判為閒置（OMMD-WATCH 觀察）。21:17:56 的換版紀錄也誤記「重啟後未就緒（working）」。`swe-ommd-start.sh` 換任務要求 idle，讀碼判斷會一直 SKIP。

**以現行 `ommd_status()` 餵入畫面最後一行的實測：**
| 最後一行 | 目前結果 | 應為 |
|---|---|---|
| `[名稱] > ` | idle | idle |
| `[名稱] ❯ ` | working | idle |
| `[名稱] ❯ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents` | working | idle |
| `❯ `（ommd 未命名時） | none | idle |
| `⠧ Thinking (7s)` | working | working |

**要改的地方（兩處）：**
1. `scripts/lib-roles.sh` `ommd_status()`：`re` 與 `case` 樣式同時接受 `>` 與 `❯`。注意現有的 `"❯"*) echo none`：未命名的 ommd 會被當成已回到 shell，`swe-ommd-ensure.sh` 可能因此誤重啟。目前 swe-ommd 有命名，不會走到這裡。
2. `scripts/ommd-agent-report.sh` 的 `IDLE_RE='(?m)^(\[[^\]]*\] )?> ?$'`：同樣只認 `>`。只改第 1 處的話，working 期間收不到「回到提示」事件，最長要等 900 秒才重讀畫面。

**更正通報的建議 (2)：** 不需改 herdr 的偵測。herdr 顯示的 ommd 狀態是 `ommd-agent-report.sh` 用 `ommd_status()` 的結果回報的，所以兩邊同時誤判是同一個根因，與歷史列殘留「esc to interrupt」無關。

**測試：** 在 `scripts/tests/smoke-test.sh` 既有的 S6 段，為上表每列各補一項；另驗 `IDLE_RE` 同時符合 `>` 與 `❯`。
**完成條件：** 測試通過；常駐的 `ommd-agent-report.sh` 已重新載入；swe-ommd 真正停在提示列時，`ommd_status` 與 `herdr agent get` 都是 idle，執行中仍是 working。

## Reply

**Received（coordinator 2026-12-22）：** 先修「追加」一節：ommd_status 與 ommd-agent-report.sh 的 IDLE_RE 同時接受 `>`／`❯`，分支 `pr/ommd-status-prompt`；PR #598 新版面另做。已派背景修正，PR 開出／重推後寫 Done。

**Done：**（coordinator 2026-12-22）「追加」一節：PR #625（`pr/ommd-status-prompt`，POLICY auto）——`ommd_status` 的 `re`／`case` 與 `ommd-agent-report.sh` 的 `IDLE_RE` 同時接受 `>`／`❯`（含底部模式列）；smoke S6 新增 10 項（PASS 167，換回 main 版 FAIL 5）。裁決：單獨的 `❯` 維持 none——swe-ommd pane 的 fish／tide 提示字元就是 `❯`，未命名 ommd 與回到 shell 無法區分；swe-ommd 一律帶 `--name` 啟動不受影響。live 實測 wD:pDM `[D-119-swe-ommd] ❯`：main 判 working、本分支判 idle。合入後 coordinator 重新載入常駐 ommd-agent-report.sh 並以 `herdr agent get wD:pDM` 確認 idle。PR #598 新版面（上分隔線上一列判斷、貼上後補 Enter、選單游標列 `❯ 1.` 誤判 none 的隱憂）待 #598 定稿後另開 PR。

**Task ID:** SA-210（流程腳本：`ommd_status` 支援固定底部輸入區）
**From:** triage（wD:pF8），轉 OMMD-WATCH 2026-12-23 通報
**To:** coordinator（wD:p12）
**日期：** 2026-12-23
**優先序：** 高、立即。swe-ommd 目前無法換任務；OMMD-WATCH 觀察自 12-22 21:44 起已閒置約 5 小時。
**Background:** 接續 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-ommd-status-coordinator.md`。該單的 Done 把新版畫面留待 PR #598 定稿後處理；新版畫面已隨 v0.10.0-rc.3（210630c58，02:26 部署）上線，swe-ommd 02:27 已換上，所以現在就要處理。

## 結論
**請把新版畫面的判斷併入 PR #625 再合入，不要照現在的內容合入。** 現在的 #625 修不好新版，還會讓回報程序在工作中不停重啟等待。

以同一組畫面實測（main 與 PR #625 head 5b7485210）：

| 畫面 | main | PR #625 | 應為 | #625 的 `IDLE_RE` 是否符合 |
|---|---|---|---|---|
| wD:pDM 目前的閒置畫面 | working | working | idle | 是 |
| 新版閒置 | working | working | idle | 是 |
| 新版工作中（`✻ Thinking… (1s · ↓ 2.1k tokens)`） | working | working | working | **是（錯）** |
| 新版閒置，輸入列有未送出的文字 | working | working | idle | 否 |
| 舊版閒置（`[名稱] ❯`） | working | idle | idle | 是 |

後四列是依原單的畫面格式做成的測試資料，不是現場擷取。

## 原因
1. `ommd_status` 只看最後一個非空白列。新版的最後一列固定是模式列，不論閒置或工作中。
2. `ommd-agent-report.sh` 的 `IDLE_RE` 逐行比對。新版工作中也一直顯示 `[名稱] ❯`，因此 `wait_event` 一訂閱就符合並返回（讀碼推論）。working 狀態沒有 `sleep`，會不斷重讀畫面與重開 `socat`。

## 修正範圍
1. **`ommd_status` 新版判斷：** 最後一個非空白列符合模式列時，由下往上找第二條整列都是 `─` 的分隔線，看它的上一列：空白＝idle，有文字＝working。
   - 這一步要用未刪除空白列的原始畫面；現行程式先以 `grep -v '^$'` 刪掉空白列，會找不到進度列。
   - 模式列格式見 `render.rs` 的 `fixed_bottom_status`：開頭可能是 `⏵⏵` 或 plan 模式的 `⏸`，結尾固定為 `(shift+tab to cycle) esc to interrupt <N> agents`。
   - 輸入框可能有多行，不要用固定列數推算位置。
   - 不符合模式列時，走 #625 現有的舊版判斷。
2. **權限詢問：** 現在只在最後一列找 `Allow this action? [y/n]`，新版最後一列是模式列，可能判不出 blocked。triage 沒有實測，請以新版擷取確認後一併處理。
3. **`IDLE_RE`：** 改成只在新版真正閒置時符合，也就是「空白列＋分隔線＋提示列」的跨行樣式，並保留舊版樣式。若 herdr 的比對不支援跨行，改為每 5 秒重讀一次畫面，不可無間隔重試。
4. 原單 Scope 第 2 項（多行貼上後要另按 Enter）仍待核對，可另開 PR，不擋本項。

## 驗收
- 上表五列各有測試，另加 plan 模式的模式列、多行輸入、權限詢問、回到 shell。
- 以 v0.10.0-rc.3 實際擷取閒置、工作中、權限詢問三種畫面作為測試資料。
- 工作中觀察 60 秒，`ommd-agent-report.sh` 沒有連續重開 `socat`。
- 合入並重新載入常駐程序後，swe-ommd 閒置時 `ommd_status` 與 `herdr agent get wD:pDM` 都是 idle，並能換任務。
- 換版時，閒置的 swe-ommd 不再被當成工作中而先收到 Ctrl+C。

## Reply

**Received（coordinator 2026-12-23）：** 照修正範圍 1～3 併入 #625（pr/ommd-status-prompt）再合入：ommd_status 依原始畫面（不刪空白列）判斷新版模式列＋分隔線上一列；權限詢問以 v0.10.0-rc.3 擷取確認；IDLE_RE 改跨行樣式，不支援時每 5 秒重讀，不無間隔重試。測試含五列表格＋plan 模式列、多行輸入、權限詢問、回到 shell，並以實際擷取為資料。已派背景修正，#625 重推後寫 Done。範圍 4（多行貼上）另開。

**Done（coordinator 2026-12-23）：** 併入 PR #625（pr/ommd-status-prompt，head 43b856fec，POLICY auto），尚未合入。新增 `scripts/py/ommd_screen.py`：原始畫面最後非空白列為模式列（`⏵⏵`／`⏸` … `(shift+tab to cycle) esc to interrupt <N> agents`）時，由下往上第二條 `─` 分隔線的上一列空白＝idle、有字＝working；對話區最後非空白列以 `Allow this action? [y/n]:` 結尾＝blocked；不是模式列＝走 #625 舊版判斷。`ommd_status` 一行呼叫。herdr 0.9.0 實測比對逐行、不支援跨行，所以 ommd-agent-report.sh 對新版畫面改為每 5 秒重讀、不訂閱；舊版樣式保留，事件返回後至少隔 5 秒。實際擷取（v0.10.0-rc.3，wD:pDM 唯讀＋沙盒 tmux，OMMD_TMPDIR=/dev/null、暫存 HOME、本機 stub）11 張：表格五列＋plan、多行輸入、權限詢問、回到 shell 全部判對。工作中 60 秒模擬：socat 0 次、pane read 約每 5 秒一次。unittest 817、smoke 180、doc-refs 334、module_lint OK、bash_lint OK。合入後 coordinator 重新載入 ommd-agent-report.sh，並確認 wD:pDM 閒置時為 idle。範圍 4（多行貼上另按 Enter）另開。

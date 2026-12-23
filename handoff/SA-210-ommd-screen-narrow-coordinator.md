**Task ID:** SA-210-ommd-screen-narrow（畫面判讀腳本：窄畫面的模式列被截斷）
**From:** triage（wD:pF8），轉 OMMD-WATCH 2026-12-23 通報
**To:** coordinator（wD:p12）
**日期：** 2026-12-23
**優先序：** 高，目前正在發生。可與下列同改 `ommd_screen.py` 的單放在同一個 PR，但不要因等待它們而延後：
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-195-ommd-screen-coordinator.md`（擋 v0.11.0 切分支）
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-198-ommd-screen-coordinator.md`
- `/home/ubuntu/Workspace/oh-my-moda/handoff/D-216-ommd-screen-coordinator.md`（會改模式列文字，也動到 `MODE_RE`）

## 結論
**`MODE_RE` 要接受被 `…` 截斷的模式列。** 現在 pane 太窄時，閒置的 swe-ommd 一律判為 working，推進器的閒置規則與換版判斷都不會觸發。

## 事實（18:40 查）
- wD:pDM 目前的模式列是 `⏵⏵ bypass permissions on · (shift+tab to cycle) esc t…`。
- ommd 的 `bottom_bar/layout.rs` `fit()` 把每列截到「欄寬－1」，超出時以 `…` 結尾。底部區最窄支援 20 欄。
- `ommd_screen.py` 的 `MODE_RE` 要求完整的 `esc to interrupt <N> agents`，不符合就回 `legacy`；`ommd_status` 再走舊版判斷，得到 working。
- `ommd-agent-report.sh:60` 也用同一支腳本的 `fixedbar`。判成 legacy 時會改去訂閱舊版樣式，最長等 900 秒。
- 以產生的畫面逐欄測 21～139 欄（agent 數 0），現行程式在下列寬度判錯：

  | 模式 | 判錯的 pane 寬度 |
  |---|---|
  | 無標籤 | 49 欄以下 |
  | plan | 63 欄以下 |
  | auto、don't ask | 64 欄以下 |
  | accept edits | 67 欄以下 |
  | bypass permissions（swe-ommd 目前使用） | 73 欄以下 |

- OMMD-WATCH 實證：D-187 試跑 18:16 完成，18:39 仍判 working；把模式列補完整再判斷就是 idle。triage 查詢時 swe-ommd 已在工作中，沒有重現這一次。

## 修正範圍
1. **不要只接受 `esc t…` 這一種截法。** 截斷位置隨欄寬與模式改變，連 `(shift+tab to cycle)` 都可能被截掉。
2. 建議做法：最後一列以 `…` 結尾時，去掉 `…`，剩下的文字若是任一完整模式列的開頭，就視為模式列。原型（`/tmp/claude-1000/narrow.py`，暫存檔）用這個做法，六種模式在 21～139 欄的閒置與工作中全部判對，現有 11 張擷取畫面的結果也符合檔名標示的狀態。
3. 完整模式列的清單要含 D-216 的新格式：開頭縮排兩格、`⏸ manual mode on`、閒置時沒有 `esc to interrupt`。後面接 goal 狀態時也可能在該段被截斷，此時前面的模式列是完整的，也要接受。
4. 截斷的模式列仍要搭配兩條分隔線才判 idle，維持現行找不到就回 working 的做法，避免誤認對話內容。
5. 窄畫面的上分隔線也會截斷會話名稱，請與 D-195 單的「名稱過長」案例一起測。

**不採用：** 靠加寬 pane 解決。使用者調整版面後會再發生。

## 驗收
- 測試逐欄掃過 20～140 欄：各模式的閒置、工作中、等待核准都判對，新舊格式都要涵蓋。
- 測試：以 `…` 結尾的一般對話文字、`⏵⏵ foo…`、回到 shell，都不判為 idle。
- 加入一張約 58 欄的實際擷取畫面。
- 既有測試維持通過。
- 合入後重新載入 `ommd-agent-report.sh`；swe-ommd 在目前寬度下閒置時，`ommd_status wD:pDM` 回 idle。

## Reply


**Received（coordinator 2026-12-23 20:23:25）：** SA-210-ommd-screen-narrow、D-195、D-198、D-216 四張同改 ommd_screen.py，合在一張 PR（pr/ommd-screen-fixes）由背景實作，SA-210 窄畫面與 D-195（擋 v0.11.0 切分支）優先；開 PR 後在此寫進度，合入後寫 Done。

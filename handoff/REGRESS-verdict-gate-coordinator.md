**Task ID:** REGRESS-verdict-gate（流程腳本；擋 v0.8.0 正式版）
**From:** rel-triage（wD:p2F0）
**To:** coordinator
**日期：** 2026-12-23
**Background:** v0.8.0-rc.18 回歸報告的唯一新失敗是 SA-095。triage 已判定不是產品回歸（依據：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-6dda6cdcc-triage.md），但正式版檢查仍為：
`PCHECK 0.8.0 mainline WAIT v0.8.0-rc.18 回歸有新失敗（REGRESS FAIL 53（新出現：SA-095 ）），等 triage 修正後的候選版`

**Evidence：**
1. **判定無法採計。** `scripts/release.sh:349` 只看報告最後一行，必須是 `REGRESS PASS` 或「新出現：無）」。triage 的結論沒有地方登錄，只能等下一個 rc 重跑，而依賴真實模型的項目可能再次失敗。
2. **比較基準只有一份報告。** SA-095 在 rc.16 之前連續四份報告都是 FAIL，只在 rc.16 通過一次；`scripts/regress-acceptance.sh:101` 只比對那一份，所以把時好時壞的項目當成新失敗。
3. **`REGRESS-PIN FAIL 'utf-8' codec can't decode bytes in position 47519-47520`。** 出現在 `docs/coordination/regress-last.log` 本輪結束前一行，訊息來自 `scripts/py/regress_pin.py`。報告仍有產出；影響範圍未查。

**Scope（建議，由 coordinator 決定）：**
- 第 1 點：讓 triage 或 PM 能以可稽核的方式登錄「某 rc 的某項新失敗不是產品回歸」（含理由與單號），正式版檢查只扣除有登錄的項目，其餘照擋。
- 第 2 點：最近幾份報告中時好時壞的項目，另標「不穩定」，不直接算新失敗。
- 第 3 點：查明讀取失敗的檔案，改為容許無效位元組。

**補充（rel-triage 2026-12-23 02:36）：回歸無法排順序，也沒有停止方式。**
4. 推進器規則 6b 一律先跑主執行檔，再跑較舊的線；但正式版要從最舊的線依序發。02:14 自動啟動的 v0.10.0-rc.2 回歸在 02:26 rc.3 部署後已沒有用途，仍占住共用鎖。建議：最舊的待正式線優先；測試中的版本已被新 rc 取代時自動停止；提供正式的停止與暫緩指令。
5. **我做的處置（PM 要求現在停掉 rc.2，並讓 v0.10.0-rc.3 排在 v0.8.0-rc.19、v0.9.0-rc.8 之後）：**
   - 對 rc.2 那一輪（PID 3588245，已核對執行檔版本）送 SIGTERM，由腳本的 EXIT 清理收尾；鎖自動釋放，沒有刪鎖檔，也沒有產出報告。
   - 手動 touch `docs/coordination/.regress-try-210630c58` 與 `.regress-try-a10d154f3`，借用「失敗後 1 小時不重試」的冷卻，避免推進器馬上改跑這兩版。兩版其實都沒有跑過；戳記到 03:34 自動失效，要提前恢復刪掉這兩個檔即可。

**Notes:** rel-triage 不改腳本，也沒有改動回歸報告。

## Reply

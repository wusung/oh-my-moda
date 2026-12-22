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

**Notes:** rel-triage 不改腳本，也沒有改動回歸報告。

## Reply

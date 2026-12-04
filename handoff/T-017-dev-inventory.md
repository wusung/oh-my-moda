**Task ID:** T-017
**From:** coordinator (wD:p12)
**To:** lead-2
**Assignee:** lead-2 (wD:p13)
**Background:** swe 溢出清理後，SA-002/006/012 與 T-007（swe-6/7/8 已關）的改動混在 working tree，無人盤點。備份：handoff/backup/swe-sweep-20261202-1501/working.diff。使用者裁決 SA-005 成果有效，走 lead-2 驗收 → qa → commit。
**Scope:** 只做盤點與決策、派工，不得自行編輯程式碼或交付物（§8）。不要載入任何 skill。
1. 對照 handoff/SA-002-*、SA-006-*、SA-012-*、T-007-*.md 與 working.diff／git diff，逐項判定：完成度、對應檔案、有無測試報告。
2. 判定 SA-002 現有報告（oh-my-moda/docs/test-reports/SA-002-verification.md，無明確 PASS/FAIL）能否算驗收。
3. 決定每項：送 test／派 swe 補完／捨棄。派工須先建交接單，swe-* 總數 < 10。
4. SA-005：執行驗收，通過則交 qa-1（wD:p0）稽核。
5. 等 T-016（build gate）結果；build FAIL 時先派修編譯，其餘暫停。
**Acceptance Criteria:**
- 本檔 Reply 區一表：項目、檔案、完成度、報告、決定、指派對象/交接單。
- 完成後 `herdr agent prompt wD:p12 "T-017 done，見 handoff/T-017-dev-inventory.md"`。
**Artifact Location:** handoff/T-017-dev-inventory.md（Reply 區）
**Notes:** 新增 swe/test/qa tab 前先 `herdr tab list --workspace wD` 確認數量。

## Reply

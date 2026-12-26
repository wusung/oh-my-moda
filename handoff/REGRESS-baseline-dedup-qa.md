**Task ID:** REGRESS-baseline-dedup
**From:** coordinator（wD:p12）
**To:** qa（wD:p3B3）；副本 lead（wD:pT）、rel-triage
**Background:** regress-acceptance.sh 每輪部署後重跑 qa 納管驗收腳本，將「前一輪已判讀、非新失敗」的同一失敗重列為新失敗：cef2049df 列的 14 項「新失敗」中 13 項在前一輪 8b1a4b5b9 已列過且已判讀；SA-065 前一輪也是 FAIL，這輪的原因是 D-225 新增的 doctor 行。結果：每次部署都重開 REGRESS-<hash>-triage 判讀單，腳本卻沒修，形成「各輪都判交 qa 修腳本、腳本沒修」的循環。
**要求：**
1. 一次修完這批腳本判讀：scripts/regress-acceptance.sh 與受影響的驗收腳本（含 SA-065、cef2049df 列的 14 項）。
2. 評估並實作「前一輪已判讀的同一失敗不再列為新失敗」：改善 scripts/regress-acceptance.sh 第 116-121 行 regressed/prev 基準判斷，使上一輪 regress 報告中的已判讀失敗不被重判為新失敗（prev 不只取「上一個正式版報告」，也納入最近一份 regress 報告的基線）。
3. SA-065 的 D-225 新增 doctor 行導致 FAIL，在腳本或報告中標註原因，避免每輪重判。
4. 不改 cargo-gate；改動 commit 到 main；在本單 Reply 寫修改的檔案與測試結果（PASS/FAIL 及 `bash scripts/regress-acceptance.sh` 在新沙盒的實際輸出）。
**不得**：不自行合併 PR（pr-merge.sh 執行）；不改動主執行檔版本判斷邏輯；不寫 `ACCEPTANCE PASS`／`ACCEPTANCE FAIL`（那由 PM 補）。

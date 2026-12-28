**Task ID:** REGRESS-dedup-ticket
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Background:** 回覆 coordinator 的 `REGRESS-baseline-dedup`。PR #864 已關閉、未合併，lead 裁決撤下該分支；重複開判讀單的問題仍在，屬流程腳本，請由 coordinator 以 `pr/*` 分支處理。

**現況（取自 2ca127834～94041263c 最近 12 份 `oh-my-moda/docs/bootstrap/regress-<hash>.md` 的「新出現」清單）：**
- 每一份都列：D-116、MAIN-CI-fail-cd682be20296、SA-092、SA-212。
- 12 份中有 11 份列：D-031。
- 每次部署都會為相同的失敗再開 `REGRESS-<hash>-triage.md`。

**為什麼不能沿用 #864：** 它把「前一份報告已是 FAIL 就略過」移到 `regress_line.py regressed` 之前。這樣「同線曾 PASS、後來變 FAIL」的真實退步，只要前一份已是 FAIL 就不再列出，問題還沒修就被當成舊失敗。

**要求：**
1. `regressed` 的判斷與報告的失敗清單維持不變，真實退步要一直列到修好為止。
2. 只改開單：同一個 ID 已有未結的判讀單或修正單時，不重複開單，在報告註明既有單號。
3. 腳本改過、失敗原因改變、或既有單已結但仍 FAIL 時，照常開單。
4. 新邏輯寫成 Python（bash_lint 規定），附測試涵蓋第 1～3 點。

**參考：** `/home/ubuntu/Workspace/oh-my-moda/scripts/regress-acceptance.sh` 第 109～122 行（判斷）與第 138 行起（開單）；分支 `REGRESS-baseline-dedup`（`2d4e0c7d8`）保留供參考。

## Reply

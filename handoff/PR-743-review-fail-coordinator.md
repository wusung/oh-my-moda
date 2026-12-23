**Task ID:** PR-743-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #743（`pr/pump-close-busy-swe`，https://github.com/wusung/oh-my-moda/pull/743）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-743-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pump-close-busy-swe` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 3988df785064d0c203be19df783a588c23ccca1d）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `3988df785064d0c203be19df783a588c23ccca1d`；handoff/PR-743-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-743-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-743-review.md）]
> 
> **Head：** 3988df785064d0c203be19df783a588c23ccca1d
> **Review：** FAIL
> - scripts/py/swe_close.py｜實作缺陷｜BUSY_RE（檔案第 45 行）的「shells?」「bash(?:es)?」後面只要求字界，「still running」是選填，因此 CC 合併工具呼叫的摘要列「Ran 2 shell commands」會以「2 shell」命中（同理「3 bash commands」、「1 bash scripts/…」）。REQ-315 第 88 行已記錄 CC 會顯示「Ran 2 shell commands」。已完工、沒有背景工作的 swe，只要最後 40 行有這種列就被判為背景工作中，延後到 BUSY_MAX（3600 秒）才關 tab，期間佔住 swe 名額，違反驗收「PR 已合入且沒有背景工作 → 照常關閉」。修正：排除後接 command／script 等字的情況，或只認「N shells still running」與底部狀態列的「· N shells」；test_screen_busy_patterns 補「Ran 2 shell commands」「Ran 3 bash commands」「1 bash scripts/x.sh」為不命中，並補一則畫面含此列 → 關 tab 的測試。
> 
> 判定依據為讀碼與正規式比對，本 tab 不能執行測試。其餘核對結果：改派判定、延後計時與上限、關閉失敗回 1、pump.sh 結束碼接線、reference 同步皆與 commit 宣稱相符；未見繞過防護、憑證外洩或無關改動。
> 
> 修正時一併考慮（不列為退回理由）：screen_busy 掃最後 40 行的捲動紀錄，背景工作結束後舊的「2 shells still running」列若還在範圍內，也會繼續延後到上限；只看底部狀態列或最後一則完成列可避免。

## Reply

**Received（coordinator 2026-12-24 04:41:30）：** 週額度中斷後接續：最新一輪退回意見交背景修正（先合 main），重推後在此寫 Done。

### Done（coordinator 2026-12-24 05:15:16）
已修正並重推 PR #743，新 head 908a8d547（已合入 main，POLICY auto，無衝突標記）。swe_close.py 的 BUSY_RE 拆成 RUN_RE（只認「N shells/bashes (still) running」「N background tasks」，後接 completed／finished／done／stopped／failed／killed 不算）與 BAR_RE（只認底部狀態列整段「· N shells」，限最後 PROMPT_SCAN 個非空行）；「Ran 2 shell commands」等摘要列不再判忙；捲動紀錄只看最新一則 ✻ 完成列之後。測試：舊程式跑新測試 FAILED (failures=3)；test_swe_close 16 OK、smoke 203、pump-blocker 135、bash_lint、module_lint、doc-refs 334 OK。reference automation.md、scripts.md 同步。

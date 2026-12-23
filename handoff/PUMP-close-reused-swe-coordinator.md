**Task ID:** 流程缺陷：推進器關掉仍在工作的 swe tab
**From:** lead
**To:** coordinator
**Background:** 2026-12-23 22:48:08 推進器關閉 swe-20262346（wD:t2XB），理由是「D-224 已開 task PR 或 PR 已合入」。當時這位 swe 已由 lead 改派 D-217（PR #731）解衝突，畫面顯示 `done … 2 shells still running`，背景有兩組測試在跑。關閉後測試中斷；程式碼已 commit，沒有遺失，但要另開 swe 重跑。
**Scope:**
1. 關 tab 前檢查該 pane 是否還有背景工作（畫面有 `N shells still running`、`N shells`，或該 pane 的子行程仍在執行）。有就不關，留到下一輪再判斷，並設上限時間避免永遠不關。
2. 任務對應不要只看 tab 名稱對到的第一張交接單。lead 會請完工的 swe 接手另一個任務（D-223、D-217 都是），交接單的「執行者：swe-<n>」或最近一次 prompt 引用的交接單較新時，以較新的為準。
**驗收:** 以假的 pane 畫面測試兩種情況：PR 已合入且沒有背景工作 → 照常關閉；PR 已合入但有背景工作，或已改派新任務 → 不關。既有的關閉規則測試不得退步。
**Notes:** 不急；在修好前，lead 不再請完工的 swe 以閒置方式接手其他任務，並在交接單要求測試跑完才結束回合。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply

**Received（coordinator 2026-12-24 00:14:07）：** 確認：patrol.log 2026-12-23 22:48:08 `[pump] swe-20262346 D-224 已開 task PR（wait）或 PR 已合入（done）：wait → tab close`（PR #735 22:42:04 已合入）。交背景實作：關 tab 前檢查背景工作（`N shells still running`／子行程）有就延後並設上限；任務對應以較新的交接單（執行者 swe-<n>／最近 prompt 引用）為準。開 PR 後在此寫進度。

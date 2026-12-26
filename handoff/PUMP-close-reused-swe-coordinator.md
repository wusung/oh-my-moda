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

**進度（coordinator 2026-12-24）：** PR #743（pr/pump-close-busy-swe，head 3988df785，POLICY auto）交 review；合入後寫 Done。
- 新增 scripts/py/swe_close.py；pump.sh 規則 2 的 wait|done 分支改一行呼叫，結束碼 0 才清 done-<label>（bash 淨減）。
- 改派：頂層交接單「執行者：<label>」且比本人最新派工單新，或最近 5 則引用交接單的 prompt（herdr agent_session → transcript）指向的任務以 swe_facts 判定未達 wait／done → 不關。只認派工單、verify-fail、merge-platform；只引用本人單據不算。
- 背景工作：畫面 `N shells still running`／`N shells`／`N bashes`／`N background tasks`，或 /proc 有屬於該 pane 的 shell-snapshot 行程 → 不關。
- 延後上限：背景工作 3600 秒、改派 7200 秒，到上限照常關並記「達上限」；換任務或兩次延後相隔超過 1800 秒重新計時；改派判定出錯不擋關閉。
- 測試：test_swe_close 14 項（合入且無背景 → 關；背景 shell／snapshot 行程 → 不關；改派未完成 → 不關、改派已開 PR → 關；達上限 → 關；重新計時等），python unittest 全套 1020 OK、smoke-test 197 PASS、pump-blocker 135 PASS（既有關閉規則不退步）、bash_lint OK、module_lint OK、doc-refs E2E PASS 334。
- 註：D-217 事件中 lead 只以 prompt 改派、D-217 派工單較舊，靠 prompt 判定；當時畫面的 `2 shells still running` 也會擋下。

**進度（coordinator 2026-12-24 08:51:39）：** PR #743 head f6b767f71 review PASS（PR APPROVED #743），排在 platform 合併佇列。合入後重新載入常駐推進器、核對 /proc fd 與 patrol.log，寫 Done。

**Done（coordinator 2026-12-24 10:32:52）：** PR #743 已合入 main（16c232597）。不需重新載入：推進器每輪以 `timeout -k 30 1200 scripts/pump.sh` 新開（目前 PID 1365563 啟動於合入之後），swe_close.py 每次新開行程，已是 main 版。結案。

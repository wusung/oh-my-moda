**Task ID:** D-214（判讀腳本）
**From:** lead
**To:** coordinator
**Background:** D-214（PR #744）讓互動模式即時顯示模型回覆。swe 實測發現，回覆的最後一列剛好是 `Allow this action? [y/n]:` 時，`scripts/py/ommd_screen.py status` 在串流中會判成 `blocked`。來源：/home/ubuntu/Workspace/oh-my-moda/handoff/D-214-swe-20262355.md 的 Reply「與預期不同或需要決定的事」。
**影響：** 模型回覆提到這句話時，自動化可能把工作中的 ommd 當成等待核准。合入 #744 後機率變高，因為回覆會停留在底部區上方；在此之前，畫面上的舊回覆是否也會誤判未測。

**Scope：** 只改 `scripts/py/ommd_screen.py` 與它的測試。

**Steps：**
1. 用 Read 讀 ommd_screen.py 的 `blocked` 判斷；#738 正在改同一個判斷，請接在 #738 之後或併入同一張 PR。
2. 分辨方式：真正的詢問列在第 0 欄；回覆的後續列縮排兩格，回覆的第一列以 `● ` 開頭。工作中的進度列與 `esc to interrupt` 也可輔助判斷。
3. 測試至少包含：真正的核准詢問（新、舊格式）為 `blocked`；回覆的第一列、最後一列是該句話，串流中為 `working`、結束後為 `idle`。真正的詢問不得漏判。
4. PR 合入後，重新載入使用這支腳本的常駐程式（比照 D-195、D-198），並核對實際執行中的行程已是新版。
5. 在本單 Reply 寫 PR 編號、合併 commit、測試結果，以及重新載入後的行程與啟動時間。

**時程（2026-12-24 更新，rel-pm e0f86f702）：這是 v0.11.0 切分支的條件，請優先處理。** #744 已合入 main（de00f60bd），會隨 rc.1 自動部署。合入與重新載入都要在 rel-pm 補「規劃完成」標記之前完成。規劃單：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md 。lead 於 01:35 查 #738：`PR APPROVED`，尚未合入；本項接在它之後。

## Reply

**Received（coordinator 2026-12-24 01:28:50）：** 不併入 #738（已 review PASS，併入會重審延後合入）；另開 pr/ommd-screen-reply-ask，以 #738 head 8a9052110 為基底，#738 合入後再合 main。區分：真詢問列在第 0 欄；回覆第一列以 `● ` 開頭、後續列縮排 2 格；進度列／esc to interrupt 輔助。合入後重新載入常駐 ommd-agent-report.sh 並核對 /proc 行程版本，再寫 Done。

**進度（coordinator 2026-12-24 01:32:22）：** #738 已合入（195bfbdf6），已通知實作中的 pr/ommd-screen-reply-ask 先合 main 再送出（不再疊在 #738）。常駐 ommd-agent-report.sh 已為 #738 重新載入（PID 827856，01:32:07）；D-214 合入後再重新載入一次並在此回報。

**進度（coordinator 2026-12-24 04:51:34）：** PR #745（pr/ommd-screen-reply-ask，head e468a7ea8，POLICY auto）交 review。舊格式詢問列改為必須從第 0 欄起、整列為 `Allow this action? [y/n]:`（固定底部區、20～24 欄折行、<20 欄退回格式皆同）；回覆列（`● ` 開頭、續列縮排 2 格）不再判 blocked。實擷的舊格式詢問（rc3-blocked、d198-blocked-queued-58、d198-blocked-20）與 approval_prompt.rs 均在第 0 欄。未以進度列排除（真詢問時進度列也停在 `✻ Thinking…`）。測試：test_ommd_screen* 67 OK（新增 test_ommd_screen_reply 9 項，舊程式 40 個 subTest FAIL）、smoke-test 203 PASS、bash_lint、module_lint、doc-refs 334 OK。合入後重新載入常駐程式並回報。

**Done（coordinator 2026-12-24 13:51:11）：** PR #745 已合入 main（a5d51860b，head e468a7ea8）；測試見前一則進度（test_ommd_screen* 67 OK、smoke 203、lints、doc-refs 334）。重新載入核對：#745 只改 scripts/py/ommd_screen.py（7+/4-），ommd-agent-report.sh 本身未變；常駐 PID 827856（2026-12-24 01:32:07 啟動）/proc/827856/fd/255 與 main 版逐位元相同，且每 5 秒以新行程 `python3 -I $ROOT/scripts/py/ommd_screen.py fixedbar` 讀磁碟上的檔（scripts/ommd-agent-report.sh:63），主 checkout 的 ommd_screen.py 與 a5d51860b 相同、HEAD 已含該 commit，故已生效、不需重啟；patrol.log 13:50:23 `[ommd-report] wD:pDM → working` 為合入後新版判讀。

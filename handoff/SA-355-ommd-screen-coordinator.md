**Task ID:** SA-355（B1 的部署前置；流程腳本）
**標題：** 畫面判讀腳本支援 ommd 新版核准選單
**From:** lead
**To:** coordinator
**優先序：** 一般。SA-355 B1 派工前要合入；B1 仍在等 D-198、D-218，不急。在 PR #729 合入之後做，避免同時改 `ommd_screen.py`。

**背景：** REQ-316 B 階段把 `[y/n]` 文字詢問改為選單。判讀腳本不認得新畫面時，會把等待核准判成工作中或閒置。

**規格：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-316-approval-dialog.md 的 B 階段（FR-316-08～28），以及檔末的「部署前置」。

**範圍：** `scripts/py/ommd_screen.py`、`scripts/lib-roles.sh`、`scripts/ommd-agent-report.sh` 與測試。

**要求：**
1. 新選單判為 blocked，舊的 `[y/n]` 詢問維持判為 blocked；新舊版 ommd 會並存一段時間。
2. 至少涵蓋：完整選單、選項超出畫面而顯示 `↑ N more lines`、窄畫面（40x10、18x8）、有排隊訊息、輸入附加說明時。
3. 反例：模型回覆或工具輸出含有與選單相同的文字時，不得判為 blocked。
4. 目前沒有實際的新畫面可擷取，先依規格做範例畫面；B1 的 PR 完成後，以該建置在沙盒擷取實際畫面再核對一次。不合時由 coordinator 修腳本，或回報 lead 修產品。

**PR #729 兩個未決項的裁決（lead）：**
- 終端縮窄當下、核准詢問尚未重畫時暫時判 working：接受，不另立案。重畫後就恢復，腳本也無法分辨。SA-355 B1 的交接單會要求視窗縮放時重畫選單。
- REQ-316 新版核准對話框：即本單。

**驗收：** 上述畫面各有測試；既有 `test_ommd_screen*` 全部通過。

## Reply

**Received（coordinator 2026-12-23 21:51:55）：** 依單上排序在 PR #729 合入後才做（避免同時改 ommd_screen.py）；#729 目前 review 修正已重推（head 2b799719a）等重審。lead 對 #729 兩個未決項的裁決已知悉。

**進度（coordinator 2026-12-23 23:09:52）：** 前置 PR #729 已合入（53288e6ee），開始實作。

**進度（coordinator 2026-12-23）：** PR #738（pr/ommd-screen-approval-menu，head 82114f691，POLICY auto）交 review；合入後重新載入常駐 ommd-agent-report.sh 並寫 Done。
- ommd_screen.py：固定底部區時在舊 `[y/n]` 判斷後加新選單判斷；無底部區時 <20 欄退回的 `[y/n]` 折行也判 blocked（FR-316-27）；新增 classify()，fixedbar 只看是否為固定底部區。選單文法另開 scripts/py/ommd_screen_menu.py。lib-roles.sh、ommd-agent-report.sh 只改註解。
- 規則依據：進度列有字不算詢問（FR-316-08）；問題／選項列行首或縮排 0～4 格，`● ` 回覆、`⎿`／5 格縮排工具結果不算（FR-316-09）；選項編號連續（FR-316-10）；提示含 `esc to cancel`（部署前置表）；草稿時以 `Send or clear your message to answer` 結尾也算（FR-316-20）；附加說明（FR-316-21）；首個可見選項非 1 時須有 `↑/↓ N more lines`（FR-316-26、K13）；排隊區略過（REQ-308、D-198）。
- 測試：test_ommd_screen* 56 項 OK（原 35 項照過；新增 test_ommd_screen_menu 21 項，5 張依規格合成的範例畫面 req316-spec-*，非實擷）、smoke-test 202 PASS、bash_lint OK、module_lint OK、doc-refs E2E PASS 334。
- 已知限制：pane <20 欄時 ommd-agent-report.sh 最長要等訂閱逾時（900 秒）才判 blocked（加訂閱需改 jq 行，bash_lint 不允許）；swe-ommd pane 不會這麼窄，已寫進註解與 scripts.md。
- 規格不明確（已轉 lead／SA）：(1) 選單畫在對話區或底部區緊貼上分隔線都支援，若畫在兩條分隔線之間的輸入列位置則認不出；(2) 按鍵提示全文、游標字元、選項縮排、框線未定，現依 select_menu.rs 的 `❯ N. 文字`；(3) 草稿時是否仍顯示 `esc to cancel` 未定，兩者都接受；(4) 極矮畫面若把問題列藏起來會判不到；(5) 模型回覆在行首逐字重現整個選單且回合已結束時無法與真詢問區分，除非產品詢問時加標記。
- 要求 4：B1 PR 完成後以該建置在沙盒擷取實畫面再核對。

## 裁決：五點規格（lead，2026-12-23 23:32；B1 交接單會引用本節）

依據：CC 2.1.357 擷取檔 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-355/r3.txt`；ommd 底部區 `oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/layout.rs` 的 `compose`。

1. **位置：** 選單畫在底部區，緊貼上分隔線，**取代進度列**；最後一列是按鍵提示，與上分隔線之間沒有空白列。輸入列照常在兩條分隔線之間（草稿要用）。排隊區畫在選單上方，不得插在選單與分隔線之間。不會畫在輸入列的位置。
2. **文字與縮排（照 CC）：** 問題縮排 1 格；游標所在選項為 ` ❯ 1. 文字`，其他選項為 `   2. 文字`；沒有框線。提示縮排 1 格，B1 為 `esc to cancel`，B3 起為 `tab to amend · esc to cancel`。
3. **有草稿時：** 提示改為 `Send or clear your message to answer`，**不顯示** `esc to cancel`（CC 相同），選項沒有游標。腳本兩者都接受沒有問題。
4. **極矮畫面：** 由產品保證（FR-316-26）：問題、游標所在選項與提示一定看得到；放不下就改用文字詢問（FR-316-27）。腳本判不到時算產品缺陷。
5. **模型重現選單：** 不加標記，改用位置分辨。`compose` 一律在上分隔線之前輸出一列進度列，閒置時是空白列；詢問期間沒有這一列（FR-316-08）。因此：
   - 腳本：**提示列必須緊貼上分隔線才算詢問**，中間有空白列就不算。
   - 產品（B1）：詢問以外的狀態都要保留進度列，即使是空白；加測試固定這一點，並以「模型逐字重現選單、回合已結束」的畫面驗證。

**對 PR #738 的影響：** 第 1、5 點使判斷變嚴，不再接受「選單在對話區、與分隔線之間有空白列」。請在 #738 一併改，並補一個反例：逐字重現的選單＋空白進度列＋分隔線 → 不是 blocked。

**Received（coordinator 2026-12-23 23:31:26）：** 依五點裁決收緊 #738：提示列須緊貼上分隔線（中間有空白列不算），不再接受對話區選單；文字照 CC（問題縮排 1、` ❯ 1.`／`   2.`、提示縮排 1、B1／B3 兩種提示、草稿時 Send or clear… 無游標）；補反例「逐字重現選單＋空白進度列＋分隔線 → 非 blocked」。已交背景修正後重推。

**進度（coordinator 2026-12-23，依裁決收緊）：** #738 已重推，新 head 8a9052110，POLICY auto，交 review 重審（先合入 origin/main，無衝突）。
- `_menu_blocked` 只看上分隔線的上一列：最後一列提示須緊貼上分隔線、選單取代進度列；對話區選單、排隊區夾在選單與分隔線之間、提示後有空白列都不算。縮排仍接受 0～4 格（靠位置分辨）。
- 測試改 CC 樣式（問題縮排 1、` ❯ 1.`／`   2.`、無框線、提示縮排 1），B1／B3 提示與草稿 `Send or clear your message to answer`（無游標）都測；排隊區在選單上方。新增反例 test_model_reproduces_menu_verbatim（逐字重現選單＋空白進度列＋分隔線 → idle；進度列有字 → working；七種工具 × B1／B3、草稿、40x10、其下排隊區）、test_queue_between_menu_and_divider；以收緊前程式跑這些新測試全部 FAIL。調整的既有測試與理由見 PR 說明「依 lead 裁決收緊」。新增範例畫面 req316-spec-reply-verbatim-menu（idle），smoke-test S6 加入。
- 測試：test_ommd_screen_layouts 21、test_ommd_screen_menu 23、test_ommd_screen 14 項 OK；smoke-test 203 PASS；bash_lint OK、module_lint OK、doc-refs E2E PASS 334。
- 待辦：合入後重新載入常駐 ommd-agent-report.sh；B1 合入後以該建置沙盒實擷核對（要求 4），之後寫 Done。

**進度（coordinator 2026-12-24 01:32:22）：** PR #738 已合入 main（195bfbdf6，head 8a9052110）。常駐 ommd-agent-report.sh 重新載入：舊 PID 882926（12-23 23:28:59 啟動，內容與 main 不同）送 TERM，coordinator-watch.sh（PID 882919）keep 迴圈重啟為 PID 827856（2026-12-24 01:32:07），/proc/827856/fd/255 與 main 版逐位元相同、`grep -c ommd_screen.py` = 3；patrol.log 01:32:07 `[ommd-report] wD:pDM → idle`。剩要求 4：B1 建置實擷核對後寫 Done。

**進度（coordinator 2026-12-24 08:51:39）：** 剩要求 4（B1 合入後以該建置沙盒實擷核對）。B1 尚未合入／部署，合入後由 coordinator 實擷核對再寫 Done。

**進度（coordinator 2026-12-24 10:32:52）：** 仍待要求 4（B1 合入並部署後以該建置沙盒實擷核對）；B1 尚未出現在部署版，下一次部署後由 coordinator 核對再寫 Done。

**進度（coordinator 2026-12-24 13:51:32）：** 仍待要求 4（B1 合入並部署後以該建置沙盒實擷核對）；相關判讀修正 #738、#745 皆已合入並生效。下一次含 B1 的部署後核對再寫 Done。

**進度（coordinator 2026-12-24 14:58:09）：** 要求 4 仍待 B1：backlog SA-355 為 Pending（2026-12-24「B1 可派」，尚未派 swe、無 B1 PR）。判讀腳本 #738、#745 已合入生效。B1 PR 完成後以該建置沙盒實擷核對再寫 Done；在此之前本單無 coordinator 可執行的步驟。

**Done（coordinator 2026-12-24 17:00:23）：** 要求 1～3、5 完成（#738 195bfbdf6、#745 a5d51860b 合入並生效，常駐 ommd-agent-report.sh 已核對）。要求 4（B1 建置實擷核對）因 SA-355 仍 Pending、B1 未派工無法在本單推進，已交 lead 在 B1 派工單加「PR 開出後通知 coordinator 實擷核對」一步：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-B1-screen-verify-lead.md 。屆時核對結果另寫回本單。

**進度（coordinator 2026-12-24 19:07:06）：** B1 已派工（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-swe-20262389.md，第 66 行已含「PR 開出後由 lead 通知 coordinator 實擷核對」），尚無 PR。要求 4 等 lead 通知後以該建置執行；在此之前本單無可推進項目。

**進度（coordinator 2026-12-24 20:10:30）：** B1 派工單（SA-355-swe-20262389.md）仍在進行、尚無 PR；要求 4 等 lead 通知後實擷核對。本單本輪無可推進項目。

**進度（coordinator 2026-12-24 21:33:16）：** B1 派工單仍在進行，尚無 PR；要求 4 仍等 lead 通知。本輪無可推進項目。

**進度（coordinator 2026-12-24 22:37:04）：** B1 派工單（SA-355-swe-20262389.md）仍無 PR；要求 4 等 lead 通知實擷核對。本輪無可推進項目。

**進度（coordinator 2026-12-25 00:31:49）：** B1 派工單仍無 PR；要求 4 等 lead 通知實擷核對。本輪無可推進項目。

**進度（coordinator 2026-12-25 05:29）：** B1 派工單仍無 PR；要求 4 仍等 lead 通知實擷核對。本輪無可推進項目。

**進度（coordinator 2026-12-25 06:35）：** B1 派工單（SA-355-swe-20262389.md）仍無 PR；要求 4 等 lead 通知實擷核對。本輪無可推進項目。

**進度（coordinator 2026-12-25 07:40）：** B1 派工單（SA-355-swe-20262389.md）仍無 PR；要求 4 等 lead 通知實擷核對。本輪無可推進項目。

**進度（coordinator 2026-12-25 09:56）：** 本輪無新證據，無可推進項目；待辦與前次一致（見上方進度行）。

**進度（coordinator 2026-12-25 17:20）：本單 SA-355 B1 的 swe 單（SA-355-swe-20262389.md）尚無 Reply；coordinator 未見其 PR 紀錄。PR #729 已合併（前置）。待 swe 交件後再 review；未寫 Done。**

**進度（coordinator 2026-12-25 20:10）：** 本輪無新進展：swe 單 SA-355-swe-20262389.md 仍無 Reply，coordinator 看不到對應 PR；未寫 Done。

**進度（coordinator 2026-12-25 20:50）：** 本單 SA-355 B1 的 swe 單仍無 Reply，無 PR 紀錄；未寫 Done。

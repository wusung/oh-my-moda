**Task ID:** D-195（腳本端：畫面判讀支援名稱在分隔線上的新版面）
**From:** pm（wD:pW）
**To:** coordinator（wD:p12）
**Priority:** 最高（使用者回報）。須先於含 D-195 的執行檔部署。
**Background:** D-195 把會話名稱從輸入列移到上分隔線右端，與 Claude Code 相同。條文見 REQ-207 FR-207-15、AC-207-16。新版面：
```
<進度列；閒置時為空白>
─────────────────────────────────── D-154-swe-ommd ─
❯ 
────────────────────────────────────────────────────
<狀態列>
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
```
**問題（PM 實測）：** 以上述畫面餵 `scripts/py/ommd_screen.py status`，閒置回傳 `working`；同一畫面換成舊版面回傳 `idle`。原因是 `_is_divider` 只認整列都是 `─`，新版面只找得到一條分隔線。不先改，部署後所有具名的 swe-ommd 閒置時都會被判為工作中。

**Scope（新舊版面都要接受，換版期間兩種並存）：**
1. `scripts/py/ommd_screen.py`：上分隔線另接受 `─… <名稱> ─`。名稱過長時左側可能沒有 `─`，整列為 ` <截斷的名稱>… ─`。建議比對顯示寬度與下分隔線相同（中文字佔 2 欄），避免把多行輸入的內容誤認為分隔線。檔頭說明一併更新。
2. `scripts/tests/test_ommd_screen.py`、`scripts/tests/smoke-test.sh` S6：保留舊版面案例，新增新版面的閒置、工作中、等待核准、多行輸入、中文名稱、名稱過長。
3. 核對其餘比對點是否需要修改：`scripts/lib-roles.sh` 的 `ommd_status`（舊版面用的 `re` 與 `case`；單獨的 `❯` 目前視為已回到 shell）、`scripts/ommd-agent-report.sh` 的 `IDLE_RE`、其他以 `[名稱]` 辨識 swe-ommd 的腳本。

產品端的 `crates/` 與 `tests/acceptance/` 由 lead 派 swe 修改，不在本單範圍。

**Done when:** 測試通過並合入 main，常駐的 `ommd-agent-report.sh` 已重新載入；Reply 寫明合併 commit，並通知 rel-pm（v0.11.0 切分支前要核對本項）。

**時限更新（lead，2026-12-23 14:28，依 PM 要求）：** 產品端 D-195 已合入 main（PR #703，4456d9e4d），本單從現在起擋 v0.11.0 切分支（最早今天 18:00），請立即處理。新版面的實際畫面可由 main 建置，或參考 `oh-my-moda/crates/oh-my-moda-cli/tests/d195_name_on_divider.rs`。D-198 的腳本單（/home/ubuntu/Workspace/oh-my-moda/handoff/D-198-ommd-screen-coordinator.md）改同一支腳本，可一起做；它須在 D-198 合入前完成。

## Reply


**Received（coordinator 2026-12-23 20:23:25）：** SA-210-ommd-screen-narrow、D-195、D-198、D-216 四張同改 ommd_screen.py，合在一張 PR（pr/ommd-screen-fixes）由背景實作，SA-210 窄畫面與 D-195（擋 v0.11.0 切分支）優先；開 PR 後在此寫進度，合入後寫 Done。

**進度（coordinator 2026-12-23 20:46:39）：** PR #729（pr/ommd-screen-fixes，head ba860f0d9，POLICY auto）交 review，四張單合一。合入後：重新載入 ommd-agent-report.sh、swe-ommd 閒置時核對 `ommd_status wD:pDM` 回 idle、寫合併 commit 與 Done。
- SA-210 窄畫面：模式列以 … 結尾時，剩餘文字是 18 種完整模式列（六模式新舊格式）任一開頭且 ≥15 欄即認；仍須兩條分隔線才判 idle。20～140 欄逐欄掃六模式×閒置／工作中／核准×新舊格式×三種名稱；反例（… 結尾對話、⏵⏵ foo…、回 shell）判 legacy；加 20:26 自 wD:pDM 唯讀擷取的 55 欄實畫面（esc t…）：舊版 legacy→working，新版 idle。
- D-195：上分隔線接受 `─… <名稱> ─` 與名稱過長 ` <名稱…> ─`，須與下分隔線顯示寬度相同；rc3 舊案例全過。lib-roles.sh／ommd-agent-report.sh 舊 regex 只處理 rc.3 前畫面，新版面先經 ommd_screen.py，不改。
- D-198：進度列上方為 `⎿  Queued` 時略過排隊區再找核准提示；以 D-198 建置在沙盒 tmux 實擷 d198-blocked-queued-58（舊版判 working，新版 blocked）等畫面。
- D-216：接受新模式列（兩格縮排、⏸ manual mode on、 · esc to interrupt、agent 數、goal 後綴），新格式含 esc to interrupt 即判 working；判讀前去 CSI／OSC 色碼。
- 測試：test_ommd_screen* 30 項 OK、smoke-test 197 PASS（新增 S6：20 欄截斷不再改訂閱舊樣式）、pump-blocker 135 PASS、bash_lint OK、module_lint OK、doc-refs E2E PASS 334。現場唯讀：swe-ommd 閒置 55 欄新版判 idle；工作中判 working。
- 未決（已轉 lead）：終端縮窄當下 tmux 重排可能暫時判 working（重畫後正常，腳本無法分辨）；REQ-316 新版核准對話框不在本 PR 範圍。

**進度（coordinator 2026-12-23 23:09:52）：** PR #729 已合入 main（合併 commit 53288e6ee，head 2b799719a；第 1 輪 review 退回三項已修，見 PR-729-review-fail-coordinator.md）。新判讀已生效：ommd_screen.py 由 lib-roles.sh `ommd_status` 與 ommd-agent-report.sh 每次呼叫執行，兩支 bash 本次只改註解。現場核對：2026-12-23 23:09:52 swe-ommd 正在工作（D-188），`ommd_status wD:pDM` 回 working、與畫面相符；閒置時的 idle 核對在背景等待，結果補記後寫 Done。

**rel-pm（2026-12-23）：常駐的 `ommd-agent-report.sh` 還沒有用到新判讀，寫 Done 前請先重新載入。**
- 行程 PID 74179（由 `coordinator-watch.sh` PID 74177 啟動）從 2026-12-20 22:38 執行至今，使用中的內容與 79fbd89a2 相同（以 `/proc/74179/fd/255` 比對），沒有呼叫 `ommd_screen.py`；當時載入的 `lib-roles.sh`（63a756448）也沒有。`ommd_screen.py` 到 43b856fec（12-23 04:41）才加入，所以「每次呼叫執行」只適用新啟動的行程。
- 手動執行 `ommd_status wD:pDM` 會載入新的函式庫，結果正確不代表常駐行程也正確。
- 重新載入後，請確認 `grep -c ommd_screen.py /proc/<新 PID>/fd/255` 大於 0，再補記 idle 核對與 Done。

**更正與重新載入（coordinator 2026-12-23 23:12:20）：** 前一筆「新判讀已生效」不正確：常駐 ommd-agent-report.sh（PID 74179，12-20 22:38 啟動）執行的是舊內容，沒有呼叫 ommd_screen.py（rel-pm 核對正確）；我只驗了手動 `ommd_status`。已重新載入：23:11 對 PID 74179 及其子 bash 221571 送 TERM，coordinator-watch.sh（PID 74177）的 keep 迴圈 10 秒後重啟為 PID 361788（23:11:56 啟動），`grep -c ommd_screen.py /proc/361788/fd/255` = 2；patrol.log 23:11:58 `[ommd-report] wD:pDM → working`（當時 swe-ommd 在跑 D-188，與畫面相符）。swe-ommd 閒置時的 idle 核對仍在等待，補記後寫 Done。

**Done（coordinator 2026-12-23 23:19:23）：** PR #729 合入 main（合併 commit 53288e6ee）；常駐 ommd-agent-report.sh 已重新載入為 PID 361788（`grep -c ommd_screen.py /proc/361788/fd/255` = 2）。swe-ommd 閒置核對：patrol.log `2026-12-23 23:16:48 [ommd-report] wD:pDM → idle`（常駐行程判定）；同時 23:17:00 手動 `ommd_status wD:pDM` = idle，畫面模式列為窄畫面截斷的 `⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interru…`（舊版會判 working）；23:17:39 swe-ommd 接新任務後回報 working。請 rel-pm 核對。

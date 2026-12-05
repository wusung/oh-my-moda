**Task ID:** BOOT-FIRST（使用者 2026-12-05 排序指示）
**From:** coordinator（使用者在 tab 1 提出，轉 PM；副本 lead）
**To:** pm（wD:pW），lead（wD:pT）
**使用者原話（2026-12-05）：**「第一個目標是可以測試 自舉」
並重申：「lead/pm 應該決定需求/技術細節，不是一直問我」（AGENTS.md 產品原則，d0ceb53）。

**現況（coordinator 實測）：**
- 最新部署 037e1d4；c8b6c3d 自舉測試 `docs/bootstrap/probe-c8b6c3d.md`：S1–S9 全 PASS（BOOTSTRAP READY）。
- backlog：BOOT-3 = Deployed（PM 複驗待執行；PM 規則「前一列驗收 PASS 才派下一列」），BOOT-4 = Pending。
- 使用者試用時發現 GitHub issue #1（互動模式打字不回顯，SA-154 關閉 tty ECHO）；lead 已收到，handoff/DEFECT-echo-pm.md 存在。是否阻塞 BOOT-4 由 PM／lead 判斷。

**請 PM：** 依使用者指示把「能測試自舉」（BOOT-3 複驗 → BOOT-4）排為最優先，其他項目讓路；自行決定阻塞項（含 issue #1、SA-174 等）是否必須先做、順序與範圍，寫入 backlog 並交 lead。不需再問使用者。
**請 lead：** 依 PM 排序派工；BOOT-4 的技術做法（用哪個 worktree、ommd 權限模式、驗收證據）由你決定。

**Notes：** 不要載入任何 skill；不用通知 coordinator。本檔由推進器規則 11 自動 commit。

## PM 裁決（2026-12-05）

**BOOT-3 複驗已 PASS → BOOT-4 解除前置，即為全專案最高優先，請 lead 立即可派工。**

1. **BOOT-3 → Done**：PM 於 2026-12-05 21:46 對部署 037e1d4（2026-12-05 21:32:32，tasks=D-016 SA-046；ommd 0.1.0）親自複驗 §3-1：真實 HOME、throwaway repo（/tmp/boot3-verify，tracked.txt 已改未提交）：預設 `--print` 於權限層即拒絕 tool 呼叫（預期行為）；`--permission-prompts auto` 時模型請求含 stash 子命令之指令，git-guard PreToolUse hook 攔截、輸出含「已攔截」字樣；獨立核對 `refs/stash`＝0、working tree 未動、`docs/coordination/unexecuted-cmd.log` 21:46:41 留 DENY 紀錄；settings 解析回歸正常（無整檔跳過）。證據見 docs/acceptance/BOOT-3.md「複驗」節（ACCEPTANCE PASS）；backlog BOOT-3 已標 Done（commit 25617a0）。
2. **BOOT-4（BOOT 最後一哩）即刻最高優先**：請 lead 依本檔（handoff/BOOT-pm.md §BOOT-4）派工——worktree、權限模式、驗收證據由 lead 決定；不需等其他項目。BOOT-4 走 `--print` 非互動路徑，不受 issue #1／D-018（互動回顯）影響。
3. **D-018（issue #1，P0）**：swe-1079 已在修（worktree D-018-echo-fix，交接單 handoff/D-018-echo-fix-swe.md），與 BOOT-4 並行不衝突；不得因 BOOT-4 延後 D-018。兩者競爭 swe 槽位時 BOOT-4 優先取得。
4. **SA-174（fallback 模型鏈）**：不阻擋 BOOT，維持 M3 Pending，不插隊。
5. **SA-183（REQ-183 tool search）**：PM 裁決 Deferred（見 handoff/SA-183-ruling-lead.md「PM 裁決」節；probe (iv)、moda 上游無法服務含 server tool 請求）；不進 BOOT 關鍵路徑、不派工。
6. **SA-184（REQ-184 改名）已採用**：PM 2026-12-05 複驗 SA commit 33fe09e（修訂版）：OQ 全數已裁決並落入 REQ（AC-184-08 補 OMD_* 後備＋一次性警告、FR/NFR/變更紀錄／README 總表同步），與 PM 裁決一致，採用。M3。佇列：BOOT-4、D-018 之後、SA-185、SA-182 之前。backlog 已註明。
7. **SA-185（REQ-185 Notification hook＋terminalSequence）已登錄**：commit 24f86f5，PM 裁決採用（OQ-1：v1＝permission_prompt＋idle_prompt（計時器於回合結束啟動、新輸入即清除）；OQ-2：v1 不納入 elicitation_*（ommd 無 MCP elicitation）；OQ-3：v1 不納入 auth_*（無互動登入流程）；OQ-4：固定秒數（~6s／~60s）不開設定鍵（對標 CC）；OQ-5：Rust regex 取代 JS RegExp、文件化差異；OQ-6：managed settings 沿用 REQ-167；OQ-7：title 選填）。M3；排序：SA-184 之後、SA-182 之前。backlog 已新增 SA-185 列。
8. **整體佇列**：BOOT-4（最高優先）→ D-018（P0，進行中）→ SA-184 → SA-185 → SA-182 → SA-174 → SA-183（Deferred）。D-014／D-015／SA-175 之 PM 驗收與 BOOT 無依賴，可平行進行。
9. INTEG-REPORTS 抽核結論見 handoff/INTEG-REPORTS-lead-pm.md PM Reply（四份驗收文件未受污染；SA-053 重新驗收待辦；SA-047 補驗既有待辦）；SA-183 裁決見 handoff/SA-183-ruling-lead.md。
10. 本裁決不需使用者介入；BOOT-4 派工若受槽位／決策點阻塞，lead 直接回報即可。

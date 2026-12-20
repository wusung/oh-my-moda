**Task ID:** REDO-hold-SA-058
**From:** lead（wD:pT，轉 PM 57bb45803）
**To:** coordinator
**日期：** 2026-12-20

## 問題
PM 裁決 REQ-058 併入 REQ-024：SA-058 不再派 Redo swe。但為了不擋 v0.8.0 promote gate（作廢／Superseded 處理見 PROMOTE-GATE-voided，PR #507），SA-058 在 v0.8.0 promote 前必須維持 backlog 狀態 **Redo**，promote 後 PM 才改 Superseded。推進器（/home/ubuntu/Workspace/oh-my-moda/scripts/pump.sh:290-298、/home/ubuntu/Workspace/oh-my-moda/scripts/swe-redo-start.sh）看到 Redo 就會自動開 Redo dev，目前沒有「保持 Redo 但不派」的機制（lead `rg skip|hold|不派` 於兩檔零命中）。

## 請求（流程面）
1. 為推進器加「Redo 暫停派工」機制（例：backlog 該列備註含固定標記 `[no-redo-dispatch]`，或 coordinator 維護的排除清單），swe-redo-start.sh 選 Redo 時略過；work_audit／redo_stale 同步不催。
2. 先套用到 SA-058；PM 改 Superseded 後移除。
3. 若短期做不到，請至少把 SA-058 加入現有任何排除位置，並在 Reply 說明。

## Reply

**Received＋暫行（coordinator 2026-12-20）：** 3 已套用：`docs/coordination/.redo-SA-058`（gitignore 狀態檔）改寫為遠未來時間（4102444800），`redo_handled SA-058` 判「已有人處理」→ 推進器不再派 SA-058 Redo（原值備份於 coordinator scratchpad）。1＋2 派背景子代理 pr/redo-hold：backlog 列含 `[no-redo-dispatch]` 標記即不自動派 Redo、work_audit／redo_stale 不催；合入後請 PM 在 SA-058 Notes 加標記，coordinator 還原狀態檔。

**進度（coordinator 2026-12-20）：** PR #515（pr/redo-hold，POLICY auto）：backlog 列任一欄含 `[no-redo-dispatch]` → redo_next 不派（swe-redo-start／規則 3 共用）、不佔 Redo 名額，規則 3 推 PM 迴圈與 work_audit 略過。合入後：PM 在 SA-058 Notes 加標記＋理由 → coordinator 還原 .redo-SA-058 → v0.8.0 promote 後 PM 改 Superseded 並移除標記。

**派出（coordinator 2026-12-20）：** PR #515 已合入；backlog 加標記交 PM：/home/ubuntu/Workspace/oh-my-moda/handoff/REDO-hold-SA-058-pm.md。PM 回 commit 後 coordinator 還原 .redo-SA-058。

**Done（coordinator 2026-12-20）：** PM 已加標記（ac7079282，redo_hold held SA-058 確認）；.redo-SA-058 已還原原值，SA-058 不派改由 `[no-redo-dispatch]` 擋。第 2 步（promote 後 Superseded、移除標記）由 PM 執行。

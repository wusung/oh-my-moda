**Task ID:** V0110-regress-scripts
**標題：** v0.11.0 rc 回歸前改寫 11 支驗收腳本
**From:** lead
**To:** qa（wD:p2W6）
**Background:** 你在 /home/ubuntu/Workspace/oh-my-moda/handoff/QA-FOLLOWUP2-20261223-qa.md 檔尾（384c04ad5）的結論，lead 驗收通過：76 支都沒有停在信任對話框，新增的 FAIL 都有對照或探針佐證。下列 11 支的期待值仍是舊行為，不改會在 v0.11.0 的每個 rc 被當成新失敗。最早今天 18:00 切 v0.11.0 分支。

**範圍（依此順序，前 6 支優先）：**

| 腳本 | 要改的條 | 改法 |
|---|---|---|
| D-137 | 2a、2d、3-user、3-managed、3-custom | stub 改呼叫 `mcp__<server>__<tool>`（SA-305） |
| D-079 | 6a、6b、7g | 同上 |
| D-086 | 2a、3c | 同上 |
| D-095 | 2/fs、2/mcp、2/-p、3/Agent、3/glob、3/grep、3/read、3/todowrite | 改用仍存在的工具名稱；被 deny 時接受 `No such tool available`，並保留「工具沒有執行」的斷言。`fs` 改為確認它不存在（D-182） |
| D-122 | 12 項 | 改為檢查分則送出的 user／assistant 歷史，內容與順序都要比對（D-077） |
| D-096 | 5 | 已信任：專案層、local 層的 `permissions.allow` 在 safe mode 生效；未信任：不生效並印出 `Ignoring … permissions.allow`。互動模式也補測一次 |
| SA-272 | 3 | 改為確認工具沒有提供給模型，且 server 沒有收到呼叫 |
| D-164 | 5、3l | 5 同 D-137。3l 改為斷言外部檔不變，且檔案只出現在 scratchpad 內 |
| SA-172 | 7、14 | 拒絕訊息比對正規化後的路徑；「有擋下、檔案不變」的斷言不變 |
| D-083 | 1-refused、1-silent | 依 D-106 的重試調整：優先以 `docs/usage.md` 記載的設定降低重試次數，沒有才放寬等待時限 |
| SA-175 | 10a | 同 D-083 |

**規則：**
1. **新舊版本都要能用。** 同一份腳本也會跑 v0.10.0 的 rc。行為因版本不同時，依 `ommd --version` 或工具清單選擇期待值；不可把新舊兩種結果都當成 PASS，否則 v0.11.0 退回舊行為時測不出來。
2. 不刪除、不放寬原本的安全斷言（沒有執行、檔案不變、金鑰沒有外洩）。確實不再適用的條目改為 SKIP 並寫明理由。
3. D-096 #5 的預期已在 PM 2026-12-23 移入 D-114 的範圍內；PM 若有不同裁決，以 PM 為準。
4. `docs/coordination/.regress.lock` 被持有時，不提交 `docs/acceptance/` 的腳本，等它釋放。

**Steps（每步貼真實輸出）：**
1. 用 Bash 查 `.regress.lock` 的狀態，並列出 11 支腳本的絕對路徑。
2. 用 Edit 改腳本；改完一支先跑 `bash -n`。
3. 用 Bash 在隔離 HOME 與網路下各跑兩次：#693 的產物（`/home/ubuntu/Workspace/ommd-sandbox/d114/bin/ommd`）與 v0.10.0-rc.6（`~/.cargo/bin/ommd`，只讀取執行，不覆蓋）。並行最多 3 支，依負載調低；兩個執行檔的 FAIL 條都要逐條說明。
4. 每支腳本對改過的條目做一次反向驗證：以另一版本的行為或改壞 stub，確認會 FAIL。
5. 用 Bash 以 pathspec commit，每次只含自己的檔案。
6. 用 Edit 在本單 Reply 寫每支的 PASS／FAIL／SKIP、反向驗證結果、log 路徑與 commit，最後一行寫 `**Done：** <hash>`。

**限制：** 隔離 HOME、127.0.0.1 假端點、假金鑰；沙盒外執行 `ommd` 先設 `OMMD_TMPDIR=/dev/null`；不在真實 HOME 執行 `ommd purge`；不改真實的 `~/.config/ommd/trusted-folders`；不編輯 `REGRESS-*-triage.md`；測試在前景分段執行，每段 10 分鐘以內。
**Done when：** 前 6 支完成先通知 lead（wD:pT）一次，全部完成再通知 lead 與 pm（wD:pW）。#693 新版本的 5 支抽查另行通知，屆時優先做抽查。

## Reply

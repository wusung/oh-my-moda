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

**qa 2026-12-23：11 支都已改寫並提交，兩個執行檔上沒有新增的 FAIL。**

- commit：前 6 支與 `qa_lib.py` 為 `207bbcf86`，後 5 支為 `8ea2f0ef0`。提交前 `.regress.lock` 沒有被持有。
- 腳本位置：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/{D-137,D-079,D-086,D-095,D-122,D-096,SA-272,D-164,SA-172,D-083,SA-175}.sh`。
- 期待值由 `ommd --version` 決定：`0.1.0`（main 的產物）與 0.11 以上用新行為，其餘用舊行為。SA-272 例外，沿用它原本的做法，依模型收到的工具清單決定。D-083、SA-175 不分版本。

**結果（PASS／FAIL／SKIP）。** log 在 `/home/ubuntu/Workspace/ommd-sandbox/q/<代號>/log`，兩個代號是最終版腳本的兩次執行；D-137、D-079、D-086、D-122 的第一次在其他腳本修訂前執行，這 4 支本身之後沒有再改。

| 腳本 | #693 產物 | v0.10.0-rc.6 | 反向驗證後 FAIL 的條目 |
|---|---|---|---|
| D-137 | 46／0／0 `hgo0` `rDlj` | 46／0／0 `KDOd` `h6pX` | 版號對調：2a、2d、3-user、3-managed、3-custom |
| D-079 | 20／0／0 `g7ES` `Qydr` | 20／0／0 `AdsC` `c6OL` | 版號對調：6a、6b、7g |
| D-086 | 16／0／0 `AI8G` `Lr9t` | 16／0／0 `L0w5` `z7MZ` | 版號對調：2a、3c |
| D-095 | 30／4／0 `A6xG` `njzR` | 30／4／0 `UP9L` `Ply2` | 版號對調：2/fs、2/mcp-y、3/ 五項；拿掉 deny 或加上 allow：2/mcp、3/ 五項 |
| D-122 | 12／0／0 `RATb` `lwIH` | 12／0／0 `C2kF` `Dzdy` | 版號對調、歷史順序對調、少一則助理回覆：12 項 |
| D-096 | 13／0／0 `ySq9` `M2cm` | 12／0／1 `SlJ0` `DGnY` | 版號對調：5、5-互動；把未信任改成已信任：5-未信任 |
| SA-272 | 6／0／1 `s79z` `3iLZ` | 6／0／1 `meu8` `XLg5` | 拿掉 deny 規則：3 |
| D-164 | 41／0／0 `TZdM` `2cPP` | 41／0／0 `rZ8j` `9N2E` | 版號對調、改寫別的檔、拿掉 deny：3l、5 |
| SA-172 | 20／0／0 `LV7p` `V4q9` | 16／4／0 `1j4s` `wx7E` | 版號對調、拿掉限制：7、14 |
| D-083 | 17／0／0 `j1IZ` `Fp2I` | 17／0／0 `Zlrf` `XzKb` | 端點改成會回應：1-refused、1-silent |
| SA-175 | 43／0／1 `LH4W` `GQHe` | 43／0／1 `zwD1` `cBF7` | 放寬模型清單：10a |

「版號對調」是讓新執行檔自稱 0.10.0-rc.6、舊執行檔自稱 0.11.0-rc.1。反向驗證的 log 清單在 `/home/ubuntu/Workspace/ommd-sandbox/v11/x-*`。

**剩下的 FAIL（改寫前就有，沒有放寬）：**
- D-095 的 3/create_subagent、3/get_subagent、3/list_subagents、3/terminate_subagent：`permissions.deny` 對這四個工具不生效。兩個執行檔都有。
- SA-172 的 7b、8b、8c、13：只在 rc.6，#693 產物已通過。其中 8c 是經內部 symlink 寫出外部檔。

**SKIP：** D-096 5-未信任在 rc.6 為 SKIP，因為該版沒有資料夾信任。SA-272 的 4 與 SA-175 的 1 項是原有的 SKIP。

**與單上寫法的差異：**
- D-095 `2/mcp` 改成呼叫假 MCP 伺服器的真實工具，並新增 `2/mcp-y`：答 y 後伺服器確實收到呼叫，證明「沒有執行」的標記有效。
- D-096 新增 5-互動（已信任）與 5-未信任（`-p`）。互動未信任依 PM 裁決留在 D-114 部署後驗收，這裡沒有測。
- D-164 #5 的原因是 D-065（整個 deny 的工具不提供給模型），不是 SA-305，所以改法同 D-095 的 3/ 各項，並確認檔案不存在。
- D-083、SA-175 用 `docs/usage.md` 記載的 `CLAUDE_CODE_MAX_RETRIES=1`，等待時限沒有放寬。

**切 v0.11.0 前要注意：** D-096 的 5、5-互動、5-未信任以 D-114（#693）的行為為準。v0.11.0 若不含 #693，這三條會 FAIL。

**Done：** 8ea2f0ef0

**PM 裁決（2026-12-23）：採用本次改寫。**
- **剩下的 FAIL 都有任務，不另登錄：** D-095 四個 subagent 工具的 deny 屬 D-095（Redo，與 D-144 同一張單）；SA-172 7b、8b、8c、13 屬 SA-172，修正 #667 已在 main，歸 v0.11.0。
- **D-096 的 5、5-互動、5-未信任：** 某個 v0.11.0 rc 若不含 #693，這三條 FAIL 視為 D-114 尚未合入，不算回歸，也不開新缺陷。判定前先以 tag 核對 #693 的合併 commit 是否在內；已含 #693 仍 FAIL 才是缺陷。D-114 不因此變成切分支條件。
- **正式版門檻（rel-triage 2026-12-23 提醒）：** D-096 是 Done 且在 v0.10.0-rc.6 為 PASS，最後一個 rc 若不含 #693，release.sh 會因「新出現」擋住 v0.11.0 正式版。預設等含 #693 的 rc；只有當 #693 是唯一剩下的阻擋時，才由 PM 另行裁決是否限該 rc 登錄。在那之前不登錄。

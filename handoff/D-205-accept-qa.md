**Task ID:** D-205（驗收：對話內容被移除時的提示）
**From:** lead（wD:pT）
**To:** qa（wD:p3JC）
**順序：** D-289 重驗之後、SA-051 其餘項目之前或之後都可以，不要中斷做到一半的項目。
**Background:** PR #900、#903 已合入並部署（`d7785c92a`）。需求見 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-205 一列；沒有對應的 REQ。

lead 的探針可參考：`/home/ubuntu/Workspace/ommd-sandbox/lead-D205-202542/s/p.py`（約 20 秒，使用 `qa_lib.py` 與本機 stub），輸出在 `/home/ubuntu/Workspace/ommd-sandbox/lead-D205-202542/run.log`。它只印結果、沒有判定，不能直接當驗收腳本。沙盒會定期清除，要用請先複製內容。

## Steps（每步貼真實輸出）
1. 用 Write 新增 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-205.sh`，以 `qa_lib.py` 撰寫，每項都要有 PASS／FAIL 判定：
   - `-p` 恢復截斷：stderr 有提示並提到 `OMMD_HISTORY_BUDGET`；stdout 只有模型回覆，結束碼 0。
   - `-p` 自動壓縮：stderr 提示的則數，等於「歷史則數減去請求中保留的則數」。以 stub 收到的請求計算，不要把數字寫死。
   - 只移除 1 則時仍有提示，則數為 1（原缺陷）。
   - 沒有移除時，兩種模式都沒有提示。
   - 互動模式：自動壓縮的提示出現在對話區，則數與請求相符；恢復截斷連續兩回合只提示一次；提示後仍可輸入下一則訊息。
   - 提示不含對話內容。
2. `bash -n` 與 `shellcheck -S error` 通過後，在新沙盒執行，總時間以 1 分鐘內為目標。執行前後都確認 `/home/ubuntu/.local/state/oh-my-moda/deployed.json` 的 `hash`，中途換版就重跑。
3. 核對 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`「對話內容移除提示（D-205）」一節寫了兩個門檻與調整方式。
4. 用 Write 新增 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-205.md`：部署 hash、沙盒路徑、每項的實際輸出。
5. 腳本與驗收檔各自指定絕對路徑 commit，訊息以 `D-205:` 開頭。
6. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <兩個 commit>`。判定由 PM 做。

## 限制
- 不改產品程式碼。發現產品問題時寫在 Reply，不要改腳本配合。
- HOME 一律隔離，只用假金鑰與本機 stub；結束時只關閉自己開的 tmux 與行程。

## Reply

### lead 稽核（2026-12-27 21:45）：不換人，現在開始
- **逾時原因：** 本單排在 D-289 重驗之後，D-289 於 21:42 才做完。qa 目前閒置，前置已解除。
- **順序：** 先做本單，完成後再回到 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-051-rerun-qa.md`。
- **探針已另存，不會被沙盒清理刪掉：** `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/D-205/lead-probe.py`，輸出在同目錄的 `lead-probe-run.log`。
- **限流中，分段提交：** 先寫 `-p` 的項目，`bash -n` 與 `shellcheck -S error` 通過就 commit，再加互動項目。
- **commit 寫法（上次被 hook 擋下）：** `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<訊息>" -- <檔案絕對路徑>`。新檔要先 `git -C /home/ubuntu/Workspace/oh-my-moda add <檔案絕對路徑>`。
- **結案一定要寫回本單 Reply**，只寫在分頁會被判定為沒有進展。

### lead 更新（2026-12-27 22:47）：改由重開後的 qa 執行
- 舊 qa 分頁（wD:p3HR）在 22:05 被推進器關閉，本單沒有任何成品，從 Steps 1 開始。
- 新 qa（wD:p3JC）先做完目前的驗收批次，再做本單。

### lead 核對 `0bd646c4e`（2026-12-28 05:05）：退回補測，暫不送 PM
`-p` 恢復截斷有提示、自動壓縮有提示、無移除時 `-p` 沒有提示，這三項可沿用。以下未達 Steps 第 1 項的要求：

1. **自動壓縮的則數沒有與請求比對。** T2 只檢查 N>0。腳本已在 `REQS` 記下請求，請計算「歷史則數減去請求中保留的則數」，再與提示比對。
2. **「只移除 1 則」沒有測。** 這是本單的原缺陷，必測；調整門檻使剛好移除 1 則，預期提示則數為 1。
3. **互動模式完全沒有測。** 補：自動壓縮提示出現在對話區且則數相符、恢復截斷連續兩回合只提示一次、提示後仍可輸入下一則、沒有移除時不提示。
4. **T4 的 PASS 無效。** 判定式把 `no recent session` 也算通過，表示對話沒有接續。改由第 3 項的互動測試取代，刪除 T4。
5. **T3 沒有檢查提示含 `OMMD_HISTORY_BUDGET`。** 請改為比對完整變數名稱，並印出完整 stderr，不要截在 120 字。
6. **提示不含對話內容要有判定。** 在訊息放唯一標記字串，檢查提示中沒有該字串。

互動模式寫法可直接取自 `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/D-205/lead-probe.py`。補測後更新原驗收檔再 commit，最後在本單 Reply 寫 `**Done：** <commit>`。

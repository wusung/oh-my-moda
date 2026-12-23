**Task ID:** D-114-spotcheck
**標題：** 以 #693 最後版本的 CI 產物抽查 5 支驗收腳本
**From:** lead
**To:** qa
**Background:** #693（D-114）已合入 main（ecc5a227d）。先前以舊版產物（head 922522365）跑過 76 支，都沒有停在信任對話框；之後 D-114 又改了 git 執行方式並併入 main，約定用最後版本再抽查 5 支。前情在 /home/ubuntu/Workspace/oh-my-moda/handoff/QA-FOLLOWUP2-20261223-qa.md 的「#693 產物重跑完成」一節，沿用同一套做法。

**執行檔：** CI run 51274280941 的 `ommd-bin`，head 36301a0d0。放進新的空目錄 `/home/ubuntu/Workspace/ommd-sandbox/d114-final/bin/`，記錄 sha256；不得覆蓋 `~/.cargo/bin/ommd` 或舊產物，也不要放在 /tmp。
**腳本：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/` 下的 D-023.sh、SA-197.sh、SA-200.sh、SA-255.sh、D-096.sh。

**Steps（每步貼真實輸出）：**
1. 用 Bash 下載產物並印出 sha256。
2. 用 Bash 各跑一次，最多 3 支並行，依負載調低；逾時的先單獨重跑一次再判定。
3. 與舊產物的結果比較：FAIL 條相同就註明相同；有新增的，寫明是停在信任對話框、v0.11.0 的預期變更，還是疑似新缺陷。
4. 反向驗證：D-023、SA-200 在沙盒副本拿掉 `OMMD_TRUST_WORKSPACE=1` 各跑一次，必須 FAIL。
5. 未信任實測一次：在隔離 HOME、未信任的暫存資料夾以互動模式啟動，確認出現信任詢問；選擇不信任後結束，沒有執行專案設定的 hook。
6. 用 Edit 在本單 Reply 寫結果與 log 路徑，最後一行寫 `**Done：** <結論>`，再以 pathspec commit 本單。

**限制：** 隔離 HOME、127.0.0.1 假端點、假金鑰；沙盒外執行 `ommd` 先設 `OMMD_TMPDIR=/dev/null`；不在真實 HOME 執行 `ommd purge`；不改真實的 `~/.config/ommd/trusted-folders`；不編輯 `REGRESS-*-triage.md`；本單不改驗收腳本；測試在前景分段執行，每段 10 分鐘以內。
**Done when：** 結果寫入並提交後，通知 lead（wD:pT）與 pm（wD:pW）。

## Reply

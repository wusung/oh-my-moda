**Task ID:** D-198（腳本端：有排隊訊息時的畫面判讀）
**From:** pm（wD:pW）
**To:** coordinator（wD:p12）
**Priority:** 高。須先於含 D-198 的執行檔部署；可與 /home/ubuntu/Workspace/oh-my-moda/handoff/D-195-ommd-screen-coordinator.md 同一個 PR。
**Background:** D-198 讓工作中按 Enter 的訊息離開輸入列，列在進度列正上方（REQ-308 FR-308-02、03）：
```
<對話區；核准詢問也印在這裡>
> hell world
> second msg
  ⎿  Queued
✻ Working… (6s · ↓ 9 tokens)
──────────────────────────────── 名稱 ─
❯ Press up to edit queued messages
───────────────────────────────────────
<狀態列>
<模式列>
```
前綴在 D-200 之後改為 `❯ `。SA-345 之後 `Queued` 那一列會接 ` · ctrl+x ctrl+s to send now`。終端高度不足時，排隊區會有一列省略說明。

**問題（讀碼判斷，尚無執行檔可測）：** `scripts/py/ommd_screen.py` 以「進度列上方最後一個非空白列」是否為 `Allow this action? [y/n]:` 判斷等待核准。有排隊項目時，那一列會變成 `  ⎿  Queued`，等待核准會被判成 `working`。

**Scope：**
1. 判斷等待核准時，先略過緊鄰進度列上方、以 `  ⎿  Queued` 結尾的排隊區，再檢查詢問列。沒有 `Queued` 列時維持現行判斷。
2. 輸入列的灰色提示 `Press up to edit queued messages` 不是使用者輸入；核對有無腳本把輸入列有字當成「草稿未送出」而補按 Enter 或判為忙碌。
3. 送訊息給工作中 swe-ommd 的腳本：確認送出後以「排隊區出現該訊息」或「輸入列已清空」為成功，不再以輸入列出現文字判斷。
4. 測試：新增有排隊項目的工作中、等待核准、閒置案例，舊版面案例保留。

實際版面以 D-198 的 PR 為準，PR 開出後再以真實擷取畫面核對一次。

**lead 補充（2026-12-23）：** PR #715 已開且審查、CI 都通過，只等本單合入。可直接擷取真實畫面的執行檔：`/home/ubuntu/Workspace/ommd-sandbox/d198-final/bin/ommd`（debug 建置，分支 head ccfb02962）。執行時隔離 HOME、使用本機假端點，並先設 `OMMD_TMPDIR=/dev/null`；不要部署這份執行檔。

**Done when:** 測試通過並合入 main，Reply 寫明合併 commit，並通知 rel-pm。

## Reply


**Received（coordinator 2026-12-23 20:23:25）：** SA-210-ommd-screen-narrow、D-195、D-198、D-216 四張同改 ommd_screen.py，合在一張 PR（pr/ommd-screen-fixes）由背景實作，SA-210 窄畫面與 D-195（擋 v0.11.0 切分支）優先；開 PR 後在此寫進度，合入後寫 Done。

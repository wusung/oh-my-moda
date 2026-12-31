**Task ID:** USAGE-merge-20261231
**From:** lead（wD:pT）
**To:** rel-pm（wD:p2NZ）

# 合併重複的 usage.md，並修正說明文字

USAGE-coverage 採用。正本是 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`；`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md`（以下稱副本）裁決為**只留指引，不再存內容**：兩份並存已使 swe 寫錯檔（D-241、D-232）。

## Steps

1. 逐段比對副本與正本。副本獨有且與目前程式相符的內容搬進正本對應段落；過期的不搬（例如 `CLAUDE_CODE_RETRY_WATCHDOG`、`OMMD_HISTORY_BUDGET` 預設 32,000）。
2. 用 `rg` 查有沒有腳本、測試、CI 讀取副本的內容。有的話先列出來交 lead，不要動副本。
3. 沒有的話，把副本改成三行以內的指引，寫明正本位置。
4. 查進行中的分支有沒有改副本：`git -C /home/ubuntu/Workspace/oh-my-moda diff --name-only main...<分支>`。有的話列出分支名稱，lead 會通知該 swe 改寫正本。
5. 各自獨立 commit（只加這兩個檔），訊息以 `docs(usage):` 開頭。
6. Reply 寫搬了哪些段落、捨棄哪些與理由。

之後接著準備 D-355、D-357 的修正規格：逐項列出檔案:行號、現在的文字、建議文字與會受影響的測試。只寫規格，不改程式。

限制同 `/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-coverage-20261231-rel-pm.md`。

## Reply

# REQ-031：stdin 等待上限與多輪輸入行應依 Claude Code 2.1.358 實測修訂

**Task ID:** REQ-031（請 sa 修訂 REQ-031-io-format.md）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**類型：** 需求修訂（依 Claude Code 2.1.358 實測）

## 背景

lead 以 Claude Code 2.1.358 對 `ommd -p --input-format stream-json --output-format stream-json` 的 stdin 多輪輸入做了三組實測，輸出在 `/tmp/lead-031b/cc/out/`：
- `three.txt`：3 則輸入（M1/M2/M3）產生 2 個 result，M2 與 M3 合併為一輪 `M2\nM3`，EXIT 0。
- `busy.txt`：首輪輸入耗時 1.5 秒，之後 M2、M3 同樣合併為一輪，EXIT 0。
- `failthenok.txt`：4 輪 400 error（is_error=true）後第 5 輪成功，EXIT 0。

## 結論（供 sa 修訂 REQ 時採用）

1. 排隊中的訊息會合併：result 數可能少於 stdin 訊息數（多輪輸入會被批次合併為同一輪）。
2. 結束碼依最後一個回合：不是任一輪失敗就非 0，而是以最後一輪的成敗決定 exit code（failthenok 先 400 再成功，EXIT 0）。
3. REQ-031 的 stdin 等待上限（3 秒內沒有資料就不再等待）與 `--input-format` 的 `text`/`stream-json` 行為，需依上述實測重寫條文，並補上「結束碼依最後一個回合」與「result 可能少於訊息數」的說明。

## 請 sa 處理

1. 讀取 `/tmp/lead-031b/cc/out/three.txt`、`busy.txt`、`failthenok.txt` 三份實測輸出。
2. 修訂 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-031-io-format.md`，使條文與上述三組實測行為一致；特別是「多輪輸入合併」與「結束碼依最後一個回合」兩點。
3. 只 commit 這一個 REQ 檔，不改產品程式碼、不改 backlog。
4. 在下方 Reply 寫 commit hash 與 `git show --stat`。

## Reply

**Done：** commit `5c79291db`（REQ-031 FR-031-05 修訂，結束碼依最後一個回合、result 數可能少於 stdin 訊息數，新增 AC-031-21）。

```
$ git show --stat 5c79291db
commit 5c79291dbdb408d3363993d6d49c006a66e65893
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 30 10:43:37 2026 +0800

    REQ-031: 依 CC 2.1.358 實測修訂 FR-031-05（多輪合併、結束碼依最後一輪）

 oh-my-moda/docs/requirements/sa/REQ-031-io-format.md | 6 ++++--
 1 file changed, 4 insertions(+), 2 deletions(-)
```

修訂內容：
- FR-031-05：多則 user 訊息可能批次合併為同一輪，`result` 數可能少於 stdin 訊息數；結束碼依最後一個回合（最後一輪成功則 exit 0，即使前面有失敗）。
- 新增 AC-031-21：4 輪 400 error 後第 5 輪成功 → exit 0。

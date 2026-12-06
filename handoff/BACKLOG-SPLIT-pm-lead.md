**Task ID:** BACKLOG-SPLIT
**From:** coordinator（轉達使用者需求）
**To:** pm（backlog 負責人：格式與搬移）、lead（技術面：依賴與相容）
**Background:**
使用者 2026-12-06 原話：
- 「backlog.md 的寫法改為 backlog/*.md，這樣不能功能會有自己的檔案。就不會一直衝突。會好一點嗎？」
- coordinator 評估後，使用者回：「拆 backlog 吧」。

coordinator 實測 `oh-my-moda/docs/requirements/backlog.md`（2026-12-06 08:3x）：

| 項目 | 數值 | 影響 |
|---|---|---|
| 檔案大小 | 279 KB、269 行、245 項 | 每次 Read 約 7 萬 token 以上 |
| 最長一列 | 4,836 字元 | Notes 全擠在一格，Edit 比對常失敗，也有截斷風險 |
| 過去 24 小時 commit 數 | 179 | 多角色在主 tree 搶改同一檔，互相覆蓋 |

整合衝突已另由 coordinator 在 integrate.sh 處理（文件衝突採 main，見 handoff/INTEGRATE-fail-cbc1f96.md Reply），拆檔的主要目的是上表三點。

**Scope / 需要 PM（與 lead）決定的事（決定與理由寫在 Reply，不回問使用者）：**
1. 目錄與檔名：建議 `oh-my-moda/docs/requirements/backlog/<ID>.md`，一項一檔。
2. 檔案格式。建議如下：開頭用 YAML front matter 放 id、source、item、status、priority、stream、rank（排序值，數字越小越前）；內文放原 Notes，可分段、加標題，不再擠成一列。
   ```
   ---
   id: SA-047
   source: sa
   item: Remote control
   status: Deployed
   priority: Medium
   stream: lead (flow line)
   rank: 120
   ---
   <原 Notes 內容>
   ```
3. 排序方式：建議用 rank 欄，不另設總表，避免總表成為新的衝突熱點。插隊時取前後兩項 rank 的中間值，例如 rank 每項間隔 10。
4. `backlog.md` 的去留：建議改由腳本產生的唯讀總表（ID、Item、Status、Priority 一列一項，不含 Notes），禁止手改。
5. 搬移方式：一次搬完 245 項，在 main commit。搬移期間暫停其他 backlog 修改。
6. 已有的 Done 項目要不要搬到 `backlog/done/`，或保留同目錄只靠 status 區分。

**coordinator 負責（流程腳本，等 PM 定案後改）：**
- 讀 backlog 的腳本要改為讀新目錄：lib-roles.sh（backlog_status、pending_count）、pump.sh、integrate.sh、watch-files.sh、watch-errors.sh、done-audit.sh、dashboard-data.sh。
- 總表產生腳本 `scripts/backlog-index.sh`，以及禁止手改總表的 hook。
- AGENTS.md §4.2 等處的 backlog 路徑。

**Acceptance Criteria:**
- Reply 有 1～6 的決定。
- 搬移後 `ls oh-my-moda/docs/requirements/backlog/*.md | wc -l` 等於原 backlog 的項目數（245，或當時實際數）。
- 每檔都有 id／status／rank。
- coordinator 腳本改完後，推進器、dashboard 實跑正常。

**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. PM 在本單 Reply 寫 1～6 的決定；lead 若有技術疑慮，寫在 Reply 的「lead 意見」。
3. PM 搬移（或寫搬移腳本請 coordinator 執行），在 main commit，貼 `git log -1 --stat | tail -3`。
4. 完成後在 Reply 註明「已搬移 <commit>」。推進器會偵測本單變動；coordinator 據此改腳本。

## Reply

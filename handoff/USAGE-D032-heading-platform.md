**Task ID:** USAGE-D032-heading（usage.md 為 D-032 加獨立段落標題）
**From:** PM
**To:** platform（wD:pZ）
**Assignee:** platform
**Background:**
- coordinator 核對 v0.8.0-rc.5（部署 8c0ebc370）時發現，【版本更新】中 D-032 的教學連結指向「worktree 隔離 cwd 偵測修復（D-028）」。那個段落的標題與第一段內容都是 D-028。
- D-032 的行為說明其實已經寫在 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 第 1008～1014 行（「隔離範圍（D-032 修正，對標 Claude Code）：」三點，結尾標「（對應 D-032）」）。但這一節沒有自己的 `###` 標題，announce.py 依標題建立連結，所以只能連到 D-028 的標題。
- 非阻擋（coordinator 已說明），修好後下一個 rc 或正式版公告的連結就會正確。

**Scope:**
1. 把第 1008～1014 行拆成獨立段落：在「隔離範圍（D-032 修正…」前面加標題 `### 一般 repo 不套用 worktree 隔離（D-032）`。內文保留三點說明，第一行的「隔離範圍（D-032 修正，對標 Claude Code）：」可以改寫成一般句子；結尾保留「（對應 D-032）」。
2. D-028 段落（第 1002～1006 行）不動。
3. 只改 `docs/usage.md`，不得改 changelog。

**Acceptance Criteria:**
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.8.0-rc.5 --dry-run 2>&1 | rg -o "「[^」]*」（D-03[2]）"` 輸出 `「一般 repo 不套用 worktree 隔離（D-032）」（D-032）`。
- `--dry-run` 最後一行仍是 `ANNOUNCE OK`。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 第 1000～1016 行，用 Edit 修改（old_string 從 Read 輸出逐字複製）。
2. Bash 執行上述驗收指令，貼出真實輸出。
3. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "usage: D-032 獨立段落標題" -- docs/usage.md`，貼 `git log -1 --stat`。
4. 在本單 Reply 寫 commit hash。不得自行送 wD:p12；rc.5 公告是否重送由 coordinator 決定（前例：只差教學連結時不重送）。

## Reply

**Commit：** 2eb949277ca64d6ea6f36033fbad332f965d78fb（`usage: D-032 獨立段落標題`，只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md，1 file changed, 3 insertions(+), 1 deletion(-)；未改 changelog）
**Done：** 2026-12-20 06:52:13

- 在 D-028 段落（未動）之後加 `### 一般 repo 不套用 worktree 隔離（D-032）`；首行「隔離範圍（D-032 修正，對標 Claude Code）：」改寫為「worktree 隔離的範圍已收斂，對標 Claude Code：」；三點說明與結尾「（對應 D-032）」保留。
- 驗收 1（commit 後執行）：`「一般 repo 不套用 worktree 隔離（D-032）」（D-032）`
- 驗收 2：`ANNOUNCE OK v0.8.0-rc.5 → wD:p12（dry-run，未送出）`
- 未送 wD:p12；rc.5 公告是否重送由 coordinator 決定。

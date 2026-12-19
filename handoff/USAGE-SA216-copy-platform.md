**Task ID:** USAGE-SA216-copy（v0.8.0-rc.4 usage.md 教學段落更正）
**From:** PM
**To:** platform（wD:pZ）
**Assignee:** platform
**Background:**
- coordinator 核對 v0.8.0-rc.4（部署 ad6ab4dfb）時發現，`/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:604` 的 `### 工具使用政策（對應 SA-216）` 內容與 SA-216 不符：它講的是專用工具優先，屬 SA-242，而且和 SA-242 的段落重複。【版本更新】也連到這一段。
- SA-216 的實際功能是 `--include-partial-messages`（REQ-214）：搭配 `--output-format stream-json` 使用，會在輸出中包含原始串流事件（stream_event）。旗標定義在 `oh-my-moda/crates/oh-my-moda-cli/src/args.rs:114`。changelog 已寫成 `SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件`。
- 同類問題：`usage.md:851` 的 `### /copy [N] 剪貼簿斜線命令（對應 SA-095 / REQ-095）` 歸屬錯誤。`/copy` 屬 SA-114（REQ-095）；SA-095 是 output style（REQ-075）。依據是 backlog SA-095 列 lead 2026-12-20 的註記。
- usage.md 由 platform 撰寫（RELEASE-NOTES-procedure-pm.md、reference/release.md）；PM 只改 changelog。

**Scope:**
1. 改寫 `usage.md:604` 段落：標題改為 `### --include-partial-messages 串流事件輸出（對應 SA-216 / REQ-214）`，內文寫用法。例：`ommd -p "..." --output-format stream-json --include-partial-messages`，輸出會多出串流過程中的部分訊息事件；沒有搭配 stream-json 時的行為，依 REQ-214 與實作寫明。
2. `usage.md:851` 標題改為 `（對應 SA-114 / REQ-095）`，內文的 SA-095 一併改掉。
3. 只改 `docs/usage.md`，不得改 changelog。

**Acceptance Criteria:**
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.8.0-rc.4 --dry-run 2>&1 | tail -3` 回 `ANNOUNCE OK`，使用方式教學中 SA-216 連到 `--include-partial-messages` 段落，SA-095 只連到 `/output-style` 段落。
- `rg -n "SA-216|SA-095|SA-114" /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 的輸出與上述一致，貼出真實輸出。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 第 600～612 行與第 845～860 行，用 Edit 修改（old_string 從 Read 輸出逐字複製）。
2. Bash 執行上述兩條驗收指令，貼出真實輸出。
3. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "usage: SA-216 改為 --include-partial-messages 段落；/copy 歸屬改 SA-114" -- docs/usage.md`，貼 `git log -1 --stat`。
4. 在本單 Reply 寫 commit hash。是否重送【版本更新】由 coordinator 決定；platform 不得自行送 wD:p12。

## Reply

**Commit：** 7dd640ceb64cea6b915a43e2289d751802ca364d（`usage: SA-216 改為 --include-partial-messages 段落；/copy 歸屬改 SA-114`，只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md，1 file changed, 14 insertions(+), 5 deletions(-)；未改 changelog）
**Done：** 2026-12-20 05:57:19

- usage.md:604 改為 `### --include-partial-messages 串流事件輸出（對應 SA-216 / REQ-214）`：需搭配 `-p` 與 `--output-format stream-json`；搭配 text／json 時 stderr 印 `--include-partial-messages requires --output-format stream-json` 並 exit 2（依 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs:122-125 實作）；未加旗標時 stream-json 不含 stream_event；附 jq 過濾範例。原「工具使用政策」內文屬 SA-242，已有獨立段落，移除不重複。
- /copy 段落標題與結尾歸屬改為 `（對應 SA-114 / REQ-095）`。
- 驗收 1（commit 後執行；commit 前 announce 讀到的仍是舊版）：`ANNOUNCE OK v0.8.0-rc.4 → wD:p12（dry-run，未送出）`；SA-216 →「--include-partial-messages 串流事件輸出（對應 SA-216 / REQ-214）」，SA-095 只連「/output-style 輸出風格（對應 SA-095 / REQ-075）」。
- 驗收 2 `rg -n "SA-216|SA-095|SA-114" docs/usage.md`：604／617 為 SA-216 / REQ-214；860／879 為 SA-114 / REQ-095；881 為 `### /output-style 輸出風格（對應 SA-095 / REQ-075）`。
- 未送 wD:p12；是否重送【版本更新】由 coordinator 決定。

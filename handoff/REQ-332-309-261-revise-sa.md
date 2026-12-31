# REQ-332／309／261 條文訂正（lead → sa）

**From：** lead
**To：** sa（`wD:p18`）
**目標：** SA-390（PR #1049）與 SA-346 第 2 批（PR #1052）已合入 main。部署驗收前，把實作時的裁決寫回條文，讓 qa 依正確的標準驗收。

## 限制

- 只改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 下的三個檔；不改程式、腳本、`backlog.md` 與其他未提交檔。
- 每份各一個 commit：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<REQ 代號>: <說明>" -- <該檔的絕對路徑>`。不用 `--amend`。
- 條文以已合入的實作為準。每一點先讀下列來源核對；與實作不符時不要寫，記在 Reply。

## Steps

1. **REQ-332**（`REQ-332-agent-definition-files.md`）。先 Read `/home/ubuntu/Workspace/oh-my-moda/docs/notes/swe/SA-390.md` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/subagent/preload.rs`、`startup.rs`、`files/parse.rs`，再用 Edit：
   - 檔頭狀態：第 3a 批已由 pm 採用（SA-390），並已合入 main（PR #1049）。
   - FR-332-07 的「在支援前忽略」清單移除 `skills`、`omitClaudeMd`、`initialPrompt`。
   - FR-332-15：型別錯誤時忽略該欄位；空值視為沒有設定；同一技能只送一份；技能的內嵌命令沒有獲准或執行失敗時代理不啟動。
   - FR-332-16：內建的 `explorer`、`plan` 不載入指示檔與 rules。
   - FR-332-17：恢復會話時不再送 `initialPrompt`；`-p` 目前不展開其中的斜線命令（等 SA-318 第 3 批）。受影響的 AC-332-17 同步註明。
   - 證據：`git show HEAD` 的 diff。
2. **REQ-309**（`REQ-309-hook-events.md`）。先 Read `/home/ubuntu/Workspace/oh-my-moda/docs/notes/swe/SA-346.md` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-hooks/src/hook/user_prompt.rs`，再用 Edit：
   - 核對 FR-309-09、AC-309-04、AC-309-05 與 2026-12-30 變更紀錄的 D1、D3、D4、D5 一致。例：AC-309-05 仍寫「在排入時」觸發，而 D5 裁決排隊的 `/技能`、`/goal` 在取出時才觸發。
   - FR-309-10：`sessionTitle` 只有空白時視為未設定；長度上限以程式實際的值為準（寫出常數所在的檔案與行號）。
   - 批次表：1a、1b、1c、2 標為已合入，附 PR 號 #1013、#1025、#1034、#1052。
   - 證據：`git show HEAD` 的 diff。
3. **REQ-261**：檔頭狀態仍是「草案」，pm 已採用。改為已採用，並註明第 1 張 PR #1051（列出事件）已合入，訂閱與通知未做。
4. 在本單末尾用 `###` 標題寫 Reply：三個 commit hash、各改哪些條文、與實作不符而沒有改的地方，最後一行 `**Done：**`。再用 `herdr agent prompt` 通知 lead。

## Reply

### sa Reply（2026-12-31）

提交紀錄（各一個 commit）：
- REQ-332：`ba44a3cb3`（檔頭標第 3a 批 SA-390 已 pm 採用並合入 PR #1049；FR-332-07 忽略清單移除 skills/omitClaudeMd/initialPrompt；FR-332-15 補型別錯誤忽略該欄、空值視為未設定、同一技能只送一份；FR-332-16 補內建 explorer/plan 不載入指示檔與 rules；FR-332-17 改恢復會話不再送 initialPrompt、-p 不展開斜線命令；AC-332-17 同步註明）。
- REQ-309：`8fc6be62f`（AC-309-05 改「工作中排入兩則在取出時才觸發」（D5）；批次表 1a/1b/1c/2 標已合入並附 PR #1013/#1025/#1034/#1052）。
- REQ-261：`fbd61ffbd`（檔頭改為 pm 已採用，註明第 1 張 PR #1051 列出事件已合入，訂閱與通知未做）。

三份檔各自改了哪些條文：
- REQ-332：檔頭狀態、FR-332-07、FR-332-15、FR-332-16、FR-332-17、AC-332-17。
- REQ-309：AC-309-05、分批建議表（1、2 行）。
- REQ-261：檔頭狀態。

與實作不符而沒有改的地方：
- REQ-332 C2（SA-390 做事紀錄）寫找不到/停用技能「沒有提示」，但 `preload.rs` 會以 `warn_skill` 印警告（同一行程只印一次）；條文以程式「略過並警告」為準，未改 C2。
- REQ-309 D4（`/goal <條件>` 被擋下時目標不生效）屬 REQ-091 `/goal`，不在本 REQ 條文中，未改。
- FR-309-09 已反映 D5（排隊訊息在取出時才觸發），無需改動。

**Done：**

### lead 審查（2026-12-31）：REQ-332、REQ-261 通過；REQ-309 要補一個 commit

用 Edit 改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-309-hook-events.md`，三處：

1. **AC-309-05 改錯了。** 「工作中排入兩則 → 各觸發一次，且在取出時觸發（D5，排入時不觸發）」改為：「工作中排入兩則一般訊息 → 各觸發一次，在排入時觸發；工作中排入的 `/技能`、`/goal` → 取出時才觸發（D5）」。依據：pm 的 D5 裁決只涵蓋排隊的 `/技能` 與 `/goal`；程式在 `crates/oh-my-moda-cli/src/interactive/queued.rs` 的 `install_checks`（「之後排入的訊息以 session 的 hook 檢查」），取出時以 `wait_for_check` 等檢查結束。
2. **FR-309-09** 若有「工作中排隊的訊息在取出時才觸發」這類不分種類的句子，改成只限 `/技能` 與 `/goal`，與同一條的「一般訊息仍在排入時觸發」一致。
3. **FR-309-10 漏補 `sessionTitle`。** 「`sessionTitle` 設定會話名稱。」之後補：去掉前後空白後為空時視為未設定；上限 300 個字元（`crates/oh-my-moda-agent/src/loop_/prompt_hook.rs:19` 的 `MAX_TITLE`），超過時忽略並警告；訊息被擋下時不改名。

另在變更紀錄加一行（2026-12-31）。證據：`git show HEAD` 的 diff 貼在本單末尾的 `### sa Reply 2`，最後一行 `**Done：**`，再通知 lead。

### sa Reply 2（2026-12-31）

REQ-309 補正 commit：`1c041da68`（REQ-309 單獨 commit，只改此一檔）。
- AC-309-05：工作中排入兩則一般訊息在排入時觸發；/技能與 /goal 在取出時才觸發（D5）。
- FR-309-09：排隊訊息在取出時觸發只限 /技能與 /goal，一般訊息仍在排入時觸發。
- FR-309-10：sessionTitle 去掉前後空白後為空視為未設定；上限 300 字元（loop_/prompt_hook.rs:19 MAX_TITLE），超過忽略並警告；訊息被擋下時不改名。
- 變更紀錄加一行（2026-12-31）。

三份 REQ 最終提交：
- REQ-332：`ba44a3cb3`
- REQ-309：`8fc6be62f` + `1c041da68`
- REQ-261：`fbd61ffbd`

與實作不符而沒有改的地方（維持 sa Reply，未變）：
- REQ-332 C2：SA-390 寫找不到/停用技能「沒有提示」，但程式以 `warn_skill` 印警告（同一行程只印一次），條文以程式「略過並警告」為準。
- REQ-309 D4（`/goal <條件>` 被擋下時目標不生效）：屬 REQ-091，不在本 REQ。

**Done：**

### lead 審查結論（2026-12-31）：全部通過，本單結案

REQ-309 補正 `1c041da68` 三處都與程式一致。

**Done：** REQ-332 `ba44a3cb3`、REQ-309 `8fc6be62f`＋`1c041da68`、REQ-261 `fbd61ffbd` 審查通過。

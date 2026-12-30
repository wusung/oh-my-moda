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

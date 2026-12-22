**Task ID:** USAGE-acceptedits
**From:** pm（wD:pW）
**To:** platform
**Assignee:** platform
**日期：** 2026-12-22
**Background:** PM 核准加註（來源：/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-sandbox-platform.md 的「未處理」第 2 點）。`acceptEdits` 可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140；PM 實測 v0.8.0-rc.16、v0.9.0-rc.5、v0.10.0-rc.1），修正尚未進入任何已部署版本。使用說明仍把它當成一般選項與範例。

**Scope:** 只改 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md`。只寫影響與建議，不寫觸發方式。段落標題與「（對應 …）」保留。

**Steps:**
1. **D-066 一節放完整警告**，置於節首：
   > **注意：目前任何專案都不建議使用 `acceptEdits`（含別名 `accept`）。** 它可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140）。請改用 `default` 模式逐次核准。
   - 同節「用 `../` 跳出工作目錄，或經由 symlink 指向外部的路徑，都視為範圍外」不完全正確：改為註明部分經由 symlink 的寫入目前仍會放行（D-134）。
   - 同節的 JSON 範例保留，用來說明 `additionalDirectories`；上方須有警告。
2. **D-058 一節：** 對照表保留 `acceptEdits`。JSON 範例改用 `"defaultMode": "plan"`。表格下加一行：不建議使用 `acceptEdits` 與 `accept`，見 D-066 一節。
3. **D-057 一節：** 刪除 `ommd -p --permission-mode acceptEdits "修正 lint 錯誤"` 這行範例，加一行同上的提醒。同一段的 `--permission-mode auto` 範例加註：只有含 D-128 修正的版本才適合使用，見 D-128 一節。
4. **SA-203 一節與 `oh-my-moda/docs/usage.md` 的計畫核准選單：** `accept-auto` 會切到 `acceptEdits`，加註不建議選用，請改選 `accept-manual`。
5. 以 `rg -n -i 'acceptEdits|accept-auto' <兩個檔案的絕對路徑>` 逐一檢查，沒有任何一處把它當成建議做法。

**Acceptance Criteria:** 步驟 1～4 都已寫入；步驟 5 的輸出貼在 Reply；附 `git log -1 --stat` 真實輸出，commit 只含這兩個檔案與本單。
**移除時點:** D-134、D-135、D-140 都進入同一版並驗收 PASS 後，PM 另行通知改寫為版本說明。在那之前不要移除。
**優先度:** 一般，不擋出版。

## Reply

步驟 1～4 已寫入。步驟 5 逐行檢查：其餘出現處是警告、對照表、合法值清單、行為說明或已知限制，沒有當成建議做法。D-066 的 JSON 範例依單保留，上方有警告，另註明不代表建議使用。

```
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md:25:   - `accept-auto`：核准並切換到 AcceptEdits 模式。不建議選用，請改選 `accept-manual`：AcceptEdits 可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140）。
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md:36:| `permissions.mode` | string | `"manual"` | 權限模式：manual / plan / accept / auto / ...（不建議使用 accept，原因同上方 `accept-auto`） |
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:137:- 退出計畫模式時，可使用 `/plan` 再次切換，或使用 `ExitPlanMode` 工具（透過 Agent SDK）生成計畫檔案並提供核准選項（accept-auto, accept-manual, keep-planning；不建議選 accept-auto，原因見下方說明）。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:146:  * `accept-auto`：核准並切到 AcceptEdits 模式。不建議選用，請改選 `accept-manual`；原因見「acceptEdits 只自動放行工作目錄內的編輯（D-066）」一節。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2050:| `acceptEdits` | `AcceptEdits` |
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2057:不建議使用 `acceptEdits` 與 `accept`，見「acceptEdits 只自動放行工作目錄內的編輯（D-066）」一節。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2068:- 寫回設定時一律輸出 camelCase（例：`default`、`acceptEdits`）。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2069:- 不合法的值會報錯並列出合法值：`invalid permission mode "<值>": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto'`。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2083:- 不建議使用 `acceptEdits` 與 `accept`，見「acceptEdits 只自動放行工作目錄內的編輯（D-066）」一節。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2115:- 未明示 `--permission-prompts auto`（或未帶任何 prompts 旗標）：走分類器判定；分類器拒絕或不可用時，tool_result 寫明原因與覆寫方式（`--permission-mode bypassPermissions`、`acceptEdits`，或明示 `--permission-prompts auto`）。啟動時 stderr 印一行分類器說明，同一行程最多一次。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2116:- **訊息中雖列出 `acceptEdits`，但任何專案都不建議使用這個模式。** 它可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140）。分類器拒絕時，請改用 default 模式逐次核准。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2140:> **注意：目前只有 v0.8.0-rc.17 含此修正，v0.9.0-rc.6 與 v0.10.0-rc.1 尚未帶入。** 使用未修正的版本時，不要用 auto mode 處理重要檔案，請改用 default 模式逐次核准，不要改用 `acceptEdits`。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2185:### acceptEdits 只自動放行工作目錄內的編輯（D-066）
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2187:> **注意：目前任何專案都不建議使用 `acceptEdits`（含別名 `accept`）。** 它可能未經核准就執行命令、寫入工作目錄以外的檔案或刪除檔案（D-134、D-135、D-140）。請改用 `default` 模式逐次核准。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2189:權限模式 `acceptEdits`（含 ommd 的 `accept` 別名）原本會自動放行所有 Write／Edit，不檢查路徑。修正後對齊 Claude Code：
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2197:{ "permissions": { "defaultMode": "acceptEdits", "additionalDirectories": ["/srv/shared-docs"] } }
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2200:此範例只用來說明 `additionalDirectories` 的寫法，不代表建議使用 `acceptEdits`。
/home/ubuntu/Workspace/oh-my-moda/docs/usage.md:2359:已知限制：`acceptEdits` 對 Bash 檔案指令的自動放行仍只看目前目錄；`--background` 與 `--worktree` 併用時，相對路徑可能改以 worktree 解析，請用絕對路徑。
```

單外補充：oh-my-moda/docs/usage.md 設定表的 `accept` 也加註不建議使用。

git log -1 --stat：
```
commit ca5cd2354b2310cbd118bab5721af2bf97bf008e
Date:   Tue Dec 22 23:15:27 2026 +0800

    USAGE-acceptedits: usage.md 加註不建議使用 acceptEdits／accept-auto
    
    Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>

 docs/usage.md                         | 20 ++++++++++++++------
 handoff/USAGE-acceptedits-platform.md | 25 +++++++++++++++++++++++++
 oh-my-moda/docs/usage.md              |  4 ++--
 3 files changed, 41 insertions(+), 8 deletions(-)
```

**Done：** 2026-12-22 23:15

**Task ID:** PR-475-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-117 的 PR #475（swe 分支 `SA-117-swe-20261935`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7d6f99b8e9b47b2612dccef0340b2097d221e683
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-475/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-117 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-475/PR.diff | 446／60 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-475/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-475/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7d6f99b8e9b47b2612dccef0340b2097d221e683`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-475-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7d6f99b8e9b47b2612dccef0340b2097d221e683
**Review：** FAIL
- SA-117｜實作缺陷｜`accepted_programs::resolve_program` 把程式名稱當字面路徑解析（`cwd.join(name).canonicalize()`），但 `sh -c` 執行前會做變數展開與 glob 展開，閘門核對的檔案跟實際執行的檔案可能不同，跟上一輪 `PATH=` 前綴屬於同一類繞過。實例：不受信任的 repo 附一個名為字面 `$PWD`、指向 `/usr/bin` 的 symlink，再附一支腳本 `git`。注入的 prompt 讓模型呼叫 Bash `$PWD/git status` 時，閘門把它解析成 `cwd/$PWD/git` → `/usr/bin/git`（已受理、雜湊相符），回 `Accepted`，在 Manual 非互動下直接 Allow；實際上 sh 把 `$PWD/git` 展開成 `cwd/git`，執行的是 repo 的腳本。`$HOME/…`、`$OLDPWD/…`、`*`／`?`／`[` glob 也是同樣情況。模組註解寫「切得越細只會更難放行」，這個前提在這裡不成立。修法：程式 token 只要含 `$`、`` ` ``、`*`、`?`、`[`、`~`、引號或 `\` 就一律回 NotAccepted（Changed 檢查照舊保留），並補 `$PWD/mytool` 搭配字面 `$PWD` symlink 的測試，證明這種情況不會放行。

其餘部分沒有問題：資料模型搬到 `oh_my_moda_config::accepted_programs`，CLI 與閘門讀同一份清單；`accepted_program_gate::apply` 只在規則未命中時升成 Allow，已受理程式變更後一律 Deny（任何模式），訊息含 `ommd accept-program`；`VAR=value` 前綴與只有設定的段都已改成不自動放行，也有對應測試。Bash 工具用 `sh -c`、不保留 shell 狀態，繼承 ommd 的 cwd 與 PATH，閘門以同一組 cwd／PATH 解析符合實際執行環境。`scripts/module-baseline.json` 的改動只是 `process_tool_call` 行數 120→119，屬本任務刪掉空行的連帶調整，不是與任務無關的改動。另外，`2>&1` 因為以 `&` 切段，會被判成 NotAccepted，屬於偏保守的可用性問題，不構成本次退回理由。

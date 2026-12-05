# OMMD-WATCH — swe-ommd 監控紀錄

監控對象：swe-ommd tab（`wD:tCZ`）內的 ommd pane `wD:pDM`；任務 SA-197（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd`，分支 `SA-197-swe-ommd`）。
監控者：Claude Code（wD:pN 所在 session）。規則見 `handoff/OMMD-WATCH-monitor.md`。

格式：時間｜TaskID｜類別｜現象｜證據｜建議歸屬

## 2026-12-05

- 2026-12-05 23:11｜SA-197｜權限訊息矛盾（疑 ommd 缺陷）｜`--permission-prompts auto` 啟動後，每個工具呼叫都印 `Permission auto-approved (--permission-prompts auto): ...：Manual 模式：需逐次核准`——同一行既說 auto-approved，又標「Manual 模式：需逐次核准」，語意矛盾；且啟動時已明確警告 auto 模式全自動、無 sandbox。｜證據：`herdr pane read wD:pDM` 輸出多行同型訊息（cat/sed/grep 皆然）｜建議歸屬：lead（ommd 顯示/權限模式訊息）
- 2026-12-05 23:11｜SA-197｜啟動警告（非缺陷，備查）｜ommd 啟動時警告 user 層 settings.json 兩條 permission rule 語法無法解析（`Bash(git commit -m ' *)'`、`Bash(git -C .../airisclaw commit -m ' *)'` 含未閉合引號），規則不生效。ommd 僅警告未中斷，行為正確；問題在使用者設定檔本身。｜建議歸屬：無（使用者自行修 settings.json）
- 2026-12-05 23:30｜SA-197｜環境異動（已更正：coordinator 換版實測）｜ommd 於 23:2x 被 coordinator Ctrl+C 停止後以同一 session 重啟（訊息「已換上新版 ommd（部署 8a95f74）」）；啟動後重新跑 git status／重讀交接單與 REQ-197／main.rs，多花約 6 步。非 ommd 自行當機。｜證據：`herdr pane read wD:pDM`；`handoff/SA-197-swe-ommd-stall-lead.md`（23:31 實測）｜建議歸屬：—
- 2026-12-05 23:31｜SA-197｜停滯（已交 lead）｜coordinator 23:31 實測：worktree 乾淨、`develop..HEAD` 無 commit；**自啟動起 31 分鐘、67 個 assistant 步驟、0 個檔案修改**；62 個 tool_result 全為 grep／sed／cat 唯讀探索，同類查詢重複 10 次以上；session 亦已被污染（見上筆）。已寫 `handoff/SA-197-swe-ommd-stall-lead.md` 交 lead 裁決（是否換乾淨 session、是否拆小任務）。｜證據：同上｜建議歸屬：lead（已交，勿重複上報）
- 2026-12-05 23:37｜SA-197｜ommd 已中斷（待 lead 裁決）｜pane 顯示 `^C` 後回到 fish 提示符（`✘ INT 6m 47s` → 約 23:30 被 Ctrl+C），ommd 不再執行；最後動作是 `git branch -a`／`git log --grep=bare` 等唯讀指令。worktree `git status --porcelain` 為空、無 commit。pane 現為閒置 shell，等待 lead 依 stall 交接單裁決（換乾淨 session／拆小任務）後重啟。｜證據：`herdr pane read wD:pDM`（fish 提示符）＋ `git status --porcelain` 空輸出｜建議歸屬：lead（已在 stall 交接單，勿重複上報）
- 2026-12-05 23:52｜SA-197｜ommd 以全新 session 重啟｜pane 於 23:5x 出現 `ommd-moda --session-id ab33ea8e-a0de-4d5f-852f-ef9eaba51d30 --permission-prompts auto`，`Session: ab33ea8e-… (created)`——新 session、非還原污染的 00000000-…-0001，對應 stall 交接單「換乾淨 session」選項。啟動後停在 `>` 提示符，尚未輸入任務。permission rule 警告與 auto 警告同前。｜證據：`herdr pane read wD:pDM`｜建議歸屬：—（觀察新 session 是否正常接單、是否改用小步交接單）
- 2026-12-06 00:04｜SA-197｜空回合＋空閒（乾淨 session 再現，非 session 污染所致）｜新 session（ab33ea8e）接同一張交接單後，探索 ~8 分鐘（main.rs 各段、ensure_active_session、hook.rs、permission.rs），隨後 assistant 回合**輸出全空**（僅「assistant」標題），直接回到 `>` 提示符、0 次 Edit、無 commit、無說明文字。與 23:27「測試丁」同類退化輸出，但本次在乾淨 session 重現 → 問題不在 session 污染，疑為 ommd 代理迴圈／模型退化本身。｜證據：`herdr pane read wD:pDM`（「assistant」後直接接 Suggestions／`>` 提示符）；worktree `git status` 乾淨、`log` 仍 dd83ca8｜建議歸屬：lead（ommd 空回合再現；SA-197 第二個乾淨 session 仍 0 修改）
- 2026-12-06 00:07｜SA-197｜空回合再現（第三次；明確指令下仍不動手）｜推進器送出明確指令「現在立刻開始第 1 段：建立 crates/oh-my-moda-cli/src/scratchpad.rs…cargo check…commit」後，ommd 只讀了兩個 Cargo.toml（查 libc／sha2／tempfile 依賴），隨後 assistant 回合**又是全空**、回到 `>` 提示符，未建立任何檔案。乾淨 session + 明確分步指令下仍零產出 → 排除「交接單太大」為唯一因素；疑為模型/代理在工具呼叫後即中止回合（空 content + stop）。｜證據：`herdr pane read wD:pDM`（兩個 Permission auto-approved →「assistant」空白 → Suggestions）；worktree 仍無新檔、無 commit｜建議歸屬：lead（ommd 執行迴圈缺陷；SA-197 進度 = 0）
- 監控判準更新（2026-12-05 23:32）｜此後本監控以「**N 分鐘無修改**」作為卡住訊號（worktree `git status`／`git diff`／`develop..HEAD` 無變化即計入），不再以「探索次數多」為依據；有修改立即重置計時。每輪巡檢回報帶上「距最後一次修改幾分鐘」。
- 2026-12-05 23:27｜SA-197｜異常輸出（**已更正：非模型幻覺，為 ISSUE-4 session 污染**）｜原記錄「assistant 只輸出『測試丁』」——coordinator 事實核對（23:3x）：swe-ommd 以 `--name` 啟動，落在共用 session `00000000-…-0001`，前 6 則 user 訊息是其他人用 `--name` 做的測試（「記住暗號 藍鯨42」「測試丁」「用一句話介紹台北」等）；「測試丁」出自該污染，非 ommd 幻覺。同源問題：該 session 前綴混有他人對話，屬 ISSUE-4。| 證據：coordinator 查 `~/.moda/sessions/00000000-0000-0000-0000-000000000001.messages.jsonl`（138 行）；`handoff/SA-197-swe-ommd-stall-lead.md`｜建議歸屬：lead／coordinator（換乾淨 session；見 stall 交接單）
- 2026-12-05 23:11｜SA-197｜進度（無異常）｜ommd 依序讀 AGENTS.md、REQ-197、grep 程式碼定位實作點（session.rs、agent.rs、hook.rs、claude_md 相關），全數經 Bash 執行，尚未 Edit、無 commit（`git log` 仍為 dd83ca8，worktree clean）。符合「先探索再動手」階段預期。｜建議歸屬：—

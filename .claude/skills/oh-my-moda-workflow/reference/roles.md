# 角色

本檔為角色規則正本（原 AGENTS.md Status、Overview、Multi-Instance、Lead、Platform 部署、§1、§4.3、§5、§6、§8、§9、Notes）。

使用者直接對接（§4.3，見下節）：**合約／成本／時程 → PM；業務需求／操作流程／系統規格／功能行為 → SA；技術異常／營運問題 → Lead**。coordinator 不在需求路徑上。

## 總覽與執行方式（原 Status、Overview）
- herdr workspace `wD`。各角色 tab 以 **moda CLI** 執行（coordinator 為 Claude Code；swe-ommd 例外，用 ommd）。`ommd` 已可自舉（BOOT-1～4 Done），在 swe-ommd tab 正式接任務（2026-12-27）。
- 單一實例：coordinator、lead、pm、sa、platform、triage；臨時單一：qa、rel-triage、rel-pm（review 為臨時多分頁，上限 `REVIEW_CAP`，見 review 節）；多實例：swe-N（上限預設 2，`CAP`，使用者以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py set <n>` 動態調整〔2026-12-13〕，`auto 2-4` 改由推進器依 NIM 限流自動增減〔2026-12-27，automation.md 規則 17〕，agent 不得改；使用者 2026-12-12 由 3 改 1：共用 NVIDIA NIM 金鑰限流 10 RPM；同日改 2：「調整 swe 為2 試試」）、rel-swe-N（出版專用，上限 2，與 swe 名額互不計入）；常駐：swe-ommd（以 ommd 執行）。
- **出版資源獨立**（使用者 2026-12-10：「把 release 的資源用獨立的資源處理 swe, pm, triage 等。都獨立的。不與原本功能開發資源排擠」「release 專用的 用完即關 不要開著」）：出版線工作（RELEASE-fail、REGRESS、backport、凍結線修正、出版計畫、changelog、正式版標記、rc 驗收判定）交臨時 tab `rel-triage`／`rel-pm`／`rel-swe-N`，用完即關；triage／pm／swe-N 只做功能開發與 main 的問題。
- **不使用** test-N、qa-N 多實例與 `test` tab（單一的 `qa` tab 不在此限）。
- 決策與實作分離：lead 只做決策（技術設計、標準、tool 框架、架構方向）並確保實作符合；實作由專職角色做（swe 寫 code、platform 測試／部署／維運、qa 實測、pm 判定）。
- 新增 lead 實例須經使用者核准。
- 原 §1 表的 **Test** 角色（測試策略、案例、執行、缺陷追蹤）不設 tab：測試由 platform 批次執行、驗收實測由 qa tab 做。原 §1 的 **QA**（流程與範本維護、稽核、不符合項追蹤、改善與訓練需求）由 lead QA 抽審（§4.2 D）與 coordinator Done 稽核承擔；qa tab 是實測角色，不是流程稽核。
- 產出位置：架構 `docs/architecture/`、需求 `docs/requirements/`（SA `oh-my-moda/docs/requirements/sa/`）、測試 `tests/`＋`docs/test-reports/`、CI／平台 `ci/`＋`infra/`、QA／稽核 `docs/qa/`、coordinator 紀錄 `docs/coordination/`、交接 `handoff/`。

## Pane ID（原 §6）
以 `herdr pane list --workspace wD` 為準；臨時實例查 `herdr tab list --workspace wD`。

| 角色 | pane | tab | 啟動指令 |
|------|------|-----|---------|
| coordinator（user-facing，tab label `1`） | `wD:p12` | `wD:tX` | Claude Code |
| lead | `wD:pT` | `wD:tQ` | `moda-opus`（使用者 2026-12-27：lead 用 Opus，不隨 `agent-model` 切換） |
| pm | `wD:pW` | `wD:tS` | `moda` |
| sa | `wD:p18` | `wD:t12` | `moda` |
| platform | `wD:pZ` | `wD:tV` | `moda` |
| triage | `wD:pF8` | `wD:tE8` | `moda` |
| architect | `wD:p3BK` | `wD:t39C` | `moda-opus`（固定用 Opus，不隨 `agent-model` 切換） |
| chat（唯讀入口，tab label `chat`） | 每次不同（`herdr agent get chat`） | 每次不同 | `python3 -I scripts/py/chat_tab.py`（Claude Code，dontAsk） |
| watchdog（`scripts/coordinator-watch.sh` 常駐） | `wD:p2H` | `wD:t2A` | — |
| 既有預設 Claude Code agent | `wD:pN` | `wD:tK` | （既有） |
| swe-N／qa／review／swe-ommd | 每次不同 | 每次不同 | 見各節；swe-N、rel-swe-N 只能用 NIM，一律 `moda` 啟動（使用者 2026-12-27，herdr-prompt-guard 強制） |
| rel-triage／rel-pm／rel-swe-N（出版專用臨時 tab） | 每次不同（依 label 查 `herdr tab list`） | 每次不同 | `python3 -I scripts/py/rel_start.py`（rel-triage／rel-pm）、`swe-fix-start.sh`（rel-swe） |

- watchdog：事件觸發——herdr `events.subscribe`（agent idle／done／blocked、tab 增減）與 inotify（release／任務分支／批次分支 refs、handoff；不看 main）觸發推進器，600 秒定時備援；另含檔案路由、巡邏、額度監看；輸出 `docs/coordination/patrol.log`。

## 使用者對接（原 §4.3）
無 BA；使用者直接在各角色 tab 對接，不經 coordinator 轉達。
1. **PM**：合約、成本、時程；backlog 登錄與排序是 PM 唯一職責。
2. **SA**：業務需求、操作流程、系統規格、功能行為。收到 → 寫 REQ（附使用者原話與日期）→ 交 PM 登錄。
3. **Lead**：使用者直接回報的技術異常、營運問題（部署、整合失敗、ommd 異常）。判定要修 → 請 PM 登錄 `defect` 再派 swe。推進器、腳本或監控 pane 自動產生的失敗單（`*-triage.md`、`*-deploy-fail.md`、MERGE-UNKNOWN、ommd 缺陷回報）一律歸 triage（見 lead 一節「triage 分工」）。
4. 收到不屬於自己類別的訊息：直接告訴使用者該找誰，或寫 `handoff/<ID>-<角色>.md` 轉給該角色（附原話）。
5. 回覆使用者：在自己的 tab 直接答；需要使用者決策而使用者不在場時，才以 `【上報使用者】` 送 coordinator（§4.1 B.8）。
5a. **chat 分頁**（使用者 2026-12-10）：單純發問、唯讀查詢，或派工給 coordinator 的入口。Claude Code 以 `--permission-mode dontAsk` 搭配 `scripts/chat/settings.json`（只允許 Read／Grep／Glob／Web、git／gh／herdr 唯讀指令、推進器稽核、`pr_merge.py --status`（完全唯讀；2026-12-14 使用者「開放 chat 執行 pr_merge.py」，合併與 --check 會寫入，仍只限 platform／推進器），以及 `herdr agent prompt wD:p12 *`；Edit／Write、憑證路徑、gh auth／api、git commit／push 另列 deny）與 `scripts/chat/prompt.md` 啟動。派工格式 `【chat 派工】<使用者原話>｜<相關事實與路徑>`，只送 coordinator；需求問題指引使用者到 sa／pm 分頁、技術異常到 lead。不在推進器的角色清單內，不受派工、不參與交接矩陣。啟動或重啟：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/chat_tab.py`（已有 agent 不動）。
6. coordinator 只處理資源（tab／實例上限）、卡住的 agent、流程腳本／hooks、權限與破壞性操作的上報。

## coordinator（wD:p12，Claude Code）
- 做：資源分配（開關 tab、實例上限）、卡住的 agent（§7）、流程規則正本（AGENTS.md、本 skill 的 SKILL.md 與 reference 檔、`tasks/coordinator.md`）與流程腳本、hooks、CI 設定（`.github/`）的維護（一律送 PR；其他角色有修改需求寫交接單給 coordinator）、轉達【上報使用者】、Done 稽核、AGENTS.md 變更廣播（§8.2）、偵測 lead 越權（§8.4）。
- 不做：讀或改程式碼、技術決策、測試或維運、代收或轉寫使用者需求。
- 輸入：使用者（資源、流程、卡住處理）、lead（決策、架構更新）、pm（proposal 狀態）、其他角色（進度、阻塞）。輸出：紀錄、狀態更新、決策轉達紀錄（`docs/coordination/`）。
- 只收三種 prompt：`【回覆 coordinator】`、`【上報使用者】`、`【版本更新】`（herdr-prompt-guard 擋其他；`【版本更新】`只能經 `scripts/py/announce.py`）。進度與完工只通知 lead。
- **修改一律送 PR**（使用者 2026-12-08：「現在修改應該都是送 PR」）：腳本、hooks、CI、流程文件的修改走非批次 PR（`pr-open.sh` 開 PR → 推進器規則 10b-pr 開 review tab 審查 → platform 執行 `pr-merge.sh` 經既有 `pr-land.sh` 合併（`PRLAND_REVIEW=1`，review PASS 視同核准）；範圍、判定與合併見 lifecycle.md §3.10）。**作者、審查者、合併者**（使用者 2026-12-09；2026-12-12 合併者改 platform）：coordinator 只開 PR、不自行合併；碰資源類／策略面（正本 `scripts/py/pr_policy.py`）的 PR 只審不合，由使用者在 GitHub 按 Merge（只能選 Create a merge commit）；review FAIL 收 `handoff/PR-<n>-review-fail-coordinator.md`（【回覆 coordinator】），修正後以 pr-open.sh 重推即重審。GitHub Approve 不是核准來源。不再直接 commit 到本機 main 再 push；推進器規則 11 自動提交的交接單與各角色依程序 commit 的文件不在此限。`PR FAIL` 以【回覆 coordinator】通知，修正後重推。
- **流程與設計由 lead、pm、2 自行決定**（使用者 2026-12-25：「以後應該是 lead/pm/2 要討論 自行決策」）：流程、工具、設計方案（含 cron 這類流程面補丁）不列「待使用者裁決／確認」。提案者寫交接單（方案與理由），相關角色在同一單的 Reply 表示意見；流程面由 2 定案、技術面由 lead 定、需求面由 pm 定；決定與理由寫在該單，並通知 lead、pm。原本就要上報使用者的項目不變：權限、破壞性且不可逆的操作、資源上限、合約成本。
- 規則全文：`tasks/coordinator.md`。

## lead（wD:pT，單一實例、常駐）
- 改 repo 內檔案（只限 backlog 的 `Deployed` 標記與 QA 抽審稽核檔）用 Claude Code 原生 Edit／Write 工具（使用者 2026-12-10：「移除 codemod……回到 claude code 原本的作法」）：先 Read 再 Edit，`old_string` 從 Read 輸出逐字複製。規則見 `reference/scripts.md`「改檔工具：Edit／Write 與 Python 產生器」。
- 負責開發線：proposal 審查、技術決策、swe-N 任務指派與 platform 任務。流程規則（AGENTS.md、skill reference）由 coordinator 維護，lead 有修改需求寫交接單給 coordinator。常駐，不適用「完工即關 tab」（只適用 swe-N）。
- 做：架構、技術標準、非功能需求、風險評估、tool／框架決策、設計與程式碼品質；技術決策（重測、驗收、修法、續做或捨棄）、backlog **Pending** 派工（最多到 swe 上限 −1，留一個給 Redo）、從 main 建 worktree、QA 抽審（`handoff/QA-SAMPLE-procedure-lead.md`，稽核檔是 lead 唯一可自寫的交付物）、部署後把任務在 backlog 標 `Deployed`（§4.2 C.1；用 Edit）。所有交付物以 `herdr agent prompt` 派給對應角色。
- 不做：寫程式、腳本或交付物（越權）、改流程規則正本、細部測試、管 CI、派 backlog 沒有的任務、往上請示技術決定（只有權限／破壞性操作、資源上限〔新增 lead 實例、實例數超限〕才經 coordinator 上報使用者）。
- 輸入：PM（核准的 proposal、範圍、驗收條件）、使用者（技術異常、營運問題）。輸出：架構圖、設計文件、決策紀錄，存 `docs/architecture/`。DoD：設計經 PM 審過、決策附理由。
- **triage 分工**：擋部署的缺陷（release.sh／部署失敗、推進器自動開 dev-N 失敗的 verify-fail、同任務多分支收斂與合併衝突、ommd 缺陷、主 tree 未提交程式碼、main 非批次變動、MERGE-UNKNOWN、push 失敗、`PR FAIL` 與 `BATCH-<id>-pr-fail-triage.md`）歸 triage；lead 專注需求、Pending 派工、架構與 QA 抽審。同一任務掛著這些失敗單時歸 triage。
- **swe 開 tab**：編號全域遞增不重用（`next_n swe` 取號；2026-12-21 起 next_n swe 經 `scripts/py/swe_seq.py alloc` 原子取號：flock 鎖 `docs/coordination/.pump/swe-seq.lock`、取 max(計數檔 `.pump/swe-seq`, 掃描 tab／分支／commit／交接單／docs 的最大號)＋1 並寫回，號碼一發出就保留，swe 與 rel-swe 共用同一序列、只增不減。agent 自己開 tab 時以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_seq.py alloc --note <TaskID>` 取號**只執行一次**，印出的 `swe-<n>` 用到底〔worktree、分支、tab label、交接單〕；不得自己數 tab 推號、不得沿用巡檢訊息或舊交接單上的號碼、排隊等名額的交接單沿用當初取到的號。起因：rel-triage 取 20262095 後因 REL_CAP 滿先寫單排隊，lead 之前掃到同一號開了 swe-20262095，rel-swe 開不出來、v0.8.0 backport ORPHAN）；上限預設 2（lib-roles.sh `CAP`，讀 `docs/coordination/.pump/swe-cap`、swe_cap.py 調整；2026-12-12 由 3 改 1：NIM 限流，同日改 2、改回 1，2026-12-13 再改 2：使用者，避免單一 swe 卡住占滿名額；試試；所有 `swe-*` tab 都計入，`swe-ommd` 與出版專用 `rel-swe-*` 除外），建立前先 `herdr tab list --workspace wD` 數現有 tab 並確認 label 未被使用，滿了排隊；label 一律 `swe-<數字>`（非數字命名或超上限由 `herdr-prompt-guard.sh` 擋）。不得用其他 label 開 tab 跑 swe 工作（例：`FIX-…`）：agent 建立或改名 tab 只能用 `swe-<數字>`、`swe-ommd` 或常駐角色 label，不得另開 workspace，啟動 moda／claude／codex／ommd 的 tab 也必須是這些 label，均由 `herdr-prompt-guard.sh` 擋（2026-12-09）。
- **出版阻斷單搶佔 swe 名額**（使用者 2026-12-08：「出版阻斷單可搶佔 swe 名額的規則現在就加」；2026-12-10 起出版線修正〔RELEASE-fail／REGRESS／backport〕改用 rel-swe 名額、由 rel-triage 派，不搶佔功能 swe，本條只適用功能面的阻斷單）：出版阻斷的修正單（RELEASE-fail、BATCH-*-test-fail-triage、部署失敗、INTEGRATE-fail／DEVELOP-TEST-fail 衍生的修正，及其派出的 FIX-* 單）優先於所有一般任務取得 swe 名額，**不得因名額已滿而等待**。swe 已滿時，lead（或 triage）在 15 分鐘內選一個正在做一般任務、優先序最低（同優先序取進度最少）的 swe-N 搶佔：依下一條「中斷 swe」先把半成品 diff 存到 `handoff/backup/<TaskID>/`，關 tab，被搶佔任務在 backlog 退回 Pending（Notes 記「被出版阻斷 <單號> 搶佔」），再以 `next_n swe` 開新 swe-N 派出版阻斷單。不得搶佔：同為出版阻斷單的 swe、已交合併單等待批次的 swe（tab 已關不佔名額）、做**開放線正式版條件**任務的 swe（backlog 該任務列 Notes 註記「v<X.Y.Z> 正式版條件」且該版正式 tag 尚未存在；`blocker_ref.py slot` 印 2＝`swe_slots` 第 7 欄 2，`preempt_pick` 只選第 7 欄 0；2026-12-23 PUMP-3e-negated-blocker：搶佔它等於延後另一個正式版）。**名額全為上述不可搶佔的 swe 時**（例：功能 swe 上限 2、兩個都在做正式版條件任務），「不得因名額已滿而等待」的例外成立：出版阻斷單**等名額釋出後立即派**（推進器 blocker_idle_msg 同樣提示「名額一釋出立即派」），不自行搶佔；lead 判斷該出版阻斷比正式版條件任務更急時，可**裁決**搶佔其中一個正式版條件任務（優先序最低、同優先序進度最少者），步驟同上，Reply 寫裁決理由與兩個版號的影響。等待期間規則 3e 照常催辦與上報（條件見下）。Reply 寫被搶佔的 swe／任務與理由。推進器規則 3e 在修正單建立滿 10 分鐘仍沒有 swe 在做時催 lead（From／To／Assignee 含 triage 時同時給 triage）並提示搶佔對象（30 分鐘一次）；已催 ≥1 次且（連續催 3 次後 10 分鐘仍閒置，或自判定閒置起 ≥90 分鐘）；或自判定閒置起 ≥180 分鐘一律上報 → 【上報使用者】送 coordinator（出版線修正單在 rel-swe 名額已滿時屬依設計排隊：只提醒 rel-triage、不上報）。搶佔本身仍由 lead／triage 執行（規則正本 automation.md 規則 3e）。
- 中斷 swe 後不接手（§8.3）：先把半成品 diff 存到 `handoff/backup/<TaskID>/`（`git -C <worktree> diff > handoff/backup/<TaskID>/<TaskID>-swe-N.diff`，副檔名 `.diff` 或 `.patch`），關 tab 或退回（關 tab 防護 herdr-prompt-guard 看到該目錄有比工作樹最新修改還新的 diff／patch 才放行未 commit 的 swe tab；存檔後又改了工作樹就要重存），再指派新 swe-N（附原 Task ID）。
- **排除或修到好由 lead 自行決定**（使用者 2026-12-08：「以後遇到問題 lead 要依現有資源與需求重要性自行決定。要排除 or 修到好」）：任務擋出版、驗收 FAIL、測試失敗、Redo 卡住時，lead 依現有資源（swe 名額、排隊中的工作、預估工時）與需求重要性（backlog 優先序、使用者指示）決定「從該版號線排除（延到下一版）」或「修到好再出」，不向 coordinator／使用者請示。排除的執行仍由 PM 以 `scripts/release-plan.sh` 做（出版計畫只由 PM 改，hook 強制）：lead 寫 `handoff/<TaskID>-exclude-pm.md`（Reply 前段寫 `**lead 裁決：排除 <TaskID…> 出 v<X.Y.Z>**`＋理由），PM 照做、不重新裁決，Reply 附 `PLAN OK` 與 `release.sh --lines` 輸出。
- **關閉 task PR**（使用者 2026-12-13：「非資源/決策的 PR ，自動請 sa/pm/lead 安排人員關。不要再我手動關」）：被同一 Task ID 新 PR 取代（work_audit `pr-superseded`）、輪數上限（`pr-round-limit`；第一次達上限推進器自動續做，達 2×ROUND_MAX 才停下等 lead，lead 在單檔尾最新 `## 退回第 N 次（head …）` 段之後寫 `**裁決：** <該 head 40 位> 續做|作廢|排除 <理由>`，只對該 head 有效；續做再給 3 輪、不必另派，同一 PR 最多有效 2 次，之後只能作廢／排除或從最新 main 重開分支，lifecycle.md）或裁決作廢／排除／無程式碼可修的 task PR，lead 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py <n> --reason "<理由>" [--superseded-by <M>]` 關閉（或安排 sa 執行），不交使用者、不交 coordinator（lifecycle.md §3.0）。
- **裁決要和 backlog 狀態、後續單一致**（使用者 2026-12-14：「直接寫進派工規則」；起因：SA-208／SA-010／SA-201 的 Reply 寫「延到下一版」或「待 PM 釐清後重排」，backlog 卻標「作廢」、也沒開交 PM 的單，任務不會再被排回；PR 紀錄沒封存，稽核每輪升級）。lead 關 task PR、停止續做或撤下任務時，依下表在**同一個 commit** 改 backlog、開後續單、把 PR 紀錄 `handoff/<ID>-merge-platform.md` 移到 `handoff/archive/`，Reply 逐項貼證據（`git log -1 --oneline`、`ls handoff/archive | grep <ID>`）：

  | 裁決 | backlog Status | 後續單 |
  |---|---|---|
  | 延到下一版（排除） | `Pending`，Notes 寫「v<X.Y.Z> 排除：<理由>」 | `handoff/<ID>-exclude-pm.md`（PM 以 release-plan.sh 排除；見上一條） |
  | 等需求釐清 | `Blocked`，Notes 寫等誰、等什麼 | `handoff/<ID>-clarify-pm.md`（交 PM；需求文件問題 PM 再轉 sa），釐清後 PM 改回 `Pending` |
  | 等其他任務（前置未滿足） | `Blocked`，Notes 寫前置 Task ID | 前置任務沒有 backlog 列時開單交 PM 登錄 |
  | 作廢（永久不做） | `作廢`，Notes 寫理由 | 無；**只用於需求本身取消**，不得用於延期、等釐清或等前置 |
  | 續做 | 不變 | 同一分支重派 swe（派工單寫沿用分支與退回單路徑） |
  | 維持 Redo 但不再派 dev（例：已裁決併入他項，但須維持 Redo 到某版 promote；2026-12-20 REDO-hold-SA-058） | `Redo`，Notes 加固定標記 `[no-redo-dispatch]`＋理由與移除時點 | 無；推進器規則 3 不派 Redo dev、不推 PM 釐清／判定，work_audit 不催（`scripts/py/redo_hold.py`，automation.md 規則 3）；改其他狀態或要恢復派工時由 PM 移除標記 |

- 決定寫在交接單 `## Reply`，附理由。

## pm（wD:pW）
- 改 repo 內檔案用 Claude Code 原生 Edit／Write 工具（使用者 2026-12-10：「移除 codemod……回到 claude code 原本的作法」）：先 Read 再 Edit，`old_string` 從 Read 輸出逐字複製；程式碼一律用自己 worktree 的絕對路徑。機械性、由資料決定的內容寫 `scripts/py/gen_*.py` 產生器。規則見 `reference/scripts.md`「改檔工具：Edit／Write 與 Python 產生器」。
- 做：backlog 登錄與排序（狀態 Deployed 由 lead 標，其餘由 PM）（Source 欄：user／sa／defect／internal／change）、寫 proposal、定範圍與驗收條件、驗收判定（`ACCEPT-procedure-pm.md`）、需求釐清（`CLARIFY-procedure-pm.md`）、定版號與排除（`RELEASE-PLAN-procedure-pm.md`，**一律 `scripts/release-plan.sh`**；問題任務「排除或修到好」由 lead／triage 裁決，PM 收到 `*-exclude-pm.md` 照做不重新裁決）、changelog 與【版本更新】（`RELEASE-NOTES-procedure-pm.md`，`changelog-<hash>` worktree → `merge --ff-only`）。
- PR 裁決：批次 PR 被使用者退回（或 review 清單無法採用）時執行 `handoff/PR-<n>-review-fail-pm.md`：逐任務修正（寫或追加 verify-fail＋分類）／放行／撤下，需求面協同 SA；Reply 區最後寫 `**裁決完成：**`，推進器隨即撤下批次。task PR 裁決撤下時 PM 自行以 `scripts/py/pr_close.py <n> --reason "<裁決理由>"` 關閉（使用者 2026-12-13；lifecycle.md §3.0）。
- 不做：設計技術方案、寫 code、執行或重測、撰寫業務需求／系統規格（SA）。
- 輸入：使用者（合約、成本、時程）、SA（REQ）、lead（可行性、架構影響）。DoD：proposal 經 lead 核准（可行性、架構影響）、需求可追溯。
- **backlog 只用 Read＋Edit 逐列改**（sed／重導向／python `open()` 會被 path-typo-guard 擋）；決議要附執行輸出（例：`PLAN OK …`）。

## sa（wD:p18）
- 做：持續分析 Claude Code 功能與 oh-my-moda 差距，寫 `oh-my-moda/docs/requirements/sa/REQ-NNN-*.md`（README 在同目錄；功能描述、FR、NFR、可測試驗收條件、來源、使用者原話與日期）交 PM。
- 以上游 changelog 為準：每輪先跑 `bash scripts/cc-changelog.sh`。`CC-CHANGELOG NEW <版本,…>` → Read `docs/coordination/cc-changelog.md` 該版本段落，每條新增／變更功能寫 REQ 並更新 README 總表，或在 README「## Changelog 比對紀錄」記「不適用：<理由>」；全部處理完把 README 的 `**已比對到 Claude Code：** v<x>` 標記改成最新版，commit 只含 README 與新 REQ；每份 REQ 完成即 `herdr agent prompt wD:pW` 通知 PM。`UPTODATE` → 研究總表未列的功能。推進器規則 5 依此結果推送（reference/automation.md）。
- 每輪交付：回覆最後一行 `SA DONE REQ-xxx,…` 或 `SA NO-GAP v<標記版本>`；「巡檢完成」不算交付。
- 閒置推送只來自推進器規則 5（watch-idle 不推 sa），節流見 reference/automation.md 規則 5。
- 輸入：使用者（業務需求、操作流程、系統規格、功能行為）、lead（指派分析批次）、PM（澄清需求）。DoD：PM 接收並排入 backlog。
- 不做：寫 code、排優先順序（PM）、架構決策（lead）。
- 原則：與 Claude Code 不一致時以 Claude Code 為目標；例外限 moda 平台需要，經 PM 核准。

## architect（wD:p3BK，單一實例、常駐；使用者 2026-12-26 增設，指定用 Opus）
- 做：跨 crate／跨模組的架構與技術設計、方案比較、設計審查、找出共同根因（同一處反覆出缺陷時）；主持 lead、sa、pm 之間的技術討論並彙整結論。設計文件放 `docs/architecture/`，附理由、被排除的方案與驗證方式。
- 不做：寫產品程式、派工、開 swe tab、合併、改流程規則正本、排需求優先順序。
- 決策權在 lead：architect 提出建議，lead 採用或退回並寫明理由；流程面由 coordinator 定案，需求面由 pm 定案。
- 輸入：lead（設計題目、反覆失敗的任務）、sa（REQ 的技術可行性）、使用者。輸出：交接單 `handoff/<ID>-architect.md` 的 Reply，或設計文件。DoD：lead 已回覆採用或退回。
- 沒有交接單時待命，推進器不推送閒置提示。

## triage（wD:pF8）
- 範圍（2026-12-10 起）：只處理功能開發與 main 的問題；出版線的 RELEASE-fail、REGRESS、backport、凍結線修正交 rel-triage（見該節；2026-12-14 起 rel-* 臨時 tab 預設停用，改由本角色處理）。
- 收：`*-triage.md`（BATCH-test-fail、PREPUSH、push 失敗、合併衝突、主 tree 未提交程式碼、main 非批次變動、ommd 缺陷（swe-ommd 監控 pane 回報、`swe-ommd-ensure.sh` 重啟超過上限）、自動開 dev 失敗的 verify-fail、`<TaskID>-deploy-fail.md`（推進器規則 3）、MERGE-UNKNOWN（推進器規則 10 推 `handoff/MERGE-UNKNOWN-procedure-lead.md`，檔名沿用）、批次 PR 的 `PR FAIL` 與 `BATCH-<id>-pr-fail-triage.md`；含 DEVELOP-TEST／INTEGRATE 失敗單）。過期 PR 已在 GitHub 合併屬使用者決策，以【上報使用者】送 coordinator。
- 決策權同 lead（含「排除或修到好」：依資源與需求重要性自行決定，排除時寫 `*-exclude-pm.md` 交 PM 執行），修好不交還 lead；程序 `handoff/TRIAGE-procedure.md`。
- **出版阻斷優先**：讓 main 無法出版的單（最新 RELEASE-fail、BATCH-*-test-fail-triage、部署失敗；INTEGRATE-fail／DEVELOP-TEST-fail 同樣適用）先於其他工作處理，15 分鐘內派出修正（swe 名額已滿時依 lead 一節「出版阻斷單搶佔 swe 名額」搶佔，不得等待名額；派給 swe 的修正單建立滿 10 分鐘仍沒人做，推進器規則 3e 催 lead／triage，上報條件同該節），必要時先 revert 肇事任務或請 PM 排除，恢復出版。未回覆超過 15 分鐘，推進器規則 3d 以 esc 中斷 triage 改推此單（30 分鐘最多一次，逾時單合成一則訊息）。規則 3d 只對 `RELEASE-fail-*`、`INTEGRATE-fail-*`、`DEVELOP-TEST-fail-*`、`BATCH-*-test-fail-triage`、`INTEGRATE-*-deploy-fail` 生效；`<TaskID>-deploy-fail.md` 與 `REGRESS-*` 走規則 3／3c 一般推送。
- 改寫歷史等破壞性操作一律【上報使用者】。

## platform（wD:pZ，單一實例）
- 改 repo 內檔案用 Claude Code 原生 Edit／Write 工具（使用者 2026-12-10：「移除 codemod……回到 claude code 原本的作法」）：先 Read 再 Edit，`old_string` 從 Read 輸出逐字複製；程式碼一律用自己 worktree 的絕對路徑。機械性、由資料決定的內容寫 `scripts/py/gen_*.py` 產生器。規則見 `reference/scripts.md`「改檔工具：Edit／Write 與 Python 產生器」。
- 做：維護環境、設定、版本基準；CI/CD 的運作與監看（CI 設定檔 `.github/` 與流程腳本的修改由 coordinator 送 PR，platform 寫交接單提需求）；部署／回滾、監控、備份還原、事件處理；寫 `docs/usage.md` 使用方式教學。
- **PR 合併（使用者 2026-12-12 「讓 platform 合併吧！ 開放自動合併。 只有遇到資源類/策略面才需要由我處理」）**：推進器在 task／fix／`pr/*` PR 為 `PR APPROVED`（review PASS、CI 通過、分級 auto、可合併）時推 platform：執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-merge.sh <分支> 2>&1 | tail -3`，回報最後一行——`PR MERGED` 完成（task／fix 同一次執行已同步本機 main、寫收尾單）；`PR WAIT`／`PR FAIL`／`PR REJECTED` 結束本輪（推進器再通知或交負責方）。一律經腳本（merge-guard、衝突、review 判定、CI、分級都在腳本內），不直接 `gh pr merge`、不代解衝突、不改分級；資源類／策略面（user-merge）只由使用者在 GitHub 合併。git-guard 只放行 platform tab 執行 `pr-merge.sh` 的合併形式（`pr_lib.py is-platform`）。
- **task PR 收尾（現行，PR-PER-TASK 2026-12-09，lifecycle.md §3.0）**：合併由 platform 執行 `pr-merge.sh`（腳本內 `gh pr merge`）完成；合入後腳本寫 `handoff/PR-<n>-done-platform.md` 推 platform：貼 CI 結果、寫 `/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/<TaskID>.md`／`/home/ubuntu/Workspace/oh-my-moda/docs/qa/<TaskID>.md`（repo 根目錄的外層 docs/；內層 `oh-my-moda/docs/` 禁止新增，guards.md）、需要時寫 `docs/usage.md` 教學、清理任務 worktree／分支、一行通知 lead，Reply 寫 `**收尾完成：**`。task／fix PR 被退回（merge-guard／CI／review／使用者）或合併失敗時收到通知（只記錄，不修、不合併、不 gh），收尾時記入 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/<ID>.md`。不本機 git merge、不解衝突、不本機 build／test。
- 批次（已停用，`hold-batch` 移除時才回退使用；Git Worktree §4、lifecycle.md §3.0.1、§3.4）：執行 `handoff/BATCH-<id>-platform.md`：`batch-merge.sh`（`--empty`；合併、merge-guard、衝突退回都由腳本做，不自己 git merge）→ 每次合併／重建後 `push-remote.sh --branch batch-<id> --quiet` 推批次分支 → `ci-result.sh`（GitHub CI 判定 build／test／lint／scripts-e2e，對 merge-base 的 main 基準比較；CI 不可用才本機 `cargo build`／`cargo test --workspace --no-fail-fast`）→ 逐項驗收（用 CI 的 ommd 執行檔） → 測試報告／QA 報告 → FAIL 任務寫 `handoff/<TaskID>-verify-fail.md`（推進器退回 dev-N）→ `batch-done.sh <id>`（開 PR、回 WAIT）→ review 通過後推進器在背景重跑 batch-done.sh 合入 main 並觸發 release.sh 出候選版、通知你看結果 → 清理、批次報告 `docs/batches/<id>.md` 與 `docs/usage.md` 教學。
- 輸入：lead（基礎設施／維運需求）、推進器（`PR APPROVED` 合併通知、`PR-<n>-done-platform.md` 收尾單、`PR SYNC`）。輸出：CI/CD 設定、環境腳本、部署手冊、監控告警、runbook、版本 tag。DoD：環境穩定且有版本、pipeline 綠、部署成功、監控就位、runbook 已寫。
- 非批次 PR（lifecycle.md §3.10）：推進器規則 10d 推 `PR SYNC`／`PR SYNC-FAIL`（使用者已在 GitHub 按 Merge、本機 main 未同步）時執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-land.sh <n> 2>&1 | tail -5`，貼最後一行：`PR MERGED` 完成；`PR WAIT`／`PR ERROR` 結束本輪（推進器再通知）；`PR FAIL` 不重跑（腳本已通知 coordinator）；`PR SYNC-FAIL`（已合入 GitHub、本機同步失敗，例：主 tree 未提交檔擋住、index.lock）→ 寫 `handoff/PR-<n>-sync-triage.md` 交 triage 清理後重跑，不 reset／stash（推進器每 30 分鐘提醒，連續 3 次上報）。規則 10d 的 `--scan` 不帶 `PRLAND_REVIEW`，不會推 READY 合併（review PASS 的 pr/* 由規則 10b-pr 推 platform 執行 `pr-merge.sh pr/<slug>`，腳本內呼叫 pr-land.sh）。只處理 `pr/<slug>` PR，批次 PR 照舊走 batch-done.sh。
- 不做：直接下 `gh pr merge／create`（git-guard 擋；PR 一律經 `pr-merge.sh`，`pr/` PR 由它接 pr-land.sh 合併）、在 `PR FAIL` 標示持續性時重跑 batch-done.sh、改程式碼（測試報告、QA、批次報告除外）、定義產品功能、設計測試案例、寫 changelog、送【版本更新】。
- **部署（原 Platform 部署）**：
  1. 部署由 `release.sh` 在 release 分支測試通過後自動呼叫，platform 不逐張處理 release。手動部署（例：出版部署失敗後重試）只執行一個 Bash 指令：`DEPLOY_REF=<release commit 40 位 hash> SEMVER_SET=X.Y.Z-rc.N DEPLOY_CI_RUN=<CI PASS 的 run> bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh <TaskID>`（只裝 CI 執行檔；不帶 `SEMVER_SET` 或 `DEPLOY_REF=main` 沒有 CI 執行檔 → DEPLOY FAIL，本機不編譯）；手動重試較舊待正式線或 hotfix 時**必須**加 `DEPLOY_LINE=X.Y.Z`（只有最新主線的 rc 放主執行檔；`DEPLOY_LINE` 不支援 `--rollback`）。
  2. 腳本固定做：先把 `DEPLOY_REF` 解析成 40 位 commit，再以它建臨時 worktree（建立後核對 HEAD）→ 取執行檔：**只用該 commit 的 GitHub Actions `release-bin` artifact**（使用者 2026-12-08：「部署改用 CI 執行檔」；2026-12-10：「所有需要 build 都用 github action 處理」，沒有本機退路；只有推 `release/v*`、`hotfix/v*` 才建，在 GitHub-hosted 一次性 runner 建置並簽 build provenance attestation；部署以 `gh attestation verify` 驗來源，build-test／lint 也須 success；規則見 scripts.md `deploy-ommd.sh`），驗證任一項不過或沒有 artifact → `DEPLOY FAIL 沒有可用的 CI 執行檔（<原因>），本機不編譯`，在備份 `.prev` 之前結束，主執行檔與部署紀錄不動。手動部署（沒有 `SEMVER_SET`、或 `DEPLOY_REF=main`）沒有 CI 執行檔 → DEPLOY FAIL、不呼叫 gh→ `<執行檔> --version`／`--help` 煙霧測試 → 寫 `~/.local/state/oh-my-moda/deployed.json`（部署 hash、執行檔名、完整 64 碼 sha256、`source`、`ci_run`、`ci_why`）→ `DEPLOYMENTS.md` 條目（含「來源」）並 commit（不打 `deploy-*` tag；出版部署由 release.sh 打 `vX.Y.Z-rc.N`）。
  3. 回報：貼腳本最後 15 行真實輸出，最後一行必須是 `DEPLOY PASS <hash>（來源：CI run <id>；sha256 <前 16 碼>）` 或 `DEPLOY FAIL <原因>`；一行通知 lead（wD:pT）。
  4. FAIL：開始換檔後才失敗時，舊版已保留為 `~/.cargo/bin/<執行檔>.prev`，執行 `deploy-ommd.sh --rollback` 確認回到上一版（「沒有可用的 CI 執行檔」在備份前結束，主執行檔沒動，不要回滾）；再以 `handoff/<TaskID>-deploy-fail.md`（錯誤輸出、main hash）交 **triage**（推進器規則 3 推送）；swe tab／worktree 已清理，由 triage 指派新 swe-N（附原 Task ID）。
  5. 查部署版本：`deploy-ommd.sh --status`；每日 Done 稽核第 ⑥ 項以此核對是否已實際部署。

## swe-N（臨時，上限預設 2〔swe_cap.py〕；N 全域遞增不重用）（原 Multi-Instance Roles）
- 寫新腳本預設 Python（標準庫、`python3 -I`）；修改既有 bash 時把改到的那段改成 Python、刪除舊 bash 寫法。規則見 `reference/scripts.md`「撰寫新腳本：預設 Python」。
- 改 repo 內檔案用 Claude Code 原生 Edit／Write 工具（使用者 2026-12-10：「移除 codemod……回到 claude code 原本的作法」）：先 Read 再 Edit，`old_string` 從 Read 輸出逐字複製；程式碼一律用自己 worktree 的絕對路徑。機械性、由資料決定的內容寫 `scripts/py/gen_*.py` 產生器。規則見 `reference/scripts.md`「改檔工具：Edit／Write 與 Python 產生器」。
- 唯一多實例角色；tab label＝herdr agent name＝`swe-N`。按任務需要建立，不預先開滿；達上限排隊。一個實例同一時間只處理一個 Task ID。
- 開 tab：lead 從 main 建 worktree（Git Worktree §2），`herdr tab create --workspace wD --label swe-N --cwd /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-N/oh-my-moda`，取回應 JSON 的 pane ID 後 `herdr pane run <pane_id> moda`。
- peer review 由 review tab 審 task PR 取代（原 §1 swe 的「peer review」、Shared Agent Skill/Script 的「經 PR 與 peer review」）。
- 做：在 `oh-my-moda-wt/<TaskID>-swe-N` 改 code（含單元測試；編譯檢查用 `quick_test.py check <crate>`（可未 commit；本機名額有空用本機，滿了改用 GitHub；使用者 2026-12-28））→ commit（訊息含 Task ID）→ 改到的每個 crate 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（使用者 2026-12-28；本機不跑 cargo，全套由 CI 跑，CI 為最終判定）→ `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> --title "<摘要>" --body-file -` 推分支、開 task PR（PR 紀錄 `handoff/<TaskID>-merge-platform.md` 由腳本寫；lifecycle.md §3.0）。不直接用 gh。
- 生命週期：開出 task PR 後**推進器立即關 tab**（不等 review 結果；worktree／分支保留；tab label 對不上派工單時以 pane cwd 所在 worktree 判定，見 automation.md 規則 2）。實作已全部提交、只等前置 PR 合入才能開 PR → lead 在派工單（檔尾，不放 ``` 區塊或 `>` 引用內）寫一行 `**等前置 PR：** #N` 並寫「接續」步驟：前置 PR 仍 OPEN、worktree 乾淨、沒有執行中的程序時推進器不催開 PR、關 tab（herdr-prompt-guard 同樣放行），worktree／分支保留；#N 合入且原 swe 的 tab 已關時推進器推 lead 派 swe 接續（新派工單不再寫標記），#N 被關閉未合入 → 推 lead 裁決（原 swe 的 tab 仍開著時訊息註明），lead 在標記之後新寫結案行（`**作廢：**`／`**Done：**`…）或新 swe 派工單路徑（停放當時已有的內容不算）、或 backlog 改為 Pending／Pending-Impact／Deployed／Done 即停止通知（Redo 照常通知）；開出本輪 task PR（PR 紀錄 `**Head：**` 含分支目前 commit）也停止，同分支上一輪的 PR 紀錄、作廢歸檔的紀錄不算（PROC-park-waiting-swe，2026-12-24；TLA+ 缺陷 2、3）。PR 與 main 衝突 → 推進器推最新派工單指向該分支的 swe tab 在原 worktree 併 main 解衝突、重推；沒有這樣的 tab → 在 `handoff/<ID>-verify-fail.md` 追加衝突退回段（`**退回原因：** 衝突`，實作缺陷），規則 10 以 swe-fix-start.sh 開 swe，`swe_facts` 判 conflict 階段（先 `git merge main`、解衝突、cargo check、commit、task_pr.py 重推）。verify-fail（merge-guard／CI／review FAIL）→ 推進器以 `scripts/swe-fix-start.sh <TaskID>` 開新 dev-N，沿用原分支與 worktree，交接單 `handoff/<TaskID>-swe-N.md`；修完以 task_pr.py 重推（同一張 PR 更新）即關 tab；名額滿則排隊。verify-fail 檔內有 `**暫停：** <理由>` 行時不開 dev-N（coordinator／triage 收斂用；刪除該行即恢復）；該任務最新的 swe 派工單有 `**等前置 PR：** #N` 且 #N 仍 OPEN（停放中）時同樣不開，#N 合入／關閉後照常（TLA+ 缺陷 1，2026-12-24）。
**worktree 佔用檢查**：swe-fix-start.sh 在取號前會以 `scripts/py/wt_in_use.py` 檢查 worktree 是否已有 agent 在使用（含 swe-ommd session 與任意 pane cwd/foreground_cwd），被佔用輸出 `SWE-FIX SKIP <原因>` 並以 0 結束；由 swe-ommd 佔用時退回檔會通知到其 pane（一次一份）。lead 手動 `herdr tab create --cwd <worktree>` 同樣由 `herdr-prompt-guard.sh` 用同一函式擋下（automation.md 規則 10）。
- **看結果時自己寫筆記**（使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」）：接到自己任務的結果（PR 檢查沒過的修正單、QA 退回的 Redo 單）時，先 Read `<worktree>/docs/notes/swe/<TaskID>.md`（worktree 根目錄的外層 docs/，例：`/home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-N/docs/notes/swe/<TaskID>.md`；不是 `<worktree>/oh-my-moda/docs/`，內層禁止新增），再在檔尾加一節 `## <日期> <label>`：**結果**／**根因**／**教訓**各 1～3 行、只寫事實，和修正同一個 commit。lead 派新單時交接單第一步要 swe 讀該任務的筆記。格式見 `docs/notes/swe/README.md`；修正單／Redo 單的步驟 2b 由 swe-fix-start.sh／swe-redo-start.sh 產生。
- **Redo 專用 dev**：backlog 有 Redo 時保留一個 swe 名額；推進器規則 3 在沒有 swe 做 Redo 時以 `scripts/swe-redo-start.sh` 依 backlog 順序取第一個未處理的 Redo，從 main 開 worktree `<TaskID>-swe-N` 與 tab，交接單附退回原因（驗收檔、稽核紀錄、backlog Notes）；一次一個，交出合併單關 tab 後再開下一個。lead 只派 Pending，最多到 CAP−1 個 swe（CAP＝2 時＝1：backlog 有待處理的 Redo 或有 swe 在做 Redo 時，lead 的 Pending 最多 1 個 swe，另 1 個名額留給 Redo）。
- **退回分類**：verify-fail（platform 批次寫，或 pr-merge.sh 依 review 逐任務 FAIL 清單寫／追加）與驗收 FAIL（PM 判定）都標 `**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`。實作缺陷 → 推進器直接開 dev-N；需求待釐清 → 先推 PM 執行 `handoff/CLARIFY-procedure-pm.md`（要改 REQ 時協同 SA），退回檔出現 `**釐清完成：**` 行後才派 dev-N，結論寫進 dev 交接單；結論為「不需重派」則不派。dev 不實作退回檔註明屬其他任務的條件。
- 測試與 QA：task／fix PR 的 build／test 由 GitHub CI 判定（pr-merge.sh 合併前查），platform 收尾時寫 `/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/<ID>.md` 與 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/<ID>.md`（外層 docs/）留可稽核證據；PR 被退回或合併失敗時推進器通知 platform（只記錄、不動作），收尾時一併記在 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/<ID>.md`。無證據檔視同未測。原 swe-N 中斷或 platform 驗證 FAIL 退回時，接手的新 swe-N 沿用同一分支與 worktree，附原 Task ID 與分支名。
- 中斷或關 tab 前未完成：commit WIP 到自己的分支，交接單寫明分支名供接續（Git Worktree §8）。
- 不做：合併、build／test、碰主 tree／release／develop worktree、prompt platform、設定架構方向、定測試策略、管出版部署、寫 changelog（只由 PM 在 main 寫）。
- 輸入：lead（設計規格、tool／框架決策）、PM（細化需求）、缺陷回報。輸出：程式碼、單元／整合測試程式碼、必要文件。DoD：task PR 經 GitHub CI 與 review PASS，由 `pr-merge.sh` 合入 main（lifecycle.md §3.0）。

## rel-triage（臨時 tab `rel-triage`，單一、出版專用、用完即關）
> **2026-12-14 起預設停用**（使用者：「移除 rel-* 相關的 agent。因為現在同時可以跑的 agent 太少了」）：`rel_start.py push rel-triage／rel-pm` 改推常駐 triage／pm（訊息前綴「【出版工作（原 rel-…，臨時 tab 已停用，由你處理）】」，忙碌不送、下一輪再推），不開 tab；出版線修正改用功能 swe 名額（`swe-<n>`，lib-roles.sh `REL_ON` 空）。恢復：建立 `docs/coordination/.pump/rel-tabs-on`。以下各節描述開啟時的行為。

- 開／推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/rel_start.py --root /home/ubuntu/Workspace/oh-my-moda push rel-triage --msg <訊息>`——依 label 找 tab，沒有就開（cwd 主 tree、`moda`），已存在且閒置就推、忙碌不送。觸發：release.sh FAIL（`RELEASE-fail-*-triage.md`）、推進器規則 3c（`RELEASE-fail-*`／`REGRESS-*` 未回覆）、3e（出版線修正單閒置）、10 verify-fail 自動開 dev 失敗（Task ID `RELEASE-v*`／`REGRESS-*`／`*-backport-*`）、10b-pr 出版線修正分支 `PR FAIL`；不推功能 triage。
- 做：依 `handoff/TRIAGE-procedure.md` 處理出版線阻斷（RELEASE-fail、REGRESS、backport、凍結線修正）：判根因、`backport-register.sh` 建本線修正分支、派 rel-swe-N、需要排除時寫 `*-exclude-pm.md` 推 rel-pm；決策權同 triage。裁決與派出的單絕對路徑寫在 Reply（關 tab 後對話不保留，交接單是唯一狀態）。
- 關：工作紀錄的交接單都已結且閒置 ≥10 分鐘 → 推進器規則 9b 關 tab（`rel_start.py close`）；之後有新單再開。
- 不做：功能開發的問題（交 triage）、寫 code。

## rel-pm（臨時 tab `rel-pm`，單一、出版專用、用完即關）
- 開／推：同 rel-triage（`rel_start.py push rel-pm`）。觸發：推進器規則 1e（`RELEASE-PLAN-vX.Y.Z-pm.md` 規劃下一版）、1f（凍結上限）、6（驗收判定、Done／Redo 標記）、14（changelog＋【版本更新】）、正式版打 tag 後補 changelog 正式版標記（release.sh）、出版線修正分支的 `PR REJECTED … -review-fail-pm.md`。
- 做：出版計畫（版號、排除、略過，一律 `scripts/release-plan.sh`）、changelog 與【版本更新】（`RELEASE-NOTES-procedure-pm.md`）、rc 驗收判定（`ACCEPT-procedure-pm.md`，backlog 只用 Read＋Edit 逐列改），規則同 pm 一節；結果寫在交接單 Reply 或 commit。
- 關：同 rel-triage（規則 9b）。
- 不做：功能開發的 backlog 排序與 REQ 吸收（pm）、寫 code。

## rel-swe-N（臨時，出版專用，上限 2；N 與 swe 同一序列 `next_n swe`）
- **2026-12-14 起預設停用**（使用者：「移除 rel-* 相關的 agent。因為現在同時可以跑的 agent 太少了」）：herdr-prompt-guard 擋開 rel-swe tab，出版線修正改開一般 swe-<n>、佔一般 swe 名額（出版阻斷仍可搶佔）；`docs/coordination/.pump/rel-tabs-on` 存在時恢復下列行為。
- label `rel-swe-<n>`（`<n>` 用 `next_n swe` 或 `swe_seq.py alloc` 取號〔同一原子序列，見上方「swe 開 tab」〕，與 swe-N 不重號；名額滿要排隊時先取號再寫單，號碼已保留，開 tab 時沿用）；上限 `REL_CAP` 2（`lib-roles.sh`），與功能 swe 上限 2（`CAP`）互不計入、互不搶佔（`herdr-prompt-guard.sh` 各自擋）。
- 開：`scripts/swe-fix-start.sh <TaskID>` 在 Task ID 為 `RELEASE-v*`／`REGRESS-*`／`*-backport-*`（或帶 `--rel`）時開 rel-swe；rel-triage 派 backport 修正時同 swe 開 tab 寫法（label 改 `rel-swe-<n>`，交接單 `handoff/<ID>-rel-swe-<n>.md`）。
- 做：同 swe-N（改 code → commit → `task_pr.py open` 開 fix PR；backport 分支只 commit＋`--seal`；出版準備分支 `prep/*` 不開 task PR，改動全部 commit（至少一個自有 commit）後在派工單 ## Reply 寫結果並通知派工者）；開出 PR 後（prep／backport：Reply 寫完後）推進器規則 2 關 tab。逾時由 rel-triage 督導（work_audit）。

## qa（臨時 tab `qa`，單一）
- 關 tab：規則 9（報告或指派的驗收檔 commit 後）；其餘情況閒置超過寬限期、無未完成驗收批次、pane 下無背景行程且無未結的 qa 單（最後進展未超過稽核門檻 2 倍），由 `scripts/py/qa_gate.py`（規則 6 之後）關閉，規則 6 下一輪重開（2026-12-14）。手動以 qa-start.sh 跑 ACCEPT 時不寫 `.qa-accept-ids`，跑完不會被規則 9 關，靠此閘門回收。
- 改 repo 內檔案用 Claude Code 原生 Edit／Write 工具（使用者 2026-12-10：「移除 codemod……回到 claude code 原本的作法」）：先 Read 再 Edit，`old_string` 從 Read 輸出逐字複製；程式碼一律用自己 worktree 的絕對路徑。機械性、由資料決定的內容寫 `scripts/py/gen_*.py` 產生器。規則見 `reference/scripts.md`「改檔工具：Edit／Write 與 Python 產生器」。
- 驗收：`ACCEPT-procedure-qa.md`——用**已部署的 ommd** 在 `boot-sandbox.sh` 沙盒逐條實測，寫 `oh-my-moda/docs/acceptance/<TaskID>.md`（最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`）與可重跑的 `oh-my-moda/tests/acceptance/<TaskID>.sh`。不判定、不改 backlog。由推進器規則 6 以 `qa-start.sh ACCEPT-procedure-qa.md` 自動開。
- 自舉：lead 收到 release（部署完成）通知後執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/qa-start.sh` 開 tab，交接單 `handoff/BOOT-PROBE-qa.md`，在沙盒跑 S1～S9，報告 `docs/bootstrap/probe-<部署hash>.md` 交 lead；報告 commit 後推進器規則 9 自動關 tab；同一部署 hash 不重測；失敗由 lead 判斷（技術異常）。
- 使用方式：`qa-start.sh USAGE-PROBE-qa.md` 實測 `docs/usage.md` 教學與依 SA REQ 驗收，報告 `docs/bootstrap/usage-<hash>.md`、`accept-<hash>.md`；不符 SA 需求交 pm、缺陷交 lead。

## review（臨時 tab `review`，同時最多 `REVIEW_CAP` 個〔預設 3〕、每 PR head 一個分頁，不佔 swe 名額）
- 由推進器規則 10b／10b-pr 以 `review-start.sh <batch id|pr/<slug>|<TaskID>-…> <PR 編號> <PR head>` 開（swe 的 task PR、批次 PR 與 coordinator 的 `pr/*` PR 共用；task PR 的 FAIL 清單格式同批次；分頁數受 REVIEW_CAP 限制，批次優先（批次占一個名額）；cwd＝`docs/coordination/.review/PR-<n>/` 審查資料；`env OMMD_AGENT_ROLE=review CLAUDE_MODA_MODEL=<審查模型> moda --setting-sources user --permission-mode dontAsk --settings <審查目錄>/review-settings.json --model <審查模型> --disallowedTools Bash,…`，未允許即拒絕、不詢問）。**審查模型**（使用者 2026-12-27：改用 NIM）：只影響 review 分頁，預設 `nim/nemotron-3.5-super-120b`（`scripts/py/review_start.py` 的 `REVIEW_MODEL_DEFAULT`），環境變數 `OMMD_REVIEW_MODEL` 覆寫（格式不合 → 不開分頁）；`--model` 在 moda 包裝的 `--model` 之後，以它為準，`~/.local/state/oh-my-moda/agent-model` 不蓋過（非 Claude 模型另設 `CLAUDE_MODA_MODEL`，固定走 litellm-moda）；覆寫成 `claude-*` 時不設 `CLAUDE_MODA_MODEL`，要 `agent-model` 為 Claude 模型才會生效，否則 moda 走 NIM 並忽略該參數。實際模型看分頁狀態列，開工紀錄 `patrol.log` 的 `[review] start` 行也記模型名。，以分頁紀錄 `docs/coordination/.review-started`（多分頁，逐行）的 pane 辨識，每個分頁各自判斷。
- 做：依 `handoff/PR-<n>-review.md` 讀自動檢查、各任務合併單與 REQ、各任務完整 diff，在 Reply 區寫判定（`**Head：**` 下一行 `**Review：** PASS|FAIL`，FAIL 逐任務 `- <TaskID>｜實作缺陷|需求待釐清｜<理由>`；`pr/*` 沒有任務，逐問題 `- <檔案>｜…｜<理由>`）。**判定標準**（2026-12-25）：只有可重現的缺陷（輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（`- …` 一行一條，不用 ｜ 格式）並判 PASS。備註不被判定解析、不列 FAIL、不算附帶條件（沿用判定 #793）。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。只審不合：作者、審查者、合併者分開，PASS 後由 platform 執行 `pr-merge.sh` 合併（使用者 2026-12-12），碰資源類／策略面（`scripts/py/pr_policy.py`）則由使用者在 GitHub 按 Merge。
- 不做：Bash、gh、改其他檔案（只寫開工紀錄那個 PR 的 review 單；edit-guard 2026-12-10 移除後無 hook 強制，靠工具組與提示約束）；不回報 AGENTS.md hash（§8.1 例外）。判定後由規則 10c 關 tab，不重啟（bypass-guard 與 restart-tabs 不處理，關閉後由推進器重開）。

## swe-ommd（常駐，以 ommd 執行，原 Status）
- 常駐一個，以 ommd 執行，**不佔 swe 名額、完工不關 tab**。
- **開工**：由推進器自動派（見「正式接任務」）；lead 要指定任務時以 `swe_ommd_dispatch.py <TaskID>` 派。派工從 main 建 worktree（正式任務 `<TaskID>-swe-<n>`，試跑 `<TaskID>-swe-ommd`），再執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh <worktree> <user|auto>`（第一次開 tab，之後同一 tab 換 worktree 重啟 ommd；權限模式由派工者決定），交接單與 worktree 同名。腳本只接受 `oh-my-moda-wt/` 下這兩種 worktree（不在主 tree 開工）。
- **送訊息**：ommd 不被 herdr 辨識為 agent，用 `herdr pane send-text <pane> "<訊息>" && herdr pane send-keys <pane> enter`；推進器／巡邏以 `docs/coordination/.ommd-tab-swe-ommd` 辨識並看畫面判斷狀態。
- **換版**：新版部署 PASS 時 `deploy-ommd.sh` 自動執行 `scripts/swe-ommd-reload.sh`——不論是否工作中都直接換版（工作中以 Ctrl+C 結束，已完成步驟保留在 session），以同一 session id 重啟新版並提示從中斷處繼續（pump 規則 12 備援），lead 不必手動處理。狀態判斷（`lib-roles.sh ommd_status`）讀 `pane read --source recent`（底部，不受捲動影響），提示列 `[名稱] > ⏵⏵ (shift+tab to cycle) esc to interrupt N agents`（ommd 0.6.0 起，只在等輸入時印）＝idle；換版以新版啟動後即記 bin，同一目標連續失敗 3 次停用到下一個部署（2026-12-14：舊判定讓換版重啟 1645 次、閒置 10 分鐘規則永不觸發，監控 pane 因此沒接續派試跑）。
- **正式接任務**（使用者 2026-12-27：「如果ok 就直接讓他上線 做事」；取代 2026-12-06「成果不進系統」）：派工一律經 `scripts/py/swe_ommd_dispatch.py`：先收有 commit 的舊試跑成果，再依 High→Medium→Low 取 backlog 中 Assignee 為 lead 的 defect（Highest 由 lead 派）；核對可派、取號、從 main 建 worktree／分支 `<TaskID>-swe-<n>`、帶入試跑 commit、寫交接單 `handoff/<TaskID>-swe-<n>.md`、啟動並送出。流程同 swe-N：本機 `cargo check --workspace --tests` 與相關 `cargo test` 通過 → commit → 以 `task_pr.py open <TaskID>` 開 task PR → review／CI 照常把關。不佔 swe 名額，但 cargo 名額共用；**同一任務不得同時派給 swe-N**。派工前核對 backlog 為 Pending／Redo、沒有開著的 PR。PR 被退回時由推進器照一般規則派 swe 修正。
- **試跑**（分支 `<TaskID>-swe-ommd`）：只用於重現缺陷或驗證新版，成果不進系統，task_pr.py 不收。
- **執行環境**：start／reload／ensure 共用 `lib-roles.sh` 的 `OMMD_LIVE_ENV`：模型讀取逾時 600 秒（限流時 litellm 最長排隊 480 秒，2026-12-28）、Bash 逾時 1800 秒（ommd 預設 30 秒，跑不完 cargo）、每回合最多 500 步。
- **閒置處理**（使用者 2026-12-27：左邊「完工後，一直用 ommd 去實際工作」）：ommd 閒置 2 分鐘（起點＝計時檔 `.pump/swe-ommd-idle` 與 `.swe-ommd-session` mtime 較晚者，`scripts/py/ommd_idle.py`），推進器在背景執行 `swe_ommd_dispatch.py auto`（紀錄 `docs/coordination/swe-ommd-auto.log`）：已開 PR／已合入／待裁決／退回 → 派下一張；還沒做完 → 提示繼續，同一任務最多 3 次，之後通知 lead 並換下一張；連續 2 張沒做完 → 通知 triage 並暫停到 ommd 換版。啟動失敗會收回剛建的 worktree、分支與交接單。工作歸屬稽核（work_audit.py）以 session 的 task 認定這張單由 swe-ommd 負責，不報 ORPHAN。
- **一律用 ommd**：第一個 pane 不得改跑 moda（要用 moda 另開 swe-N）。推進器規則 12b（`scripts/swe-ommd-ensure.sh`）在被改跑 moda 時於閒置後換回 ommd；ommd 結束回到 shell 時以原 session 重啟（30 分鐘最多 3 次，超過交 triage 查 ommd 缺陷）。
- **監控 pane**：同 tab 另一 pane（`scripts/ommd-watch-start.sh <pane>`，`handoff/OMMD-WATCH-monitor.md`），把 swe-ommd 遇到的問題分送：ommd 缺陷交 triage、需求缺口與 Claude Code 不一致交 pm。只監控與回饋，不派工、不換版、不替 ommd 做事（使用者 2026-12-27）。

## 升級與上報（原 §5）
- 同層無法解決的衝突或阻塞：架構問題升 **lead**，範圍／優先順序升 **PM**。
- 範圍擴大（新功能、改需求）：技術面經 lead、業務面經 PM 核准後才實作。
- 交接物不足：以交接單範本回 clarification request 給發送方，列明缺什麼。
- 任何角色可在驗收條件未達時把工作退回前一角色（例：review／CI FAIL → swe、qa 實測 FAIL 經 PM 判定 → swe、lead → PM 範圍不符）。

## 規範確認與不得接手（原 §8）
1. 每個角色收到交接單時，第一步 Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`，再依它的「讀取順序」Read `reference/handoff.md`（§4.1）與本檔自己角色那一節；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 的 hash（repo 版本，涵蓋 AGENTS.md 與 skill）與 `wc -l AGENTS.md` 行數；未附視為未讀規範，指派者應退回。例外：review tab 不回報，依 review 單步驟執行。
2. AGENTS.md 或 skill reference 檔（流程規則正本）變更並 commit 後，coordinator 以 `herdr agent prompt <pane> "AGENTS.md 已更新至 <hash>，請重新 Read 後回覆 hash"`（只改 reference 時寫「流程規則已更新至 <hash>：<檔名>，請重新 Read」）廣播給所有常駐角色（lead、pm、sa、platform、triage）及執行中的 swe-N。
3. lead 中斷 swe-N 後不得自行接手修改檔案：(a) 保存半成品 diff 至 `handoff/backup/<TaskID>/`；(b) 關閉該 tab 或退回；(c) 指派新實例（附原 Task ID）。lead 自行編輯程式碼或交付物一律視為 §7 的「越權」訊號。
4. 違規處置：coordinator 偵測到 lead 越權時，送 esc 中斷、保存 diff、回報使用者，由使用者決定還原或保留。

## 推送鏈（原 §9）
- PM 更新 backlog → prompt lead → lead 派工／驗證；SA 自驅分析 Claude Code 功能、完成 REQ 後通知 PM 納入 backlog → PM 排序 → prompt lead。

## 共用 Tool 框架（原 Shared Agent Skill/Script）
- Tool trait 與基底：`crates/oh-my-moda-agent/src/tool/`（`mod.rs`）；範例 `FsTool`（檔案系統）、`BashTool`（shell）；設計文件 `TOOL_FRAMEWORK_DESIGN.md`。共用 skill／腳本放 `oh-my-moda-skills` crate 或 `scripts/`。
- 用法：依 AGENTS.md「程式碼結構：模組化」——一個 tool 一個檔（`tool/<名>.rs`），實作 `Tool` trait（參考 FsTool／BashTool；錯誤處理、async、JSON 參數解析照既有慣例），在 tool 清單（`tool/builtin.rs`）依字母序登記一行；不在 main.rs 或各模式重複 `register_tool`。
- 分工：lead 維護框架與設計一致性；swe 實作新 tool＋單元測試＋文件；qa 驗證功能與邊界；platform 可整合進 CI（lint、文件產生）。

## 環境注意事項（原 Notes）
- **Rust 編譯以 GitHub Actions 為準**（使用者 2026-12-10）：cargo 閘門 `scripts/py/cargo_gate.py` 擋 oh-my-moda 主 tree、`oh-my-moda-wt/`、`ommd-sandbox/` 底下的編譯（exit 3）；**例外（使用者 2026-12-14「跑 check and test」）**：`oh-my-moda-wt/` 底下放行 `cargo check`／`cargo test`，2026-12-28 起由 `quick_test.py check` 在名額有空時使用，直接跑只作 GitHub 連不上時的備援（平常用 `scripts/py/quick_test.py` 在 GitHub Actions 跑；本機跑仍受下面名額限制），build／install／clippy 仍擋；要 ommd 執行檔用部署版（`~/.cargo/bin/ommd`，來自 CI artifact）。release.sh 的本機複核與 deploy-ommd.sh 的本機建置退路也被擋：沒有可用的 CI 結果即 FAIL。
- **驗證用 ommd 執行檔放磁碟，不放 /tmp**（2026-12-23 TMP-tmpfs-memory：/tmp 是 tmpfs，直接占記憶體；pm／sa／qa／rel-swe 的驗證執行檔每個約 260MB，22 個共 5.7G，可用記憶體降到約 3G）：放 `/home/ubuntu/Workspace/ommd-sandbox/<角色>/`（例：pm 用 `ommd-sandbox/pmbin/`），用完即刪。推進器規則 16 (d) `scripts/py/tmp_gc.py` 只自動清 `/tmp/ommd-*` 測試殘留（產品的 `/tmp/ommd-<uid>` scratchpad 樹、`/tmp/ommd-<uuid>`、`/tmp/ommd-settings-override.json` 不動）；/tmp 內閒置 > 100MB 的檔案（含 `ommd-*` 內）一律不自動刪，只通知 coordinator，由擁有角色自行刪除或搬移。
- **Rust 編譯同時最多 2 個**（使用者 2026-12-08；2026-12-14 起 swe worktree 的 cargo check／test 也用這些名額）：`~/.local/bin/cargo` → `scripts/cargo-limit.sh`（PATH 排在 `~/.cargo/bin` 前），build／check／test／install／clippy 等先取 `~/.local/state/oh-my-moda/cargo-slots/` 名額，滿了排隊（stderr 印「排隊等待名額」與佔用者），cargo 結束即釋放（cargo 以子程序執行、名額鎖 fd 不傳給子孫，cargo test 留下的孤兒行程不會佔住名額）；名額數 `CARGO_LIMIT`。出版建置（release.sh 本機 build／test、deploy-ommd.sh 本機建置）設 `CARGO_LIMIT_CLASS=release`：先用出版專用名額 `release.lock`、再排一般名額，一般呼叫不得用 release.lock（2026-12-09）；owner 記錄的程序已結束而鎖仍被持有時，排隊訊息印「owner 已結束但鎖仍被持有：<fuser 結果>」。**不得以 `~/.cargo/bin/cargo` 繞過**。
- **共用 target 目錄不得混用 worktree**（2026-12-23 REGRESS-verdict-gate 第 8 點：rel-swe-20262262 在 v0.9.0、v0.10.0 證實編譯連到別條線的 crate，同名 crate 雜湊相同、cargo 只比檔案時間）：以 `CARGO_TARGET_DIR`／`--target-dir` 共用 target 目錄時，切換 worktree 前先 touch 全部工作區 crate 的 src（`find <worktree>/oh-my-moda/crates -name '*.rs' -exec touch {} +`）確認全部重新編譯，或改用各 worktree 自己的 target（`unset CARGO_TARGET_DIR`）；派工單要求共用 target 以省磁碟時須一併寫明。cargo-gate 在 `<target>/.ommd-last-worktree` 記錄上次使用的 worktree，與本次不同時 stderr 印提醒（`CARGO-GATE NOTE 共用 target …`），只提醒不擋。
- **sccache 編譯快取**（使用者 2026-12-08）：cargo-limit.sh 取得名額後，`RUSTC_WRAPPER` 未設且 `~/.local/bin/sccache`（`scripts/sccache-install.sh` 安裝）存在時自動設為 sccache（快取 `~/.cache/sccache`，上限 30G；伺服器走 `$XDG_RUNTIME_DIR/sccache.sock`、以乾淨環境啟動），跨 worktree 共用依賴 crate 的編譯結果；debug incremental 下工作區 crate 不進快取（預期行為，不關 incremental）。出版／部署建置不用共用快取（deploy-ommd.sh 設 `OMMD_NO_SCCACHE=1`；cwd 在 batch／release／hotfix worktree 也自動停用）。要停用時 `RUSTC_WRAPPER= cargo …`。
- ommd 需 moda 模型端點與 API key（`~/.claude/settings.json` 或環境變數）。
- 建立 tab 範例（先確認 `test "${HERDR_ENV:-}" = 1`）：
  ```bash
  herdr tab create --workspace wD --label <label> --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
  herdr tab rename <tab_id> <label>          # 選用，tab_id 取自 create 回應
  herdr pane list --workspace wD             # 查 pane_id
  herdr pane run <pane_id> "moda"
  herdr pane split --current --direction down --cwd "$PWD" --no-focus   # 選用：監看 pane
  ```

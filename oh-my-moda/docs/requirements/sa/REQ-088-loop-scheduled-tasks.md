# 功能說明
`/loop` 是 Claude Code 內建的 bundled skill，讓提示詞在 session 存續期間依間隔重複執行；可指定固定間隔（如 `/loop 5m check the deploy`）、省略間隔由 Claude 自行決定節奏、或不給 prompt 執行內建維護 prompt（或 `loop.md`）。底層由 session 範圍的排程工具 `CronCreate`/`CronList`/`CronDelete` 實作。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/scheduled-tasks（2026-12 擷取）：
- `/loop [interval] [prompt]` 三種型態：
  - `interval` + `prompt` → 固定排程（Claude 轉成 cron，回報 cadence 與 job id）；interval 可前置為裸 token（`30m`）或後置子句（`every 2 hours`）；單位 `s`/`m`/`h`/`d`；秒數無條件進位到分（cron 最小粒度為分）；不能整除的間隔（如 `7m`、`90m`）會被四捨五入到最近可排的間隔並告知使用者。{: .doc}
  - 只有 `prompt` → Claude 每次迭代後在 1 分鐘至 1 小時之間自選間隔（依觀察到的狀態），並印出該次選擇的延遲與理由；可用 Monitor 工具免輪詢（若可用）。{: .doc}
  - 只有 interval 或完全省略 → 執行內建維護 prompt（依序：接續未完成的對話工作 → 處理當前分支 PR（review comments、失敗 CI、merge conflict）→ 無待辦時做 bug hunt／簡化清掃）；可在 `.claude/loop.md`（專案層，優先）或 `~/.claude/loop.md`（使用者層）覆寫；超過 25,000 bytes 截斷；編輯 `loop.md` 下次迭代生效。{: .doc}
- interval 省略且動態選間隔、以及內建維護 prompt，在 Bedrock／AWS Claude Platform／Agent Platform／Foundry 或關閉 feature-flag 抓取時需 Claude Code v2.1.248+；其餘 provider 無此限制。{: .doc}
- 可對 skill 使用：`/loop 20m /review-pr 1234` 每次迭代重跑該 skill；僅 Claude 可自行 invoke 的 skill 會被執行，其餘（內建指令、`disable-model-invocation: true` 的 skill、被 `skillOverrides`／`Skill` deny rule 排除的 skill、MCP prompts）一律以純文字送出而非執行。別名：`/proactive`。{: .doc}
- 停止方式：self-paced 迴圈在等待下次迭代時按 `Esc`（空提示符）停止，或在 idle 時按 `Ctrl+C`（attached background session 除外）；固定間隔迴圈只能請 Claude 取消（如「cancel the deploy check loop」），`Esc`/`Ctrl+C` 無效；self-paced 迴圈也可由 Claude 自行以 `ScheduleWakeup stop: true` 結束；所有迴圈 30 天後自動到期（v2.1.330 前為 7 天，舊版建立的任務保留 7 天）。{: .doc}
- attached background session 中，idle 時按兩次 `Ctrl+C`（空提示符）detach，self-paced 迴圈繼續執行；要停止須在 detach 前按 `Esc`（v2.1.295+）。{: .doc}
- 一次性提醒：以自然語言描述（如「remind me at 3pm to …」），Claude 建立單次觸發且觸發後自刪的任務。{: .doc}
- `CronCreate`：5 欄 cron（`minute hour day-of-month month day-of-week`），支援 `*`、單值、`*/n`、範圍、逗號列表；dow 用 0 或 7 = Sunday；不支援 `L`/`W`/`?` 與名稱別名（`MON`、`JAN`）；dom 與 dow 同時限定時為 OR（vixie-cron 語義）。`CronList` 列出 id、排程、下次執行時間與 prompt；`CronDelete` 依 8 字元 id 刪除；每個 session 最多 50 個排程任務。{: .doc}
- 時區：全部以本機時區解讀；scheduler 每秒檢查、低優先權入列；排程提示在回合之間觸發，不會在 Claude 回應中途插入；Claude 忙碌時順延到回合結束。{: .doc}
- Jitter：`*/5 * * * *` 以外的週期任務會延後最多「到下次執行間隔的一半」且上限 30 分鐘；`*/5` 特殊：提前 15 秒觸發（避開 cache TTL）；一次性任務排在整點／半點者會提前最多 90 秒（其他分鐘不偏移）。{: .doc}
- `CLAUDE_CODE_DISABLE_CRON=1` 可完全停用 scheduler：`CronCreate` 與 `/loop` 不可用、既有任務停止觸發；但 `.claude/scheduled_tasks.json` 已存任務時 `CronList`/`CronDelete` 仍可用以便清理。{: .doc}
- 限制：任務僅在 Claude Code 執行中且 idle 時觸發；關閉終端機即停止（background session 可帶著 `/loop` 繼續跑）；錯過的觸發不補跑（忙碌期間錯過＝回合結束後只補一次）；`--resume`/`--continue` 會還原未到期的 `CronCreate` 任務（已到期與一次性過期任務不還原）；background/monitor 等背景程序不會被還原。{: .doc}
- 與其他排程機制分工：`/loop`=session 內快速輪詢；cloud scheduled tasks（routines）=雲端、免機器、可靠；Desktop scheduled tasks=本機、免開 session；GitHub Actions=CI 觸發。{: .doc}

# 使用者故事
作為開發者，我想在 session 裡說一句「每 5 分鐘看一下 deploy 好了沒」，讓它自動輪詢並回報；不想輪詢時按 Esc 就停；重開機後也能還原還沒跑的任務；也能用「3 點提醒我 push」建立一次性提醒。

# 功能需求 (FR)
- FR-088-01：系統必須實作 `/loop [interval] [prompt]` 三型態：固定間隔（前置 bare token 或後置 `every …` 子句，單位 s/m/h/d）、動態間隔（無 interval，每次迭代在 1m–1h 間自選並印出延遲與理由）、無 prompt（內建維護 prompt 或 `loop.md` 覆寫；專案層優先於使用者層，>25,000 bytes 截斷，編輯即時生效）。
- FR-088-02：interval 轉 cron 時，秒數無條件進位到分；無法整除的間隔必須四捨五入到最近可排間隔並明確告知使用者實際選用值。
- FR-088-03：必須實作 `CronCreate`（5 欄 cron、`*`／單值／`*/n`／範圍／逗號）、`CronList`（列出 id、排程、下次執行時間、prompt）、`CronDelete`（8 字元 id）；每 session 上限 50 個任務；vixie-cron 語義（dom/dow 為 OR；dow 0/7=Sunday；不支援 `L`/`W`/`?`/名稱別名）。
- FR-088-04：排程提示只能在回合之間觸發；Claude 忙碌時延後到回合結束；一次回合最多補一個積壓的觸發（不逐次補跑）。
- FR-088-05：Jitter 規則：`*/5 * * * *` 提前 15 秒；其他週期任務延後最多 min(間隔/2, 30 分鐘)；整點／半點的一次性任務提前最多 90 秒；其他一次性任務不偏移；`CronList` 與 `CronCreate` 結果列必須顯示實際下次執行時間。
- FR-088-06：週期任務 30 天後自動到期（觸發最後一次後刪除；舊版 7 天 → 向後相容保留舊任務的 7 天上限）；`--resume`/`--continue` 必須還原未到期的 `CronCreate` 任務，已到期／時點已過的一次性任務不還原。
- FR-088-07：`Esc`（空提示、self-paced 等待中）停止迴圈並顯示 `Pending wakeup cancelled`；固定間隔迴圈 `Esc`/`Ctrl+C` 不得停止，須經對話請求取消；Claude 可以 `ScheduleWakeup(stop: true)` 自行終止 self-paced 迴圈。
- FR-088-08：attached background session 中，idle 狀態雙擊 `Ctrl+C`（空提示）僅 detach、不停止 self-paced 迴圈；後續該迴圈照常觸發。
- FR-088-09：所有排程以本機時區解讀；`CLAUDE_CODE_DISABLE_CRON=1` 必須停用整個 scheduler（`/loop`、`CronCreate` 不可用、既有任務不再觸發），且 `CronList`/`CronDelete` 在 `.claude/scheduled_tasks.json` 存在時仍須可用於清理。
- FR-088-10：以自然語言建立一次性提醒（「remind me at 3pm …」）必須轉成單次 cron 任務，觸發後自動刪除。
- FR-088-11：`/loop` 的 prompt 若為 skill 參照，僅當該 skill 可由模型自動 invoke 時才以 skill 執行；否則以純文字送出（內建指令、`disable-model-invocation: true`、`skillOverrides` 排除、`Skill` deny rule、MCP prompts）。
- FR-088-12：動態間隔會話中的 self-paced wakeup 必須呈現在 scheduled task list 中，且以一次性任務列示；`:00`/`:30` 的 wakeup 可提前執行。

# 非功能需求 (NFR)
- NFR-088-01：排程精度以 cron 分鐘粒度為上限；scheduler 輪詢週期 ≤ 1 秒；入列為低優先權，不阻塞使用者輸入。
- NFR-088-02：`.claude/scheduled_tasks.json` 若出現在 symlink 的 `.claude` 目錄或 symlink 檔案路徑上，`CronCreate` 必須報錯而非寫入（防路徑攻擊）。
- NFR-088-03：任務定義持久化（feature-flag 關閉時存 `.claude/scheduled_tasks.json`）；重啟/還原時不得遺失未到期任務（FR-088-06）。
- NFR-088-04：`CronList`/`CronDelete` 在 scheduler 停用但檔案存在時的降級行為不得報錯崩潰。

# 驗收條件（可測試）
- AC-088-01：`/loop 5m check the deploy` 建立任務；`CronList` 顯示 id、`*/5 * * * *` 排程、下次執行時間；5 分鐘後觸發一次；每次觸發為新回合且不中斷進行中的回合（以 mock 時鐘或短間隔重現）。
- AC-088-02：`/loop check the deploy`（無 interval）每次迭代印出自選的延遲（1m–1h）與理由；`Esc` 停止後不再觸發，並出現 `Pending wakeup cancelled`。
- AC-088-03：`.claude/loop.md` 存在時，裸 `/loop` 使用其內容；移除後回退內建維護 prompt；檔案 >25KB 時截斷。
- AC-088-04：建立週期任務 `0 * * * *`，實際觸發時間比整點延後 0–30 分鐘（本例可為 0–30 分鐘隨機延後）；建立一次性任務 `0 9 * * *`，觸發時間介於 08:58:30–09:00 之間（提前 ≤90 秒）；建立一次性任務 `3 9 * * *`，觸發時間恰為 09:03（不偏移）；`*/5 * * * *` 任務每次於前次後 4 分 45 秒觸發。
- AC-088-05：建立 50 個任務後第 51 個被拒絕並給出明確錯誤。
- AC-088-06：`CLAUDE_CODE_DISABLE_CRON=1` 啟動後 `CronCreate` 失敗、既有任務不觸發，但 `CronList` 在 `.claude/scheduled_tasks.json` 存在時仍可列出並可 `CronDelete`。
- AC-088-07：`--resume` 還原未到期週期任務與未來的一次性任務；已過期任務不出現在 `CronList`。
- AC-088-08：週期任務建立 30 天後自動觸發最後一次並刪除（以偽造建立時間驗證）。
- AC-088-09：`.claude/scheduled_tasks.json` 為 symlink 時 `CronCreate` 回報錯誤且不寫入。
- AC-088-10：`/loop 20m /some-skill` 在 skill 為 `disable-model-invocation: true` 時以純文字送出；否則以 skill 執行。

# 相依
- REQ-064-background-session（background session 與 `/loop` 的去向；見 REQ-084 agent view）。
- REQ-007-skills（skill 自動 invoke 資格判定 FR-088-11）。
- REQ-038-resume（`--resume`/`--continue` 還原語義）。
- REQ-011-config-layers（`loop.md` 專案層/使用者層優先序）。

# 建議里程碑
M2 — session 內自動化的核心；先做 cron 引擎 + `CronCreate`/`CronList`/`CronDelete`，`/loop` 為薄包裝。

# 開放問題
- `loop.md` 覆寫僅對「無 prompt 的 `/loop`」生效——oh-my-moda 是否也允許 per-project 預設 prompt 進 settings.json？
- cron 任務持久化檔案格式（`.claude/scheduled_tasks.json`）的 schema 是否公開、是否需向後相容保證？
- `CLAUDE_CODE_LOOP_KEEPALIVE`（self-paced 迴圈多一次 20 分鐘後續）是否納入？文件僅提及 env var，未詳述語義。

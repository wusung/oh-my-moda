# AGENTS Workflow for oh-my-moda

oh-my-moda 以 herdr 多 tab（workspace `wD`）讓多個 agent 分工開發 ommd。本檔只放**產品原則**與**規則索引**；流程、角色、交接、出版、防護、自動化的規則正本都在工作流 skill `/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/`（SKILL.md 導覽＋`reference/*.md`），本檔不重複。

## 讀取順序（每個角色）

1. 收到交接單：Read 本檔，再 Read `/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/handoff.md`（派工與執行紀律，原 §4.1）與 `/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/roles.md` 自己角色那一節；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`（review tab 例外，見 roles.md 原 §8）。
2. 做到哪一步就讀對應的 reference 檔（下表）；交接單、腳本或 hook 訊息引用「原 §N」時，依下表找檔。
3. 衝突時：產品原則以本檔為準；流程細節以 reference 檔為準；文件與腳本實際行為衝突時以腳本為準，並回報 coordinator 修正文件。

## 產品原則

- **對標 Claude Code**：ommd 與 Claude Code 行為不一致時，一律以 Claude Code 為目標，包括參數、預設互動、`-p` 語意、斜線命令、設定位置。既有 REQ 或實作與 Claude Code 衝突時，視為缺口。例外只限 moda 平台本身的需要（例：模型清單來自 moda 端點、moda 所有模型可選），須記錄理由並經 PM 核准。
- **需求與技術細節由 PM／Lead 自行決定，不問使用者**：需求範圍、開放問題（OQ）、相容策略、排序 → PM 裁決；技術做法、檔案處置、還原與否、gitignore、測試方式 → Lead 裁決；任務出問題時「排除（延到下一版）或修到好」→ Lead（擋出版的由 triage）依現有資源與需求重要性自行裁決（使用者 2026-12-08），排除由 PM 以 release-plan.sh 照做。決定與理由寫在交接單 Reply 區，不列「待使用者裁決」。只有權限、破壞性且不可逆的操作（刪除使用者資料、改寫歷史、碰遠端）、資源上限、合約成本才上報使用者。
- **模型由使用者決定**：各角色不以「換模型」作為解法上報。遇到幻覺時，用事實核對、拆小任務、每步附輸出處理。
- **報告不可盡信**：宣稱 PASS 不等於完成。部署與驗收一律以原始碼、`cargo test` 實跑、已部署執行檔實測為準。事件紀錄見 `tasks/evidence-history.md`。
- **憑證**：不讀取、不印出、不傳遞 `~/.config/litellm-moda/master_key` 與 `~/.config/claude-oauth/*`；程式碼、測試、log 不得含金鑰。
- coordinator 的工作規則見 `tasks/coordinator.md`；歷次事件見 `tasks/evidence-history.md`。
- **改流程時同一個 commit 更新對應的 reference 檔**；不要把 reference 已有的規則再寫回本檔。

## 規則索引（原 AGENTS.md 章節 → skill 檔）

| 原章節 | 內容 | 正本 |
|---|---|---|
| Status、Overview、Decision vs Implementation、Multi-Instance Roles、Lead、Platform 部署、§1、§4.3、§5、§6、§8、§9、Shared Agent Skill/Script、Notes、Example Session | 角色、pane ID、swe 上限與命名、swe-ommd、使用者對接、升級、規範確認與不得接手、cargo 同時最多 2 個 | `reference/roles.md` |
| Git Worktree §1～5、頂層 §3 Standard Workflow、§4.2 A～D | swe worktree、合併單、platform 批次（batch-merge／PR／review／逾時／撤下）、合入定義、需求入口、變更控制、驗收、QA 抽審 | `reference/lifecycle.md` |
| Git Worktree §6、changelog | 版號線、release 分支、候選版／正式版、cadence、排除／略過／hotfix、changelog、push | `reference/release.md` |
| §2、§4、§4.1 A／B、§7 | 交接矩陣、交接機制與範本、派工與 Tool 使用寫法、coordinator 收件三種、卡住的 agent | `reference/handoff.md` |
| Git Worktree §7、§8、git 端防護 | 禁止的 git 指令與腳本例外、git hooks、hooks 擋什麼 | `reference/guards.md` |
| 產品原則「事件觸發為主」、推進器 | 監看原則（事件＋≥5 分鐘備援）、watchdog、推進器規則 | `reference/automation.md` |
| — | 腳本用途與輸出契約 | `reference/scripts.md` |

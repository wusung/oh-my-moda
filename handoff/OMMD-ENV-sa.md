**Task ID:** OMMD-ENV（使用者需求：環境變數與設定檔去 anthropic 命名）
**From:** coordinator（使用者在 tab 1 提出，依 AGENTS.md §4.3 轉 SA）
**To:** sa（wD:p18）→ 寫 REQ 交 pm（wD:pW）登錄
**Background:**
使用者 2026-12-05 原話：「ANTHROPIC_BASE_URL 變數或是設定檔案有關 anthropic 要改為 ommd or OMMD」。
現況：ommd 以 `ANTHROPIC_BASE_URL`、`ANTHROPIC_AUTH_TOKEN`／`ANTHROPIC_API_KEY`、`ANTHROPIC_MODEL`、`ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL` 取得端點、金鑰與模型（錯誤訊息實測：`no API key configured … set model.api_key, ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY`），並讀 `~/.claude/settings.json`。

**注意：** 這與產品原則「對標 Claude Code（含設定位置）」衝突，屬使用者直接指示的 moda 平台例外；REQ 須寫明理由並經 PM 核准（AGENTS.md「產品原則」）。

**Scope（方向，細節由 SA 撰寫）：**
1. 盤點 ommd 讀取的所有 `ANTHROPIC_*` 環境變數、與 anthropic／claude 命名相關的設定檔路徑與設定鍵（含 `~/.claude/`、`CLAUDE.md` 是否在範圍內——請向使用者確認或列為開放問題）。
2. 定義對應的 `OMMD_*` 環境變數與 ommd 自己的設定檔位置。
3. 相容策略：舊的 `ANTHROPIC_*`／`~/.claude/` 是否仍接受作為後備、優先順序、是否印棄用警告——列為開放問題給 PM 裁決。
4. 可測試的驗收條件（以假端點測試，不打真實模型、不使用真實金鑰）。

**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md（產品原則、§4.3）。
2. 用 rg 盤點 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates 內 `ANTHROPIC_` 與 `.claude` 的使用處，附 `rg -c` 實測數字。
3. Write REQ 至 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/，附使用者原話與日期；只 commit 該檔。
4. `herdr agent prompt wD:pW "請登錄 <REQ 絕對路徑>（使用者 2026-12-05 要求：ANTHROPIC 命名改為 OMMD）"`，貼回傳 JSON。

**Notes:** 不要載入任何 skill；不用通知 coordinator。

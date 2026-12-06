**Task ID:** TOOLS-PARITY（ommd 專用工具與 Claude Code 對齊測試）
**From:** coordinator → **To:** qa
**使用者原話（2026-12-06）：**「測試是否專用工具是否有對齊 claude code，有缺的讓 lead/pm/sa 實作」
**受測版本：** 已部署 ommd（`jq -r '.hash,.bin' ~/.local/state/oh-my-moda/deployed.json`，本輪 8a95f74）；只在 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh` 建的沙盒內執行（`ommd-moda` 啟動；不得在主 tree／worktree 跑 ommd）。
**背景：** coordinator 實測 ommd 模型自述的工具只有 `Agent, bash, create_subagent, edit, get_subagent, list_subagents, multi_tool_parallel, read, terminate_subagent, write`，缺 grep／glob 等（handoff/CC-AGENTLOOP-sa-pm-lead.md 末段）。另：使用者已裁決專用工具將「預設停用、`--tools` 開啟」（handoff/BUILTIN-TOOLS-OFF-sa-pm-lead.md）——本測試比的是**開啟時**工具本身是否對齊。

## 步驟
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md（Received 附 hash 與行數）。
2. **Claude Code 基準**：你自己就在 Claude Code（moda）裡——列出你可用的內建工具，逐一記下名稱、參數（名稱／型別／必填／預設）、關鍵行為（例：Read 的 offset/limit、預設行數上限、行號格式、讀圖片/PDF/notebook；Edit 的 old_string 唯一性、replace_all、須先 Read、找不到時報錯；Write 覆寫既有檔須先 Read；Grep 的 output_mode／-A/-B/-C／-i／glob／type／multiline／head_limit；Glob 依修改時間排序；Bash 的 timeout／run_in_background；TodoWrite、WebFetch、WebSearch、NotebookEdit、Agent/Task 等）。來源註明「自身工具定義」或 Claude Code 官方文件 URL。
3. **ommd 實際工具組**：找出 ommd 真正送給模型的工具定義（名稱、description、參數 schema）——可讀 main 的原始碼（`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/tool/`、`crates/oh-my-moda-cli/src/main.rs` 註冊處），並以 `OMMD_DEBUG=1` 或 `-p --output-format json` 實測核對（模型自述不可當證據）。
4. **逐工具行為實測**（沙盒內，每項附真實輸出）：對步驟 2 的每個關鍵行為設計一個 `ommd-moda -p "…明確指定用 <工具>…" --permission-prompts auto` 案例，判定 ✅一致／⚠️部分／❌缺少。
5. 寫報告 `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/tools-parity-8a95f74.md`：對照表（CC 工具｜ommd 對應｜參數差異｜行為差異｜證據｜判定），最後列「缺口清單」（每項一句話＋建議優先序）。
6. **缺口交辦**（使用者要求有缺的就實作）：寫 `/home/ubuntu/Workspace/oh-my-moda/handoff/TOOLS-PARITY-gaps-sa-pm-lead.md`（缺口清單＋報告路徑），`herdr agent prompt` 分別送 sa（wD:p18：寫／補 REQ，對照 REQ-001、REQ-016、REQ-013、REQ-070）、pm（wD:pW：登錄排序）、lead（wD:pT：派工）。需求／技術細節由他們決定，不問使用者、不送 coordinator。
7. 最後 commit 報告與交辦單（只提交這兩個檔：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "TOOLS-PARITY: …" -- <兩個檔>`）。commit 後推進器會自動關本 tab，所以 commit 放最後。

**Notes：** 不要載入任何 skill；每個結論附 tool 真實輸出；不修改程式碼。

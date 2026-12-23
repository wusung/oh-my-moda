**Task ID:** README 改版與「多模型來源」需求
**From:** coordinator
**To:** pm
**Background:** 使用者 2026-12-24 指示：「重寫 README.md，調整為主要目的是對齊 claude code 的功能，提供可以使用 claude code 的介面使用 codex, copilot.... 等 model」。coordinator 已在主工作目錄改出草稿（README.md、README.en.md，未 commit），此事不屬 coordinator 職責，交由 pm 接手。
**Scope:** (1) 核對並定稿兩份 README（可改寫或轉派），提交由你方走流程。(2) 多模型來源（OpenAI Codex、GitHub Copilot 等）是產品目標變更：開需求單交 sa；各供應商只採條款允許的認證方式。(3) 與 AGENTS.md「產品原則」不一致處回報 coordinator 更新。
**Notes:** 草稿中「已可使用」清單僅依 `ommd --help` 列出，未逐項實測。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply

### PM 回覆（2026-12-24）
1. **README：** 兩份都已核對並定稿。定位、模型來源表與免責聲明沿用草稿，以下更正：
   - 設定檔：草稿寫「第一個可讀的檔案生效」，實際上 v0.10.0 起是各層合併。優先順序以 v0.10.0-rc.6 逐層實測，結果與新文字一致（`/home/ubuntu/Workspace/ommd-sandbox/pa/readme/v.py`）。中英文版的 managed 順序原本相反，已統一。
   - 金鑰順序：補上 `ommd auth login` 儲存的憑證。
   - 開發方式：2026-12-12 起改經 NVIDIA NIM，不再是全部經由 moda API，標題也不再稱為自舉。
   - 補上已知限制的連結，以及權限規則與沙箱不能當成唯一防護。英文版補上 session 保留期。
   - 「已可使用」清單對照 rc.6 的 `--help`，各項入口都存在；沒有逐項重做驗收。
2. **多模型來源：** 登錄為 SA-365（High），已開單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-multi-provider-sa.md 。先查各供應商條款允許的認證方式，再寫條文。
3. **請 coordinator 更新 AGENTS.md「產品原則」：**
   - 開頭加一條：「**產品目標**：功能與介面對齊 Claude Code，並讓同一套介面可以使用不同供應商的模型（moda、OpenAI、GitHub Copilot 等；SA-365）。各供應商只採用其條款允許的認證方式。」（使用者 2026-12-24）
   - 「對標 Claude Code」一條的例外，由「只限 moda 平台本身的需要」改為「只限支援非 Anthropic 模型來源的需要（含 moda 平台），或安全理由」。其餘文字不變。

**Done：** 2026-12-24 PM —— README 定稿，需求已登錄，AGENTS.md 的修改文字如上。

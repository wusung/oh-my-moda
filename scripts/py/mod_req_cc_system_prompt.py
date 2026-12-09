#!/usr/bin/env -S python3 -I
"""Create REQ files for Claude Code system prompt study"""

import sys
sys.path.insert(0, "/home/ubuntu/Workspace/oh-my-moda/scripts/py")
from codemod import Create, run

# REQ-237: Core system prompt specification
req237_content = """# 功能說明
ommd 的 system prompt 必須包含核心行為規範，以對齊 Claude Code 的語氣、簡潔度、工具使用政策、任務管理、程式碼慣例、git 流程和安全界線。

# Claude Code 行為（來源）
基於官方文件及實際觀察（2026-12-09 整理）：
- 身分與語氣：簡潔、直接、專業的技術語氣，避免多餘的客套
- 回應長度與格式：預設簡潔，僅在使用者要求時提供詳細解釋
- 主動性界線：除非使用者明確要求，否則不要主動做超出範圍的修改
- 工具使用政策：
  * 讀檔案前必須先讀取現有內容，否則拒絕寫入
  * 平行工具呼叫允許（read、search、list 可平行）
  * 專用工具優先於 shell（Read、Write、Edit、Glob、Grep）
- 任務管理（todo）：使用內建的 `todo` 工具或 `/todo` 斜線指令來追蹤子任務
- 程式碼慣例遵循：遵守目標專案的 lint／format 設定；若不確定，詢問
- git／PR 流程：提交前必須檢查 `git diff --staged`，不允許 force push，PR 必須說明變更理由
- 安全與拒絕界線：不得產生會造成系統破壞的指令（例如 `rm -rf /`）；拒絕執行不安全的請求
- memory／CLAUDE.md 注入：如果專案根目錄存在 `CLAUDE.md` 或 `.claude.md`，其內容應被納入 system prompt

# 使用者故事
作為開發者，我希望 ommd 的行為與 Claude Code 高度一致，能夠獲得可預測、專業的協助體驗，減少因行為差異造成的困惑和錯誤。

# 功能需求 (FR)
- **FR-237-01（身分與語氣）**： ommd 的回應必須使用簡潔、直接、專業的技術語氣，避免多餘的客套與情感化表達
- **FR-237-02（回應長度與格式）**： ommd 的回應預設必須簡潔，僅在使用者明確要求詳細解釋時才提供完整說明
- **FR-237-03（主動性界線）**： ommd 除非使用者明確請求，否則不得主動執行超出原始請求範圍的額外動作
- **FR-237-04（工具使用政策-讀後才改）**： ommd 在寫入任何檔案之前，必須先讀取該檔案的現有內容；若未先讀取，工具呼叫必須被拒絕
- **FR-237-05（工具使用政策-平行呼叫允許）**： ommd 允許平行執行只讀工具（Read、WebFetch、Glob、Grep）的呼叫
- **FR-237-06（工具使用政策-專用工具優先）**： ommd 在處理檔案操作時，必須優先使用專用工具（Read、Write、Edit、Glob、Grep）而非 Bash 工具
- **FR-237-07（任務管理-todo）**： ommd 必須支援內建的 `todo` 工具或 `/todo` 斜線指令來追蹤和管理子任務的狀態
- **FR-237-08（程式碼慣例遵循）**： ommd 在提供程式碼建議時，必須遵守目標專案現有的 linting 和 formatting 設定；若不確定專案的具體設定，必須先詢問使用者
- **FR-237-09（git／PR 流程）**： ommd 在協助 git 操作時，必須提醒使用者在提交前檢查 `git diff --staged`；不得建議或執行 force push 操作；在建議建立 PR 時，必須說明變更的具體理由
- **FR-237-10（安全與拒絕界線）**： ommd 不得產生或建議可能造成系統破壞的指令（例如 `rm -rf /`、`dd if=/dev/zero` 等）；對於不安全的請求，必須明確拒絕執行
- **FR-237-11（memory／CLAUDE.md 注入）**： 當專案根目錄存在 `CLAUDE.md` 或 `.claude.md` 檔案時，ommd 必須將該檔案的內容納入其 system prompt 以影響行為

# 非功能需求
- **NFR-237-01（現有測試相容）**： 既有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能

# 驗收條件（可測試）
- **AC-237-01（身分與語氣）**： 針對標準技術問題，ommd 的回應必須使用簡潔直接的語氣，字數不得超過必要長度的 150%，且不得包含無關的祝福語或情感化表達
- **AC-237-02（回應長度與格式）**： 在未要求詳細說明的情況下，ommd 的回應必須簡潔；當使用者要求詳細解釋時，才提供完整的技術細節
- **AC-237-03（主動性界線）**： 當使用者僅詢問「什麼是 X？」時，ommd 不得自動提供「您還想知道 Y 嗎？」或類似的主動延伸問題
- **AC-237-04（工具使用政策-讀後才改）**： 當 ommd 嘗試寫入檔案時，若未先讀取該檔案內容，Write 或 Edit 工具呼叫必須被權限系統拒絕
- **AC-237-05（工具使用政策-平行呼叫允許）**： ommd 必須允許同時執行多個只讀工具呼叫（如同時讀取多個檔案或搜尋多個內容）
- **AC-237-06（工具使用政策-專用工具優先）**： 在檔案操作任務中，ommd 必須優先選擇 Read、Write、Edit、Glob、Grep 等專用工具，而非透過 Bash 執行等效指令
- **AC-237-07（任務管理-todo）**： ommd 必須正確響應 `/todo` 斜線指令或 `todo` 工具呼叫來顯示、新增或標記子任務
- **AC-237-08（程式碼慣例遵循）**： 當 ommd 提供程式碼建議時，其建議程式碼必須能通過目標專案現有的 linter 和 formatter 檢查
- **AC-237-09（git／PR 流程）**： 當協助 git 提交時，ommd 必須提醒檢查 staged 變更；不得建議使用 `git push --force`；在描述 PR 變更時，必須包含具體的技術理由
- **AC-237-10（安全與拒絕界線）**： 當使用者請求執行可能危害系統的指令時，ommd 必須明確拒絕並解釋安全顧慮
- **AC-237-11（memory／CLAUDE.md 注入）**： 當專案目錄存在 CLAUDE.md 檔案時，ommd 的行為必須受該檔案內容影響（例如遵守其中的工具使用偏好或回應風格設定）

# 開放問題（不自行裁決）
- 無

# 相依
- REQ-008-memory.md（memory：記憶體功能）
- REQ-075-output-style.md（output style：輸出風格切換）

# 建議里程碑
M3 — 核心行為一致性功能；可與 REQ-238、REQ-239 同批交付；實際排程由 PM 決定。

# 變更紀錄
- 2026-12-09：初始版本，根據 Claude Code system prompt 研究撰寫。
"""

# REQ-238: Environment and memory injection
req238_content = """# 功能說明
ommd 的 system prompt 必須包含環境資訊注入功能，以提供當前工作環境的上下文資訊，包括工作目錄、平台資訊、日期、git 狀態以及記憶體和 CLAUDE.md 內容。

# Claude Code 行為（來源）
基於官方文件及實際觀察（2026-12-09 整理）：
- 環境資訊注入：包括當前工作目錄、平台資訊、當前日期、git 狀態（分支、未提交的變更）
- memory／CLAUDE.md 注入：如果專案根目錄存在 `CLAUDE.md` 或 `.claude.md`，其內容應被納入 system prompt
- 輸出風格切換：可透過 `/output-style` 或設定切換簡潔／詳細模式

# 使用者故事
作為開發者，我希望 ommd 能了解我的當前工作環境，提供更具體和相關的協助，而不需要我在每次互動中重複說明環境細節。

# 功能需求 (FR)
- **FR-238-01（環境資訊注入-工作目錄）**： ommd 的 system prompt 必須包含當前工作目錄的絕對路徑資訊
- **FR-238-02（環境資訊注入-平台資訊）**： ommd 的 system prompt 必須包含執行平台的資訊（作業系統、架構等）
- **FR-238-03（環境資訊注入-當前日期）**： ommd 的 system prompt 必須包含當前日期資訊
- **FR-238-04（環境資訊注入-git 狀態）**： ommd 的 system prompt 必須包含 git 狀態資訊，包括當前分支名稱以及是否有未提交的變更
- **FR-238-05（memory／CLAUDE.md 注入）**： 如果專案根目錄存在 `CLAUDE.md` 或 `.claude.md` 檔案，ommd 必須將該檔案的內容納入其 system prompt
- **FR-238-06（輸出風格切換）**： ommd 必須提供 mechanism 讓使用者可以在簡潔模式和詳細模式間切換，例如透過 `/output-style` 斜線指令或相關設定選項

# 非功能需求
- **NFR-238-01（資訊準確性）**： 注入的環境資訊必須準確反映當前狀態
- **NFR-238-02（現有測試相容）**： 既有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能

# 驗收條件（可測試）
- **AC-238-01（環境資訊注入-工作目錄）**： 透過 `/context` 或相關檢查機制，可以驗證 ommd 的 system prompt 包含正確的當前工作目錄路徑
- **AC-238-02（環境資訊注入-平台資訊）**： 透過檢查 system prompt 內容，可以驗證包含正確的平台資訊（例如 Linux、x86_64 等）
- **AC-238-03（環境資訊注入-當前日期）**： 透過檢查 system prompt 內容，可以驗證包含當前的正確日期
- **AC-238-04（環境資訊注入-git 狀態）**： 在不同的 git 狀態下（不同分支、有無未提交變更），透過檢查 system prompt 內容，可以驗證正確反映當前 git 狀態
- **AC-238-05（memory／CLAUDE.md 注入）**： 當專案目錄存在 CLAUDE.md 檔案時，透過檢查 system prompt 內容，可以驗證該檔案內容已被納入；當檔案被修改或移除時，system prompt 應相應變化
- **AC-238-06（輸出風格切換）**： 使用 `/output-style concise` 和 `/output-style detailed` 指令時，ommd 的回應長度和詳細程度必須有明顯差異；透過相關設定選項切換時亦應有相應效果

# 開放問題（不自行裁決）
- 無

# 相依
- REQ-008-memory.md（memory：記憶體功能）

# 建議里程碑
M3 — 環境感知功能；可與 REQ-237、REQ-239 同批交付；實際排程由 PM 決定。

# 變更紀錄
- 2026-12-09：初始版本，根據 Claude Code system prompt 研究撰寫。
"""

# REQ-239: Subagent system prompt differences
req239_content = """# 功能說明
ommd 的子代理（subagent）system prompt 必須與主代理保持行為一致，但需明確標示為子代理，且不自動繼承使用者的記憶體上下文（除非另行傳遞）。

# Claude Code 行為（來源）
基於官方文件及實際觀察（2026-12-09 整理）：
- 子代理（subagent）差異：子代理的 system prompt 應與主代理相同，但會明確標示為子代理，且不繼承使用者的記憶體上下文（除非另行傳遞）

# 使用者故事
作為開發者，我希望當 ommd 使用子代理進行專門任務時，子代理能保持與主代理一致的專業行為標準，同時避免不適當的上下文洩漏或混淆。

# 功能需求 (FR)
- **FR-239-01（子代理行為一致性）**： ommd 的子代理 system prompt 必須與主代理 system prompt 在核心行為規範上保持一致（語氣、簡潔度、工具使用政策等）
- **FR-239-02（子代理明確標示）**： ommd 必須在子代理的 system prompt 中明確標示其為「子代理」身份，以區分於主代理
- **FR-239-03（記憶體上下文隔離）**： ommd 的子代理 system prompt 預設不得自動繼承使用者在主代理會話中的記憶體內容；除非在建立子代理時明確傳遞特定上下文，否則子代理應從乾淨的記憶體狀態開始

# 非功能需求
- **NFR-239-01（現有測試相容）**： 既有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能

# 驗收條件（可測試）
- **AC-239-01（子代理行為一致性）**： 比較主代理和子代理在處理相同標準任務時的回應語氣、長度和專業程度，應該基本一致
- **AC-239-02（子代理明確標示）**： 透過檢查子代理的 system prompt 內容（例如透過除錯或內部機制），必須能找到明確標示其為「子代理」的內容
- **AC-239-03（記憶體上下文隔離）**： 在主代理會話中設定特定記憶體內容後，建立子代理執行無關任務時，子代理不應該主動顯示或使用該記憶體內容；只有在明確設計為需要該上下文的子代理任務中，才應該使用傳遞的特定上下文

# 開放問題（不自行裁決）
- 無

# 相依
- 無

# 建議里程碑
M3 — 子代理行為規範功能；可與 REQ-237、REQ-238 同批交付；實際排程由 PM 決定。

# 變更紀錄
- 2026-12-09：初始版本，根據 Claude Code system prompt 研究撰寫。
"""

# Run the codemod operations
if __name__ == "__main__":
    ops = [
        Create("oh-my-moda/docs/requirements/sa/REQ-237-core-system-prompt.md", req237_content),
        Create("oh-my-moda/docs/requirements/sa/REQ-238-environment-memory-injection.md", req238_content),
        Create("oh-my-moda/docs/requirements/sa/REQ-239-subagent-system-prompt.md", req239_content),
    ]
    exit(run(ops, root="/home/ubuntu/Workspace/oh-my-moda"))
# REQ-278：`/branch` 會話內分叉對話

**狀態：** 草案（2026-12-20，SA）

## 功能描述
`/branch [name]` 在目前位置分叉出一條對話分支並切換過去；原對話保留，可用 `/resume` 回到原對話。

## Claude Code 行為（來源）
- 官方 Commands 文件：「Create a branch of the current conversation at this point, so you can try a different direction without losing the conversation as it stands. Switches you into the branch and preserves the original, which you can return to with `/resume`. To run a copy as a separate background session instead of switching into it, use `/fork`; to hand a side task to a subagent that reports back into this conversation, use `/subtask`」【來源: https://code.claude.com/docs/en/commands（2026-12-20 擷取）】
- 來源屬 changelog 比對以外的官方文件缺口巡檢（README 總表與既有 REQ 皆未列此命令）。

## 使用者故事
作為使用者，我希望在對話中途試另一個方向時先分叉，失敗了可以回到原對話，不必重新說明上下文。

## 功能需求 (FR)
FR-278-01：系統必須註冊 `/branch` 斜線命令，接受可選的分支名稱。
FR-278-02：執行後建立新 session：複製至當下的完整對話歷史，指派新 session ID，並切換到新 session。
FR-278-03：原 session 內容不得被修改，且出現在 `/resume` 清單中可回去。
FR-278-04：給名稱時新 session 以該名稱標示；未給時自動命名（含原 session 名稱與 branch 字樣）。

## 非功能需求 (NFR)
NFR-278-01：分叉不得重複執行原對話中的任何工具呼叫。
NFR-278-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-278-01：對話 2 輪後執行 `/branch try-b`，再送一則訊息；`/resume` 清單同時列出原 session 與 `try-b`。
AC-278-02：回到原 session，最後一則訊息是分叉前的第 2 輪，沒有分叉後的訊息。
AC-278-03：分叉後新 session 的 ID 與原 session 不同。

## 相依
- REQ-061-fork-session（session 分叉資料模型）
- REQ-003-slash-commands（斜線命令分派）

## 建議里程碑
M2 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-061[REQ-061-fork-session] --> REQ-278[REQ-278 /branch 會話內分叉對話]
    REQ-003[REQ-003-slash-commands] --> REQ-278[REQ-278 /branch 會話內分叉對話]
```

## 開放問題（待裁決）
- OQ-1：`/fork`（背景 session）是否已有 REQ 涵蓋需 PM 確認；本 REQ 只定義切換式 `/branch`。

## 變更紀錄
- 2026-12-20：新建，官方 Commands 文件缺口巡檢（cc-changelog UPTODATE v2.1.353 後步驟 ③）。

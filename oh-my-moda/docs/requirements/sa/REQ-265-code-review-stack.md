# REQ-265：`/code-review --stack` 堆疊分支審查

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增 `/code-review --stack`，一次審查一個分支及其堆疊上的所有分支，發現結果按分支分組；搭配 `--comment` 時，每個發現會發送到對應分支的 pull request。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added `/code-review --stack` to review a branch and those it is stacked on in one run, with findings grouped by branch. With `--comment`, each finding goes to its own branch's pull request」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用 Graphite 或 git-town 堆疊分支工作流的開發者，我希望一次對整個堆疊執行程式碼審查，發現結果按分支分組，並可將每個發現發布到對應分支的 PR。

## 功能需求 (FR)
FR-265-01：系統必須支援 `/code-review --stack`，一次審查指定分支及其堆疊上的所有分支。
FR-265-02：審查發現必須按分支分組呈現。
FR-265-03：搭配 `--comment` 時，每個發現必須發送到對應分支的 pull request。

## 非功能需求 (NFR)
NFR-265-01：堆疊審查不得阻斷單一分支審查的正常運作。
NFR-265-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-265-01：`/code-review --stack` 能一次處理多個堆疊分支並按分支分組顯示發現。
AC-265-02：搭配 `--comment` 時，每個發現能發送到對應分支的 pull request。

## 相依
- REQ-276 code-review-command（`/code-review` 基礎指令；本 REQ 只擴充 `--stack`，target／findings／`--comment` 基礎行為見 REQ-276）
- REQ-110 review-md（`REVIEW.md` 規則檔，堆疊中各分支審查同樣套用）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-276[REQ-276 /code-review 基礎指令] --> REQ-265[REQ-265 /code-review --stack 堆疊分支審查]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 Graphite/git-town 堆疊分支偵測機制，由 lead 裁決。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 `/code-review --stack` 堆疊分支審查需求。
- 2026-12-20：相依改指向 REQ-276（`/code-review` 基礎指令）；原指向的 REQ-110 只涵蓋 REVIEW.md，不含指令本體（SA-271 驗收 FAIL 釐清）。

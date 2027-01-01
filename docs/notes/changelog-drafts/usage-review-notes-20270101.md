# 使用說明待套用的修改（review 備註與合入後待辦）

- 依 `handoff/DOC-review-notes-rel-pm.md`、`handoff/PR-<編號>-review.md`，並在各 PR 分支核對程式（2027-01-01）。
- 對應 PR 合入 main 後，才套用到 `docs/usage.md`。以「原文」搜尋，不依行號。套用後在「狀態」欄填 commit。

| # | PR（任務） | 狀態 |
|---|---|---|
| 1 | #1140（D-346） | 已合入 ab51ce359e（已套用至 docs/usage.md line 3891） |
| 2 | #1147（D-387） | 待合入 |
| 3 | #1139（SA-220） | 待合入 |
| 4 | #1136（D-383） | 已合入 b73795f8cc（原文「專案技能與 `.claude/commands` 的 `allowed-tools` 只在資料夾本身受信任時計入」未在 docs/usage.md 找到，需另立項確認或補充） |
| 5 | #1149（SA-203） | 已合入 ec22e5b099（已套用至 docs/usage.md） |
| 6 | #1150（D-409） | 待合入 |

## 1. #1140（D-346）：「不會執行的情況」

原文：

> - **不會執行的情況**：不需要詢問的呼叫（已允許，或已被 deny 規則拒絕）、`auto` 與 `dontAsk` 模式、`--permission-prompts none`、遠端控制的會話、設定檔無法解析時，以及 `-p` 沒有人能回答而 PreToolUse hook 要求詢問時。

改為：

> - **不會執行的情況**：不需要詢問的呼叫（已允許，或已被 deny 規則拒絕）、`dontAsk` 模式、`auto` 模式中分類器擋下的呼叫、遠端控制的會話、設定檔無法解析時，以及 PreToolUse hook 要求詢問而沒有人能回答時（`-p` 沒有核准工具、`--permission-prompts none`、`denyInsteadOfPrompting`）。

依據：分支 `loop_/permission_request.rs` 的 `asks_hook`。PreToolUse 要求詢問時，`none` 下仍不執行 hook，所以不是單純刪掉 `none`。

## 2. #1147（D-387）：三處

(a) D-070 節，原文「不呼叫分類器，工具呼叫直接放行；」改為：

> 不呼叫分類器，工具呼叫直接放行（刪除關鍵路徑除外：v0.12.0 起不由 `auto` 核准，互動模式詢問使用者，`-p` 由 `--permission-prompt-tool` 決定，沒有核准工具時拒絕）；

(b) 同節範例，原文 `# 不送分類器，直接執行` 改為 `# 不送分類器，直接執行（刪除關鍵路徑除外）`。

(c) 原文「已棄用的 `--permission-prompts auto` 會自動核准所有詢問，包括這裡的詢問。」改為：

> 已棄用的 `--permission-prompts auto` 會自動核准詢問，包括上表寫入受保護路徑的詢問；刪除關鍵路徑除外（v0.12.0 起，尚未出版）。

依據：上表的詢問是受保護路徑寫入與關鍵刪除；PR-1147 review 確認受保護路徑仍由 `auto` 核准。

## 3. #1139（SA-220）：D-008 一節

整行刪除：

> - 既存 `session attach`／`session logs`／`session stop`／`session rm` 等行為不變。

`ommd session` 節的舊清單（含 `session create`、`respawn-one`）由 PR 本身改寫。

## 4. #1136（D-383）：`allowed-tools`

PR 新增句中，原文「專案技能與 `.claude/commands` 的 `allowed-tools` 只在資料夾本身受信任時計入」改為：

> 專案技能、`.claude/commands` 與你在 `skills.paths` 設定的技能，`allowed-tools` 只在資料夾本身受信任時計入

依據：分支 `skill_catalog/sources.rs`，`skills.paths` 以 `SkillSource::Project` 掃描，`from_project` 為真。

## 5. #1149（SA-203）

(a) PR 新增句「（符號連結、硬連結不算）」改為「（符號連結、硬連結不算；硬連結只在 Linux 與 macOS 檢查）」。依據：`plans_dir.rs` 的非 unix `single_link` 固定回傳 `true`。

(b) 「計畫檔目錄用 `permissions.plansDirectory` 設定」一段末尾加：

> v0.12.0 起（尚未出版），專案層與 local 層把它指到工作目錄外時會忽略並警告。

(c) 「settings 的 `plansDirectory` 寫 `~` 或 `~/…` 時」一條末尾加同一句。

## 6. #1150（D-409）

PR 新增句中「更早的版本以 `OMMD_MODEL` 指定自訂供應商模型時」改為「先前的 main 版以 `OMMD_MODEL` 指定自訂供應商模型時」。依據：`v0.11.0-rc.3` 沒有自訂供應商。

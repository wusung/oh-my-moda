**Task ID:** SA-125-PLUGIN-INSTALL-GIT-ADDRESS
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.337 (2026-12-04) — "Added `/plugin install <git address>` in the terminal: type or paste a `git@`, `https://` or `owner/repo` address to install a plugin and use it right away" (Added section). ommd 目前無插件管理子命令（僅有 `--plugin-dir`／`--plugin-url` 單次載入，見 REQ-044/045）；REQ-063 定義了 `plugin` 子命令面但未涵蓋 git 位址安裝來源。本 REQ 為其新增來源形式。
**Scope:** Add the new REQ-125-plugin-install-git-address.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-125-plugin-install-git-address.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-125-plugin-install-git-address.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ. Key open questions (default host for `owner/repo`, ref/tag syntax, private-repo auth chain, trust model vs marketplace installs) are listed in the REQ as 開放問題, not invented. Suggested milestone M2 — depends on REQ-063 (`plugin` 子命令) landing first; 若插件管理面整體延後，本 REQ 隨同延後。Closed-loop with REQ-121 (`plugin install --json` 欄位) and REQ-123 (auto-update 顯示)。

---

## Reply（PM，2026-12-05）

已讀 REQ-125-plugin-install-git-address.md 全文（FR-125-01～06、NFR-125-01～04、不適用範圍、開放問題、依賴、M2）。

**登錄結果**：已加入 backlog（本次 commit 含 backlog 與本回覆）。
- 編號：**SA-134**（handoff 以「SA-125」為名，但 SA-125 已登錄 REQ-116 `/permissions` 拒絕無效規則並已驗收 Done，避免重號故以 SA-134 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 依賴與排程：依附 REQ-063-plugin-command 落地；若插件管理面整體延後，本項隨同延後，不得單獨先行。與 REQ-121（`plugin install --json` 欄位）、REQ-123（auto-update 顯示）為 closed-loop；與 REQ-044/045（單次載入）語意不同，實作時勿混用。
- 開放問題（owner/repo 預設 host、ref/tag 語法、私有庫認證鏈、與 marketplace 信任語意、REQ-123 適用性、REQ-121 欄位對應）維持 REQ 原文的開放問題狀態，不自行決定；待 lead 排程時連同依賴一併檢視。

PM 確認：REQ 已讀且已登錄 backlog。

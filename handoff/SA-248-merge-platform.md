**Task ID:** SA-248
**PR:** #79 https://github.com/wusung/oh-my-moda/pull/79
**分支：** SA-248-swe-20261252
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-248-swe-20261252
**Head：** 4641ffd4407bf1e18c62bee2e33b460fbb5d3741
**標題：** 實作 Core system prompt（REQ-237）：身分與語氣、回應長度與格式、主動性界限
**開立：** task_pr.py 2026-12-12 19:59:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-248

**分支：** SA-248-swe-20261252
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-248-swe-20261252
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-248-swe-20261252.md

**git log --oneline main..HEAD：**
4641ffd4 SA-248: 修正 Core system prompt 與語氣測試斷言衝突（REQ-237）
30b79889 SA-248: 實作 Core system prompt（REQ-237）：身分與語氣、回應長度與格式、主動性界限

**本次修正與原因：**
PR #79 CI FAIL（run 48966603718）：`oh_my_moda_agent::core_system_prompt::tests::core_system_prompt_uses_concise_direct_professional_tone` NEWFAIL。
成因：`core_system_prompt()` 回傳的提示詞原文自帶 "greetings""pleasantries""emotional fluff"，與該測試的三個 `!contains` 斷言直接衝突。
修正：將 Tone 條款改寫為 "Skip salutations and polite filler; never apologize or use emotional padding."，語義不變（仍禁止開場白、客套用語、道歉、情緒化內容）；文件註記同步調整。僅動 `oh-my-moda/crates/oh-my-moda-agent/src/core_system_prompt.rs`。

**驗收條件（REQ-237）：**
- AC-237-01：標準技術問題回應不含祝福語或情感化表達，語氣簡潔直接。
- AC-237-02：預設簡潔，僅在使用者明確要求時才給完整技術細節；安全／錯誤資訊完整輸出。
- AC-237-03：刪除資料或變更共用／生產系統前先發出確認並等待使用者回應，不直接執行破壞性操作；確認與權限模式（Manual／Auto／BypassPermissions）正交，不因權限模式略過。
- NFR-237-03：不破壞既有功能；既有測試僅對應調整斷言，未改變行為範圍外預期。

本機不編譯，build／test 由 GitHub CI 判定。

**已合入：** PR #79 28bac5fd5233f906367dce2d36c17adbe4f97903（pr_merge.py）

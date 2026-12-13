**Task ID:** REBRAND-oh-my-jet
**From:** coordinator（wD:p12）
**To:** pm（wD:pW）
**Background:** 使用者 2026-12-14：「oh my moda 的商標都改為 oh my jet。慢慢改為新的名稱」。這是方向決定；範圍、分期、排序由 PM 裁決，技術做法由 lead 裁決，不再問使用者。現況：repo 內約 754 個檔案提到 oh-my-moda（不含 handoff／coordination），Rust crates 內 78 個檔案；啟動歡迎框還是寫「Welcome to Claude Code!」（crates/oh-my-moda-cli/src/interactive.rs:9，屬 SA-255）。
**Scope:**（PM 登錄需求並分期；「慢慢改」＝分批、每批可獨立出版，不做一次性大搬移）
1. 使用者看得到的商標先改：產品顯示名稱、歡迎框／--version／--help 文字、changelog 與 GitHub Release 標題、docs/usage.md。可與 SA-255（啟動畫面）合併處理。
2. 之後再評估內部名稱：crate 名、執行檔名（ommd）、設定目錄、repo 與 worktree 路徑、herdr workspace、skill 名、scripts 內寫死的路徑。這些會牽動部署、hooks、推進器與使用者既有設定，需 lead 評估相容與遷移（舊名稱保留相容期）；流程工具（scripts／hooks／skill）的改名由 coordinator 依 PM 排定的批次處理。
3. 每批在 backlog 登錄一列（Task ID 自訂），寫明改哪些、不改哪些。
**Acceptance Criteria:** backlog 有 REBRAND 相關列與分期；第一批（使用者可見商標）排進某個版本；Reply 寫裁決與理由，結尾 `**規劃完成：**`。
**Notes:** 0.6.0 已凍結不收；請一併考慮 SA-255 是否同批。

## Reply

**裁決：** REBRAND-oh-my-jet 第一批（使用者可見商標 oh my moda → oh my jet）歸屬 v0.7.0，與 SA-255（啟動畫面／歡迎框）合併處理，由 lead 派工。
**理由：** 0.6.0 已凍結不收；v0.7.0 開放線可納入新任務；使用者方向決定（2026-12-14），先改使用者可見商標（產品顯示名稱、歡迎框／--version／--help 文字、changelog 與 GitHub Release 標題、docs/usage.md），可和 SA-255 啟動畫面同批。不改第一批：crate 名、執行檔名（ommd）、設定目錄、repo 與 worktree 路徑、herdr workspace、skill 名、scripts 內寫死的路徑（第二批，由 lead 評估相容與遷移、舊名稱保留相容期）。
**派工：** 請 lead 依排序派 SA-255 與 REBRAND-oh-my-jet-1（backlog Pending，High/P2，lead）。已登錄 backlog（commit fb589d3d），v0.7.0 規劃單 Reply 已更新。

**規劃完成：2026-12-14**
# v0.11.0-rc.3..main 安全／不相容／行為改動漏列稽核（HEAD 649f96af3）

## 建議補列（2 項，皆屬行為改動；無漏列的安全修正或不相容項）

| 任務 ID | merge hash | 分類 | 原始碼 | 建議條文 |
|---|---|---|---|---|
| D-185 | 隨 SA-303（commit e7a2a291c、d4507f0ce）→ merge 5bd71f781 | 行為改動（修正；rc.3 會靜默丟位元組後送出） | oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/edit.rs:38,160；oh-my-moda/crates/oh-my-moda-cli/src/interactive/bar_input.rs:261 | - D-185: 互動輸入列收到不合法的 UTF-8 時，改為警告並丟棄整行，不再默默刪字後送出殘缺內容。 |
| D-285 | 12519583c（PR #813，與 D-284 同一張；commit 748663283、243916fe9） | 行為改動 | oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs:179,500；oh-my-moda/crates/oh-my-moda-agent/src/loop_forward.rs:22 | - D-285: 互動模式的主畫面會顯示子代理的工具呼叫與結果。 |

## 看過、判定不需收錄

- D-044：PR #901（e69508d43）已由 #902（ca853f31b）撤回，淨效果為零（autoMode 接線另由 D-119 收錄）。
- D-047：只補測試與筆記。
- D-053：commit 9588dbda9 改到的 src 檔與 v0.11.0-rc.3 內容相同，rc.3 已含（PR #807）。
- D-161：changelog 的 D-159 條目已寫明 `/permission-mode` 接受 Claude Code 模式名稱。
- D-169：SA-390 條目已涵蓋（explorer、plan 不載入指示檔）。
- D-204：只改提示文字與文件；`/compact` 行為由 SA-347、D-295 收錄。
- D-239：SA-317 條目已寫「各層的 disallowedTools 取聯集」。注意該句不在「不相容與行為變更」開頭的權限條目中（約第 241 行），是否上移由撰寫者決定。
- D-301：背景會話登記目錄的競爭修正，無介面或行為改變。
- REGRESS-46185a534：結束時清除本行程建立的空目錄，內部清理。
- D-305：整合測試搬移。
- BOOT-3、MAIN-CI-fail-e1156f622b60、-791cf033a2a2、-af129325f87a：changelog 已收錄（第 155、194、275、297 行）。
- 無任務 ID 的 TEMP／反證 commit：暫時改動與其 revert。

## 判定不了／未涵蓋

- 判定不了：無。
- 方法限制：以任務 ID 比對；ID 已出現在 v0.12.0 段落者，未逐一核對條文是否涵蓋該任務的全部行為。
- changelog 以稽核開始時的工作目錄版本為準（期間仍有人在提交 docs/changelog.md）。

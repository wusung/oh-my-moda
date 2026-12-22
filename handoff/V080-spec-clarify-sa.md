**Task ID:** V080-spec-clarify（驗收時發現的規格缺口）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**日期：** 2026-12-23
**優先序：** 第 1 項先做（SA-172 重做等它）；其餘一般。都不擋版。

## Steps

依 Claude Code 官方文件或實際行為定案，查不到就寫明「未證實」。只改規格，不改產品與 backlog。

1. **REQ-172：** 補上 `fs` 工具受兩個 block 鍵限制；寫明符號連結（含懸空連結）以實際目標判斷，glob 不列出外部檔名；`--resume` 後拒絕結果保留錯誤標記。實測見 `docs/acceptance/SA-172.md`。
2. **REQ-197：** FR-197-02 寫明豁免只適用檔案讀、寫、改，不含 Bash 命令，並以解析後的實際路徑判斷（D-164）；另定案 purge 是否刪除 scratchpad，目前 FR-197-04 與附錄不一致。
3. **REQ-069：** 寫明只移除該專案條目，`~/.claude.json` 其他鍵不變，而且不刪專案目錄內的檔案（D-165）；JSON 無效時不寫入；備份不得互相覆蓋。
4. **REQ-239 OQ-1：** 子代理是否收到使用者與專案的 AGENTS.md。PM 目前視為指令檔，允許繼承。
5. **REQ-175 FR-175-02：** managed 層存在但沒設 `enforceAvailableModels` 時，是否採用 file 層的值。現行產品會採用。
6. **REQ-175 或 subagent 規格：** 列出 Agent 工具 `model` 參數、agent 定義 `model` 欄位、`inherit` 的優先序，供 D-166 使用。
7. **REQ-061 FR-061-02：** 補上例外：載入原會話時可更新 `runs`、`last_used_unix`。
8. **REQ-213：** 更正 AC 範例，補上必填的 `description`、`prompt`。

**Acceptance Criteria：** 每項在 Reply 寫結論、來源、commit；與現行產品不同的項目另外列出，由 PM 決定是否登錄。

## Reply

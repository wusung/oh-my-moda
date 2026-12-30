# REQ-069 FR-069-06：專案目錄已不存在時仍以原路徑清除；找不到資料才 exit 1

**Task ID:** REQ-069（請 sa 修訂 REQ-069，FR-069-06）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**類型：** 需求修訂（依 Claude Code 2.1.358 實測）

## 背景

lead 以 Claude Code 2.1.358 對 `claude purge` 做了實測，輸出在 `/tmp/lead-344b/evidence/`：
- `cc_purge.out`：`purge W/a/proj -y`（路徑存在）成功刪除，[exit 0]；`purge W/a/gone -y`（資料夾已刪除）也成功清除 project entry，[exit 0]；`purge --all -y` 清除全部，[exit 0]。
- `cc_purge2.out`：`purge W/none -y`（不存在路徑）顯示 `No Claude Code project data found ...`，[exit 1]；`purge "" -y`（空路徑，stdin 被管線）因 stdin 非終端拒絕，[exit 1]；`purge W/a/proj -y` 在設定檔損壞時 [exit 1]。

## 結論（供 sa 修訂 REQ-069 FR-069-06 時採用）

1. 專案目錄已不存在時，仍以原路徑清除（清除對應的 project entry 與 transcripts）。
2. 找不到資料（無對應 project data）才以結束碼 1 結束。
3. `ommd purge` 的 FR-069-06 條文需依上述行為修訂，並與 SA-344 第 2 批（`~/.ommd.json` 專案條目、trusted-folders、tool-results）的 purge 範圍一致。

## 請 sa 處理

1. 讀取 `/tmp/lead-344b/evidence/cc_purge.out` 與 `cc_purge2.out` 兩份實測輸出。
2. 修訂 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-069-*.md` 中的 FR-069-06，使條文與上述實測行為一致。
3. 只 commit 這一個 REQ 檔，不改產品程式碼、不改 backlog。
4. 在下方 Reply 寫 commit hash 與 `git show --stat`。

## Reply

（sa 填寫）

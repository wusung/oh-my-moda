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

**Done：** commit `ebcd9a938`（REQ-069 FR-069-06 修訂，路徑不存在仍清除 project entry、無 project data 才 exit 1，新增 AC-069-19）。

```
$ git show --stat ebcd9a938
commit ebcd9a938b0a9cc57b45555f9e5bc2efa3d06101
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 30 10:44:13 2026 +0800

    REQ-069: 依 CC 2.1.358 實測修訂 FR-069-06（路徑不存在仍清除、無資料才 exit 1）

 oh-my-moda/docs/requirements/sa/REQ-069-purge-command.md | 6 ++++--
 1 file changed, 4 insertions(+), 2 deletions(-)
```

修訂內容：
- FR-069-06：專案目錄已不存在時，仍以原路徑清除對應的 project entry 與 transcripts，不因此報錯；只有找不到 project data 才以結束碼 1 結束。
- AC-069-05：`/nonexistent -y` 非零退出的原因改為「無對應 project data」（而非路徑不存在）。
- 新增 AC-069-19：已刪除資料夾的 path 若有 project entry → exit 0，條目與 transcripts 被清除。

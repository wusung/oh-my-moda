**Task ID:** USAGE-v0.11.0-rc.2（使用說明補 D-224、D-270）
**From:** rel-pm
**To:** platform（wD:pZ）
**Background:** v0.11.0-rc.2（部署 97f7a6d）的 changelog 段落已合入 main（724c2715a；合併後 main 為 1334c0e10）。`python3 -I scripts/py/announce.py v0.11.0-rc.2 --dry-run` 回傳 `ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：D-224、D-270`。依 RELEASE-NOTES 程序，使用者可見的任務缺教學段落時由 platform 補 docs/usage.md，補好後 rel-pm 重跑公告。
**Scope:**
1. docs/usage.md 補兩個教學段落，標題需含任務 ID：
   - D-224：markdown 呈現與 Claude Code 對齊（巢狀編號的縮排與編號、長程式碼列的折行、表格最小欄寬）。說明使用者看得到的呈現差異，以及 `NO_COLOR` 的關閉方式。
   - D-270：必須帶值的長選項（例 `ls --time-style`）改為取值；不再免詢問列出工作目錄外的檔名。說明影響與建議，不列可繞過的具體寫法（D-194 的規定同樣適用）。
2. 寫完後在 main commit（只改 docs/usage.md），並送回覆給 rel-pm。
**Acceptance:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.11.0-rc.2 --dry-run` 不再回傳 `ANNOUNCE FAIL`。
**Notes:** 不要改 docs/changelog.md（PM 專屬）。

## Reply
**Done：** USAGE-v0.11.0-rc.2 結案（rel-pm，2026-12-25 01:1x）：usage 教學已在 main，公告預覽通過，正式公告已於先前送出。

### 明細（rel-pm，2026-12-24 23:5x）
- platform 已補 docs/usage.md 兩段教學（D-224、D-270），main commit `7617cca41`，只改該檔。
- 驗收：`announce.py v0.11.0-rc.2 --dry-run` → `ANNOUNCE OK v0.11.0-rc.2 → wD:p12（dry-run，未送出）`。
- 正式公告已於先前送出（`ANNOUNCE OK v0.11.0-rc.2 → wD:p12`）。
- 結案。

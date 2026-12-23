**Task ID:** PR-485-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #485（分支 `pr/done-audit-criteria`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 193c06299658033234b00acdec4170603f1bedcc
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-485/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-485/PR.diff | 302／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-485/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-485/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-485/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `193c06299658033234b00acdec4170603f1bedcc`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-485-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 193c06299658033234b00acdec4170603f1bedcc
**Review：** PASS

改動達成 commit 宣稱目的：⑤ 先以 done_facts.py merged 判 task PR 紀錄已合入（沿用 merge_record.merged：「已合入」行或 Head 為 main 祖先）或 release tag v* 含任務 commit／紀錄 Head，再退回舊流程 integration／release 已送達，舊行為保留；① 在標題 grep 失敗時才以 done_facts.py code 補判（已合入 PR 紀錄的合併 commit 對第一親代改到 crates／Cargo.*，或 deployed.json tasks／deploy commit 列有 ID）。相依函式已核對存在且簽章相符：acc_stale.task_commits／commit_of／touches_code、merge_record.read／merged／HEAD_RE、pr_lib.Ctx（root、handoff、rs、git）；deployed.json 的 tasks 依 install_release.py 為字串，isinstance 判斷正確。glob `<ID>-*merge-platform*.md` 加 Task ID 欄比對可排除 D-025-x、SA-073 這類前綴撞號，測試涵蓋。done-audit.sh 移除重複的 pathspec 屬無害清理，python3 -I 加 sys.path.append 處理腳本目錄，引號正確、錯誤不會被吞成 PASS（失敗一律 exit 1 走舊流程判定）。reference/handoff.md、scripts.md 已同步。無繞過防護、無憑證、無備份檔、無資源類路徑。備註（非缺陷）：MERGED_SHA_RE 可能先抓到「已合入」行內 7 位以上的純數字（如日期），commit_of 解析失敗後會退回 Head 比對，不影響結論。


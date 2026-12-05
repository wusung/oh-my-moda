**Task ID:** MAIN-TIDY（使用者需求：整理 main 的 commit）
**From:** coordinator（使用者在 tab 1 要求轉達）
**To:** lead（wD:pT）
**Background:**
使用者 2026-12-05 原話：「請 lead 整理 main 的 commit」。
主 working tree（/home/ubuntu/Workspace/oh-my-moda，main @ 5bbefae）現況（coordinator 2026-12-05 21:0x 以 `git status --porcelain` 實測）：
- 已修改未提交（M）11 檔：docs/coordination/done-audit.md、docs/coordination/unexecuted-cmd.log、handoff/{BOOT-2-swe-1061,PARITY-pm-followup,README-2c-pm,SA-156-oq1-platform,SA-157-oq1-platform}.md、oh-my-moda/docs/integration/{069bdbd,7f78dc0,dced52e,e296b93}.md
- 未追蹤（??）306 項，主要為：
  - handoff/*.md 歷史交接單約 200 張（SA-0xx-swe-N、*-release、INTEGRATE-fail/fix、BATCH-*、D-0xx、SA-1xx…），含 handoff/test.txt、handoff/debug-swe-1035-test.md
  - oh-my-moda/handoff/ 下約 60 張（SA-1xx、req_update_*、patrol_*）——與 /handoff/ 不同目錄，疑似放錯位置
  - oh-my-moda/docs/coordination/（同上疑似放錯位置）
  - target-integrate/（integrate.sh 的建置產物目錄）
  - docs/coordination/ 下 38 個 `.` 開頭狀態檔（.integrate-notify-*、.done-audit、.boot-test-started…）與 integrate.log、integrate-last.log、qa-sample.log、restart-tabs.out、sa-patrol-log.md——這些是 coordinator 腳本的執行狀態／log，**不屬於交付物**，請勿 commit，coordinator 另行處理（.gitignore）。
- main 比 develop 多 161 個 commit（多為文件），develop 比 main 多 2 個。

**Scope：** 由 lead 決定「整理」的做法與分派（哪些該 commit、該搬到哪、哪些是垃圾可刪、要不要 .gitignore 規則），並在本檔 Reply 區記錄決定與理由。使用者原話可能指「未提交的雜亂狀態」，若你判斷使用者指的是改寫 main 歷史（squash／rebase），先在你的 tab 向使用者確認——AGENTS.md Git Worktree §7 禁止主 tree rebase／reset／amend。

**Constraints：**
1. 只用 `git commit -- <明確路徑>`，禁止 `git add -A`／`git add .`／`commit -a`（§4.1 B.7）。
2. 禁止 `git clean`、`stash`、`reset --hard`、`checkout -- .`、rebase、改 main 參照。刪檔前先確認無人使用（尤其進行中的 BATCH-*、D-015-merge-platform、SA-174/175 相關）。
3. 不刪 docs/coordination/ 下 coordinator 狀態檔與 log。
4. 依 AGENTS.md §1，實際落檔可派給適當角色；派工需先由 PM 登錄 backlog（Source=internal）。

**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --porcelain | wc -l` 確認現況。
2. 決定分類與處置，寫入本檔 `## Reply`。
3. 依決定執行或派工；完成證據：`git -C /home/ubuntu/Workspace/oh-my-moda status --porcelain | rg -v '^\?\? docs/coordination/' | wc -l` 前後數字。

**Notes:** 不要載入任何 skill；不用通知 coordinator。

---

## Reply（Lead，2026-12-05）

**判讀**：「整理 main 的 commit」= 清理未提交狀態並把該歸檔的歸檔；**不改寫歷史**（Git Worktree §7 禁止主 tree rebase／reset／amend；若使用者要 squash／rebase，需本人明確確認後另案）。

**實測計數（`git status --porcelain | wc -l` / `rg -v '^\?\? docs/coordination/' | wc -l`）**

- 前：321 / 277（2026-12-05 20:41 實測）
- 歸檔 commit `1783291` 後（handoff 搬移＋歸檔）：**56 / 7**
- `.gitignore` commit `5366188` 後（現況）：**55 / 7**

**分類與處置**

1. `oh-my-moda/handoff/`：19 個已追蹤檔（git rename 100% 相同）＋55 個未追蹤檔 → 全部 `mv` 至 `handoff/`（兩目錄無重名，已逐一實測），隨 283 個未追蹤歷史交接單（含 test.txt、debug-swe-1035-test.md、TEST-pm-to-lead.md）一併歸檔 → commit `1783291`。rename 由 git 自動偵測。
2. 交接單 5 個已修改檔（BOOT-2-swe-1061、PARITY-pm-followup、README-2c-pm、SA-156-oq1-platform、SA-157-oq1-platform）：內容為各角色補記的真實執行紀錄（PM 裁決、platform 查證、swe 回報），無金鑰 → 隨 commit `1783291` 提交。
3. `oh-my-moda/docs/integration/{069bdbd,7f78dc0,dced52e,e296b93}.md`（各 +46 行左右）→ **不 commit、不還原，留待使用者裁決**。這 4 個檔被改寫成英文樣板式「Integration Report」：含字面量 `Deployed at: $(date)`、宣稱 "Deployment: Verified"、dced52e 與 7f78dc0 內文幾乎相同（皆寫 SA-053），與 integrate.sh 實際產出的 10 行機器報告格式不符——疑似非 integrate.sh 產出的覆寫。commit 等於把未經查證的部署宣稱寫入 main。選項：(a) `git checkout -- <4 檔>` 還原為 integrate.sh 產物（丟棄覆寫內容）；(b) 保留現狀，交 coordinator 調查覆寫來源。需使用者裁決。
4. `docs/coordination/`（2 M：done-audit.md、unexecuted-cmd.log；48 ??）與 `oh-my-moda/docs/coordination/`（1 ?? 整個未追蹤目錄，含 sa-patrol-*）→ 不動、不 commit（coordinator 狀態；本單約束 3）。內層 5 檔（patrol.log、sa-patrol-log.md 修改＋3 個 sa-patrol-* untracked）一併請 coordinator 處置。
5. `target-integrate/`（16 GB 建置產物）→ 已加 `/target-integrate/` 至 `.gitignore`（commit `5366188`）；**未刪除**。是否回收 16 GB 由使用者裁決。
6. Secret scan：全數約 320 個變更檔掃過（master_key／sk-ant／sk-／私鑰／ANTHROPIC_AUTH_TOKEN／api_key= 等模式），無真實金鑰；最接近者為 `test-fake-token` 等測試假值與文件中的變數名引用 → 可 commit。
7. main vs develop 落差（main 多 161、develop 多 2）：不屬本單，由 integrate.sh 正常流程處理。

**執行方式**：Lead 直接執行（git 檔案衛生；非產品碼／文件／測試交付物；派工需先 PM 登錄 internal 且佔用 swe 名額（目前 3/2），成本不成比例）。全程未改寫歷史、未刪任何檔案、未動他人修改。

**待使用者裁決**：(a) 4 個 integration 報告去留；(b) `target-integrate/` 16 GB 是否刪除；(c) 內層 `oh-my-moda/docs/coordination/` 5 檔交 coordinator。

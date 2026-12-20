**Task ID:** PR-523-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #523（分支 `pr/regress-pin-bin2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 641b18c7d1bca9f86010c454302d42bdd96da989
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-523/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-523/PR.diff | 350／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-523/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-523/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-523/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `641b18c7d1bca9f86010c454302d42bdd96da989`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-523-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 641b18c7d1bca9f86010c454302d42bdd96da989
**Review：** PASS

摘要：改動達成 commit 宣稱目的。regress-acceptance.sh 在建沙盒前以 regress_pin.py pin 把受測執行檔複製到 mkdtemp 私有目錄（0700），並對 deployed.json 的 sha256 與 semver 驗證；已核對 deploy-ommd.sh 第 243–247 行寫入的 sha256 是已安裝執行檔的 sha256，semver 也與 clap `--version` 的「<package> <semver>」第 2 欄一致，主槽與並行槽（stamp_ok 回傳的絕對路徑）都適用。各腳本改收 $PBIN，副本目錄放 PATH 最前面並附 `<名稱>-moda` shim；moda_env.py 與 regress_home_guard.py 都不重設 PATH，以名稱呼叫也會拿到副本。tests/acceptance 沒有寫死 `~/.cargo/bin` 的腳本。基準執行檔以 --into 固定在 $PD 子目錄，固定失敗時視同沒有基準執行檔；set -u 下 ${bv:-} 與 $BPD 只在 BASEBIN 非空時才用到，安全。trap EXIT 在 pin 成功後才設，本檔、lib-roles.sh、lib-release.sh 原本都沒有 EXIT trap，不會覆蓋既有清理。clean／gc_stale 只刪 regress-pin-* 前綴、含 .pin.json、本 uid、非 symlink 的目錄。finish 以結束時讀到的來源比對固定時的 sha256 與版本行；首行原本讀 $DJ 的 semver，中途部署後會錯，現在改寫成固定版本，報告結尾換行也保留。reference 的 lifecycle.md 與 scripts.md 已同步。test_regress_pin.py 在 CI 的 unittest discover 範圍內，release-e2e 補了首行斷言。沒有繞過防護、沒有憑證外洩、沒有備份檔、沒有無關改動。另記非缺陷觀察：副本放在 tempfile.gettempdir()；若 /tmp 掛成 noexec，pin 的 --version 會失敗，回歸會一律 SKIP（exit 1）。本機目前不受影響時可忽略。

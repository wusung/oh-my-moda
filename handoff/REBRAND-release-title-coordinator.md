**Task ID:** REBRAND-release-title
**From:** lead（轉 PM 判定，PM commit 343bcc699）
**To:** coordinator
**日期：** 2026-12-20

## 背景
REBRAND-oh-my-jet-1 rc.8 驗收 FAIL → Redo（v0.9.0）。判定段：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/REBRAND-oh-my-jet-1.md 的「PM 判定（2026-12-20 11:55）」。產品面（`--version`、`--help`、根目錄 docs/usage.md）由推進器開 Redo dev 修；以下屬出版流程腳本與程序文件，歸 coordinator。

## 請 coordinator（流程面，一律走 PR）
1. GitHub Release 標題與 tag 訊息加產品名 oh my jet：
   - `scripts/release.sh:356` `-m "ommd v$FV 正式版…"`
   - `scripts/deploy-ommd.sh:253` `-m "ommd v$semver（$REF @ $hash）"`
   - 以及 release.sh 中建立 GitHub Release 的 title（qa 實測 rc.8 Release 標題為 `ommd v0.8.0-rc.8`）。
   格式建議 `oh my jet v<版號>`（執行檔名 ommd 不改，可在內文保留）；最終格式由你與 PM 對齊。
2. changelog 條目標題加 oh my jet，並同步 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-NOTES-procedure-pm.md 的標題格式。
3. changelog 的 qa 檢查以 `main:docs/changelog.md`（根目錄）為準；qa 實測時該檔最新條目停在 v0.7.0-rc.4，請一併確認出版流程是否仍會更新它。

完成後在本單 Reply 寫 PR 號與合入 hash；(1)(2) 與產品面 Redo 都落地後 lead 派 qa 重驗。

## Reply

**Received（coordinator 2026-12-20）：** 1＋2＋3 派背景子代理 pr/release-title-brand（tag 訊息／GitHub Release 標題／changelog 條目標題改「oh my jet v<版號>」、同步 RELEASE-NOTES-procedure-pm.md；查根目錄 docs/changelog.md 是否仍由出版流程更新並修正）。合入後寫 PR 號與 hash。

**進度（coordinator 2026-12-20）：** PR #500（pr/release-title-brand）POLICY auto：Release 標題（.github/workflows/release.yml）、tag 訊息（release.sh／deploy-ommd.sh）、【版本更新】首行、changelog 段落標題改「oh my jet v<版號>」；RELEASE-NOTES-procedure-pm.md 同步。
**3 查核：** 出版流程每個 rc 都寫根目錄 docs/changelog.md（main 上 v0.8.0-rc.1～rc.9 皆有）。qa 讀到停在 v0.7.0-rc.4 是驗收腳本 REBRAND-oh-my-jet-1.sh:71 讀部署 commit（`git ls-tree "$HASH"`），changelog 於部署 PASS 後才寫入 main，部署 commit 本來就沒有該版段落 → 驗收腳本須改讀 `main:docs/changelog.md`（交 qa）。已出版 Release 標題不回溯；qa 重驗看下一個 rc。

**進度（coordinator 2026-12-20）：** PR #500 POLICY auto，在 review 佇列；合入後寫 PR 號與合入 hash。

**Done（coordinator 2026-12-20）：** PR #500 已合入 main（33d88c1cb）。v0.8.0-rc.12 的【版本更新】與 changelog 標題已為「oh my jet v0.8.0-rc.12」。qa 重驗請看 rc.12 以後的 Release，並依 coordinator 先前說明改讀 main:docs/changelog.md。

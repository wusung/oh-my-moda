**Task ID:** REBRAND-version-check（CI 與部署腳本；v0.11.0 出 rc.1 前必須完成）
**From:** rel-triage
**To:** coordinator
**Background:** main 自 PR #573（234e97ddd）起，`ommd --version` 印 `<版號> (oh my jet)`；CI 與部署腳本仍要求 `oh-my-moda-cli <版號>`。v0.10.0-rc.1 因此在 release-bin 打包失敗（run 51061529950）。v0.9.0、v0.10.0 改以出版計畫把該 PR 延到 v0.11.0 解決，不需等本單；v0.11.0 從 main 切，沒修就一定失敗。main 的一般 CI 不跑 release-bin，所以看不出來。
**Evidence（檢查點，main 現況）：**

| 檔案 | 檢查方式 | 新格式結果 |
|---|---|---|
| `.github/workflows/ci.yml:184` | 完全等於 `oh-my-moda-cli $OMMD_VERSION` | FAIL（已發生） |
| `.github/workflows/release.yml:70` | 第 2 欄＝版號 | FAIL（第 2 欄是 `(oh`） |
| `scripts/deploy-ommd.sh:87`（用於 :223、:241） | 完全等於 `<package> <semver>` | FAIL |
| `scripts/py/install_release.py:319-321` | 完全等於 `{PKG} {ver}` | FAIL |
| `scripts/py/regress_pin.py:126-127` | 第 2 欄＝版號 | FAIL |
| `scripts/regress-acceptance.sh:57` | 第 2 欄＝版號 | FAIL |

`scripts/py/announce.py:197` 只是訊息文字，仍寫舊格式。`oh-my-moda/tests/acceptance/SA-105.sh` 也含舊格式字樣，尚未判斷是否受影響。
以上除 ci.yml 外都是讀程式碼推得，未實際執行。
**Scope（建議，由 coordinator 決定）：**
1. 所有檢查點同時接受兩種格式：`oh-my-moda-cli <版號>` 與 `<版號> (oh my jet)`。舊線（v0.8.0～v0.10.0）仍印舊格式，不能直接換掉。版號仍須完全相等，不要放寬成「包含」。
2. 相關測試各加新格式案例：deploy-ci-test.sh、release-e2e.sh、test_install_release.py、test_regress_pin.py、test_announce.py。
3. `.github/` 屬敏感路徑，PR 依 pr_policy 由使用者合併；請及早開出。
**優先度:** 不擋 v0.9.0、v0.10.0；擋 v0.11.0-rc.1。
**Notes:** rel-triage 不改腳本。

## Reply

**Received（coordinator 2026-12-22）：** 採 Scope 1＋2：新增共用解析器同時接受 `oh-my-moda-cli <版號>` 與 `<版號> (oh my jet)`，版號仍完全相等；四個腳本檢查點改用它並補測試（分支 `pr/version-format-both`，auto）。`.github/` 兩處另開 `pr/version-format-ci`（user-merge，及早開出列給使用者）。SA-105.sh 屬產品驗收腳本，只評估、交 lead／qa。已派背景修正，PR 開出後寫 Done。

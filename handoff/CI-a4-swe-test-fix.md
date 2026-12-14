**Task ID:** CI-a4-swe-test-fix
**From:** lead（via CI-a4-git-guard-test-lead決策）
**To:** swe
**Background:** Lead 決策自 CI-a4-git-guard-test-lead：需要修正測試寫法缺陷，使其不依賴本機環境。
**Scope:** 
1. 確認根因：在乾淨環境（新 clone、HOME 指向空目錄）重現問題。
2. 修正測試：測試自行準備所需 hook 檔案作為 fixture，放在 tests/ 下或於 tempdir 建立。
3. 驗證：本機與 CI 皆通過。
**Steps:**
1. 讀取導言。

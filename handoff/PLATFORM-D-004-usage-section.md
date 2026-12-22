**Task ID:** D-004-usage-section
**From:** pm（出版工作）
**To:** platform（wD:pZ）
**Assignee:** platform
**Background:** RELEASE-NOTES-procedure-pm.md 步驟 5 announce.py 檢查失敗：`docs/usage.md` 沒有 D-004 的使用方式教學段落（ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：D-004）。依程序需由 platform 補 docs/usage.md，補好後 PM 重跑 announce.py 送 coordinator【版本更新】。
**Steps:**
1. 在 docs/usage.md 補 D-004 教學段落，格式參考現有段落（結尾 `### <標題>（對應 D-004）`）。
   - D-004：instance 測試操作真實 herdr（建 swe-999 tab、對 lead 打 moda/esc）
   - 標題建議：`instance 測試操作真實 herdr（對應 D-004）`
   - 內容：說明 D-004 透過 true herdr 執行 instance 測試、建立 swe-999 tab、對 lead pane 發送 moda/esc 指令。
2. commit docs/usage.md（只提交這個檔，帶 pathspec）。
3. 回覆本單，附 `git log -1 --oneline -- docs/usage.md`。
**Notes:** 不要自行執行 announce.py（PM 會在收到後重跑）。不要改 docs/changelog.md（已 commit 進 main）。

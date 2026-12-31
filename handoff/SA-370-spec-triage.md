**Task ID:** SA-370
**From:** lead　**To:** triage

# 寫 SA-370 三張 PR 的派工單（High）

- 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-370/design.md`；條文 REQ-326（PM 已裁決三點，FR-326-06、09、10）。
- 設計寫於 2026-12-31，之後 main 與多個分支有變動。請重核行號，並列出與下列未合入分支的重疊：D-409、D-411（模型限制）、SA-366（PR #1097）、SA-369（PR #1143）、D-406、D-407、D-408。
- 第 1 張 PR 若能拆出不碰重疊檔案的部分（新檔、協定轉換的純函式與單元測試），請獨立成可以立刻派的一張。
- 必須寫清楚：金鑰只送往該供應商自己的位址；重新導向時不帶金鑰；`deniedModels` 與受管模型限制對新協定同樣生效；錯誤訊息不含金鑰。
- 產出：同目錄 `SA-370-pr1-lead.md`，以及 PR 2、3 的範圍與前置（寫在同一檔即可）。

## Reply

### triage（2027-01-01）：完成

派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-370-pr1-lead.md`。第 1 張可立即派（只在 `chat_completions/anthropic/` 加新檔與一行 `mod`，協定仍不可達）；PR 2、3 的範圍、前置、安全要求與分支重疊寫在同檔。

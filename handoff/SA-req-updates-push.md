*** Begin File ***
**Task ID:** SA-REQ-UPDATE (REQ-030/031/032/034/037/021)
**From:** lead (wD:pT)
**To:** lead (wD:pT)
**Assignee:** lead (wD:pT)
**Background:** 多份 REQ 更新（修正亂碼／補齊章節／合併 REQ-037 至 REQ-021）已提交於 38d5ae1（「改名準備（omda→moda）：…整併 REQ 文件」），現已推送至 origin/main。
**Scope:** 記錄推送結果與各 REQ 對應 backlog 狀態。
**逐檔確認（皆已採用，內容為修正/補齊，無需改 backlog）：**
- REQ-030-hooks.md（SA-030，Done）：修正文句，FR/AC 不變
- REQ-031-io-format.md（SA-031，Done）：修正亂碼文句
- REQ-032-debug-file.md（SA-032，Done）：修正亂碼、補全 FR/NFR/AC 表述
- REQ-034-max-budget.md（SA-034，Done）：修正亂碼、補 FR-034-03
- REQ-037-file.md（SA-037，Done）：內容併入 REQ-021-startup-download.md（重試/SHA256/非同步/下載目錄）
- REQ-021-startup-download.md（SA-078，Pending）：含併入後的 FR-021-04/05、NFR-021-03/04/05、AC-021-03/04
**Push 結果（實際執行 `git push origin main`）：**
```
To https://github.com/wusung/oh-my-moda.git
   ffc4024..38d5ae1  main -> main
```
**注意：** 本次推送同時包含 38d5ae1 中的其他變更（SA-006 重作實作 1f0858b、SA-006 部署紀錄、SA-040、RENAME-moda 準備、path typo guard），因皆已在 main 上且無法單獨推送 REQ 檔案。backlog 各條目狀態未變（SA-078 仍 Pending）。
**Artifact Location:** handoff/SA-req-updates-push.md
*** End File ***

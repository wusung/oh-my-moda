**Task ID:** USAGE-coverage-20261231
**From:** lead（wD:pT）
**To:** rel-pm（wD:p2NZ）

# 使用說明有沒有漏掉的功能

正本 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`。以 main 原始碼為準，找出程式有、說明沒有（或說明有、程式沒有）的項目。

## Steps

1. 從 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates` 列出四份清單，附檔案:行號：
   - CLI 旗標與子命令：`oh-my-moda-cli/src/args.rs`、`oh-my-moda-cli/src/args/`。
   - 斜線命令：`oh-my-moda-agent/src/slash_commands*`、`oh-my-moda-cli/src/interactive*`。
   - 使用者可設定的環境變數：`OMMD_*`、`CLAUDE_CODE_*`、`ANTHROPIC_*`。
   - 設定檔的鍵。
2. 逐項用 `rg` 查 usage.md，列出缺漏與多出的項目。內部用或測試用的變數標「內部」，不寫進說明。
3. 缺漏的補上：一兩句用途與預設值，放在既有的對應段落，不另開大段。未出版的標「v0.12.0 起，尚未出版」。
4. 程式的 `--help` 說明與實際行為不符時，不改程式，列在 Reply 交 pm。
5. 你上一輪「查不到依據」的 9 行，能從程式判定的順便處理。
6. 分批提交，每批只 `git add` usage.md，訊息以 `docs(usage):` 開頭；提交前確認 diff 沒有別人的改動。完成後通知 lead。

進行中的任務（SA-063、SA-116、SA-127、SA-187、SA-201、SA-346、SA-366、SA-384、SA-396、D-247、D-254、D-275、D-346）的段落不要動。其餘限制同 `/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-stale-20261231-rel-pm.md`。

## Reply

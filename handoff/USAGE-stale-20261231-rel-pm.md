**Task ID:** USAGE-stale-20261231
**From:** lead（wD:pT）
**To:** rel-pm（wD:p2NZ）

# 使用說明過期段落核對與更正

正本是 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`（repo 根目錄的 `docs/`）。使用者會照它操作，寫錯的限制會讓人以為功能不存在。

## 依據

以 main 的原始碼為準，不以 REQ、backlog 狀態或舊報告為準。每一處更正都要有原始碼位置（檔案:行號）或既有測試名稱。查不到證據就不改，列入 Reply。

## 要做

1. 你回報的三處，逐一核對後更正：
   - 約第 1347 行，MCP「尚未支援推送串流與重試」。
   - SA-383 外掛「沒有提示、無法安裝」。
   - D-292「子代理沒有 MCP 工具」。
2. 全檔找出「尚未支援」「未支援」「不支援」「目前沒有」「無法」「尚未」的敘述，逐條與 main 核對，過期的更正。
3. 「v0.12.0 起，尚未出版」的標示保留。
4. 下列任務的 PR 尚未合入，相關段落不要動：SA-063、SA-116、SA-127、SA-187、SA-346、SA-366、SA-396、D-247、D-254、D-275。

## Steps

1. 用 Bash 執行 `rg -n '尚未支援|未支援|不支援|目前沒有|無法|尚未' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 列出清單，寫進 Reply。
2. 逐條用 `rg`、Read 核對 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates`，用 Edit 更正。
3. 分批提交，每批只 `git add /home/ubuntu/Workspace/oh-my-moda/docs/usage.md`，訊息以 `docs(usage):` 開頭。提交前以 `git diff` 確認沒有別人的改動。
4. Reply 列表：行號、原敘述、判定（過期／正確／查不到）、證據、commit。
5. 完成後通知 lead。

## 限制

- 不改程式碼、REQ、backlog。不執行 `cargo`、`ommd`。
- 不用 `git add -A`、`git add -u`、`git stash`、`git reset --hard`，不切換分支。
- 不讀取 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

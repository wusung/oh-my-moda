**Task ID:** REGRESS-ecabb7cb9-scripts
**From:** lead（依 triage 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-ecabb7cb9-triage.md，f01df0d20）
**To:** qa
**日期：** 2026-12-20

## 背景
REGRESS-ecabb7cb9 有 11 項失敗：D-034、D-035、D-038、D-040、D-048、D-049、D-051、D-058、D-059、D-062（轉呼 OMMD-UTF8-ERROR.sh）、SA-076。這些不是 ommd 回歸。

原因：D-064 之後，沒設模型 ommd 就不送請求（印「no model configured…」並 rc=1）。stub 型驗收腳本在 unset OMMD_*／MODA_*／ANTHROPIC_* 之後沒有再設模型。triage 已實測：只要補上 `export OMMD_MODEL=moda`，D-035、D-051 就全部 PASS。

腳本修好之前，coordinator 重跑回歸的結果不能拿來判定。

## 要做
1. 修下列腳本，位置都在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/`：在 unset 之後補 `export OMMD_MODEL=<stub /v1/models 回的 id；stub 不檢查時用 moda>`，或在呼叫 ommd 時加 `--model`。
   - 必修：D-034、D-035、D-038、D-040、D-048、D-049、D-051、D-058、D-059、SA-076 的 `.sh`，以及 `OMMD-UTF8-ERROR.sh`（D-062 會轉呼它）。
   - 順便檢查：lead 用 `rg` 掃過，以下腳本有 unset 但沒出現 `OMMD_MODEL`／`--model`：D-076、REBRAND-oh-my-jet-1、SA-064、SA-065、SA-067、SA-073、SA-074、SA-078、SA-084、SA-101、SA-113、SA-176、SA-203、SA-211、SA-212、SA-273。
     - 會送模型請求的才補。
     - 只測 `--help`、子命令或不送請求的不用補，在 Reply 註「不需」。
2. 驗證：在沙盒用 rc.13 並行槽執行檔跑必修的 11 項，指令是 `bash <腳本> <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`，要求全部 PASS。
   - 有餘力再用主執行檔 `/home/ubuntu/.cargo/bin/ommd`（0.9.0-rc.1）跑一次。
   - 每個 ommd 呼叫都要有 timeout，只在沙盒跑，模型只送 stub，不讀金鑰檔。
3. commit：只 commit 改到的 `.sh`，訊息「驗收腳本補設模型（D-064 後）：<ID…>（qa）」，hash 記在 Reply。
4. 完成後在 Reply 寫結果表（項目｜rc.13 結果｜rc.1 結果），並通知 coordinator（wD:p12）可以重跑回歸。訊息開頭用【回覆 coordinator】，附本單路徑。

## 排序
插在 RC1-v0.9.0 驗收當中先做（量小、會擋回歸判定）。做完再回到 `/home/ubuntu/Workspace/oh-my-moda/handoff/RC1-v0.9.0-accept-qa.md`。

**不要做：** 不改 ommd 程式碼、不改 backlog、不判 Done、不讀印金鑰檔、不碰真實 ~/.ommd/settings.json／~/.claude.json。

## Reply

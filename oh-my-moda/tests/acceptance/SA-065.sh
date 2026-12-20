#!/usr/bin/env bash
# 驗收腳本 SA-065（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-065-doctor-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# doctor 為唯讀指令（不在 INCIDENT-claude-json-purge 須隔離 HOME 之列），且需讀真實 ~/.ommd/settings.json 才能測 API 連線，故不改 HOME；結尾比對 settings.json sha256 不變。
# 不讀、不印金鑰；ommd 呼叫一律 timeout＋</dev/null。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; SB=$(pwd -P); fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
unset OMMD_COMMIT
sha_cfg() { sha256sum "$HOME/.ommd/settings.json" 2>/dev/null | cut -c1-16; }
cfg_before=$(sha_cfg)

# fixture：兩個 cwd —— (a) 非 git 目錄（GIT_CEILING_DIRECTORIES 擋住上層沙盒 repo）；(b) 新建 git repo，HEAD 為已知 commit。
# build commit 與 cwd 無關，兩處 Commit 欄應相同、不是 unknown，且不得等於 fixture repo 的 HEAD。
NOGIT="$SB/sa065-nogit"; FIXREPO="$SB/sa065-fixrepo"
rm -rf "$NOGIT" "$FIXREPO"; mkdir -p "$NOGIT" "$FIXREPO"
git -C "$FIXREPO" init -q && GIT_AUTHOR_NAME=sa065 GIT_AUTHOR_EMAIL=sa065@invalid GIT_COMMITTER_NAME=sa065 GIT_COMMITTER_EMAIL=sa065@invalid git -C "$FIXREPO" commit -q --allow-empty -m fixture
FIXHEAD=$(git -C "$FIXREPO" rev-parse HEAD)
export GIT_CEILING_DIRECTORIES="$SB"

t0=$(date +%s%N)
out=$(cd "$NOGIT" && env -u CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC timeout 30 "$BIN" doctor </dev/null 2>&1); code=$?
ms=$(( ($(date +%s%N) - t0) / 1000000 ))
outr=$(cd "$FIXREPO" && env -u CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC timeout 30 "$BIN" doctor </dev/null 2>&1); coder=$?
echo "--- ommd doctor（cwd=非 git 目錄，exit $code，${ms}ms）"; printf '%s\n' "$out" | head -40
echo "--- ommd doctor（cwd=fixture repo HEAD=$FIXHEAD，exit $coder）"; printf '%s\n' "$outr" | grep -E '^Commit:'
field() { printf '%s\n' "$1" | sed -n "s/^$2: //p" | head -1; }

# AC-065-01：版本、提交 hash、平台、安裝路徑等基本資訊，且無錯誤
c_nogit=$(field "$out" Commit); c_repo=$(field "$outr" Commit)
v=$(field "$out" Version); p=$(field "$out" Platform); ip=$(field "$out" 'Install path')
miss=""; for k in Version Platform 'Install path' 'Install method'; do [ -n "$(field "$out" "$k")" ] || miss="$miss $k"; done
if [ "$code" -ne 0 ] || printf '%s\n' "$out" | grep -qiE 'HTTP 4[0-9][0-9]|error'; then
  ng 1 "doctor 非零退出或含錯誤（exit $code）"
elif [ -n "$miss" ]; then
  ng 1 "缺欄位：$miss"
elif [ "$c_nogit" = unknown ] || [ "$c_repo" = "$FIXHEAD" ] || [ "$c_nogit" != "$c_repo" ]; then
  ng 1 "Commit 非 build commit：cwd 非 git → '$c_nogit'；cwd=fixture repo → '$c_repo'（fixture HEAD $FIXHEAD）。其餘 Version=$v Platform=$p Install path=$ip"
else
  ok 1 "Version=$v Commit=$c_nogit Platform=$p Install path=$ip，exit 0，與 cwd 無關"
fi

# AC-065-02：搜尋、自動更新、API 連線、遠端控制、組織政策、訂閱驗證狀態
miss=""; for k in 'Search' 'Auto-updates' 'API connectivity' 'Remote control' 'Organization policy' 'Subscription verification'; do
  printf '%s\n' "$out" | grep -qE "^$k:" || miss="$miss [$k]"; done
# API 連線須是真的檢查：base URL 指向關閉的埠時應為 no
dead=$(cd "$NOGIT" && env -u CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC OMMD_BASE_URL=http://127.0.0.1:9 timeout 30 "$BIN" doctor </dev/null 2>&1 | grep -E '^API connectivity:')
api=$(field "$out" 'API connectivity')
echo "--- OMMD_BASE_URL=http://127.0.0.1:9 → $dead"
if [ -z "$miss" ] && [ "$api" = yes ] && [ "$dead" = "API connectivity: no" ]; then
  ok 2 "六項皆輸出；API connectivity 正常=yes、死埠=no（實際檢查）"
else
  ng 2 "缺項：${miss:-無}；API connectivity 正常='$api'、死埠='$dead'"
fi

# AC-065-03：CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 → Auto-updates: disabled 且不測試 API 連線（strace 確認無 TCP connect）
ST="$SB/sa065-strace.log"; rm -f "$ST"
if command -v strace >/dev/null; then
  out3=$(cd "$NOGIT" && CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 strace -f -qq -e trace=connect -o "$ST" timeout 30 "$BIN" doctor </dev/null 2>&1); code3=$?
  nconn=$(grep -E 'AF_INET6?' "$ST" 2>/dev/null | grep -vc 'htons(15001)')
else
  out3=$(cd "$NOGIT" && CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 timeout 30 "$BIN" doctor </dev/null 2>&1); code3=$?; nconn=NA
fi
echo "--- CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1（exit $code3；除 remote-control 本機探測 15001 外 TCP connect 次數：$nconn）"
printf '%s\n' "$out3" | grep -E '^(Auto-updates|API connectivity):'
if [ "$code3" -eq 0 ] && printf '%s\n' "$out3" | grep -qx 'Auto-updates: disabled' \
   && printf '%s\n' "$out3" | grep -qE '^API connectivity: skipped' && [ "$nconn" = 0 ]; then
  ok 3 "Auto-updates: disabled；API connectivity: skipped；strace 無對外 TCP connect"
else
  ng 3 "exit $code3；輸出：$(printf '%s\n' "$out3" | grep -E '^(Auto-updates|API connectivity):' | tr '\n' ' ')；對外 connect=$nconn"
fi

# AC-065-04：格式一致（標題＋分隔線、頂層 `Key: value`、群組標題 `Key:` 後接兩格縮排 `  Key: value`、布林值 yes/no）
bad=$(printf '%s\n' "$out" | sed -n '4,$p' | grep -vE '^$|^[A-Z][A-Za-z -]*: .+$|^[A-Z][A-Za-z -]*:$|^  [A-Z][A-Za-z -]*: .+$')
boolbad=$(printf '%s\n' "$out" | grep -E '^ *(Available|Authorized keys|API connectivity): ' | grep -vE ': (yes|no|skipped .*)$')
hdr=$(printf '%s\n' "$out" | sed -n '1,2p' | tr '\n' '|')
if [ "$hdr" = "ommd doctor|===========|" ] && [ -z "$bad" ] && [ -z "$boolbad" ] && [ "$ms" -lt 5000 ]; then
  ok 4 "標題/分隔線、縮排、冒號後一空白、布林值 yes/no 全部一致；耗時 ${ms}ms（NFR<5s）"
else
  ng 4 "格式不一致：標題='$hdr'；不合規行='$bad'；布林值異常='$boolbad'；耗時 ${ms}ms"
fi

cfg_after=$(sha_cfg)
echo "INFO ~/.ommd/settings.json sha256 前後：$cfg_before / $cfg_after"
[ "$cfg_before" = "$cfg_after" ] || ng 0 "doctor 改動了使用者設定檔"
rm -rf "$NOGIT" "$FIXREPO"
exit $fail

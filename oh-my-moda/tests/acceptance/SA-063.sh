#!/usr/bin/env bash
# 驗收腳本 SA-063（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-063-plugin-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# Isolate HOME to sandbox to avoid touching user's actual ~/.claude
export HOME="$SB"
# Ensure .claude directory exists
mkdir -p "$HOME/.claude"

# 1 AC-063-01：執行 `ommd plugin list`，退出碼 0，輸出包含已安裝外掛清單（空清單亦須正常輸出而非報錯）。
out=$(timeout 10 "$BIN" plugin list 2>&1); exit_code=$?
if [[ $exit_code -ne 0 ]]; then
    ng 1 "plugin list 退出碼非零：$exit_code"; echo "$out"
else
    ok 1 "plugin list 退出碼 0"
    # Check that output is not an error message (like "未知子命令")
    if echo "$out" | grep -q "未知子命令\|unknown subcommand\|error:"; then
        ng 1 "plugin list 輸出錯誤訊息"; echo "$out"
    else
        : # output may be empty or list
    fi
fi

# 2 AC-063-02：執行 `ommd plugin install <測試用 marketplace 外掛>` 成功後，`ommd plugin list` 顯示該外掛為 enabled；執行 `ommd plugin disable <name>` 後狀態變為 disabled；`enable` 後復原。
# 本機禁止執行 plugin 的安裝／更新／解除安裝（lead 2027-01-01、批次限制）：本腳本不含這些指令。
skip 2 "AC-063-02 需安裝外掛，本機禁止，未測"
# disable/enable 只確認子命令被接受（不代表 AC-063-02 通過）
out=$(timeout 10 "$BIN" plugin disable dummy 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 2 "plugin disable 子命令不存在（exit 2）"
else
    ok 2 "plugin disable 子命令被接受"
fi
out=$(timeout 10 "$BIN" plugin enable dummy 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 2 "plugin enable 子命令不存在（exit 2）"
else
    ok 2 "plugin enable 子命令被接受"
fi

# 3 AC-063-03：對一個含語法錯誤的 marketplace.json 執行 `ommd plugin validate <path>`，輸出錯誤位置並以非零退出碼結束。
# Create an invalid JSON file
INVALID_JSON="$SB/invalid.json"
echo '{ invalid json' > "$INVALID_JSON"
out=$(timeout 10 "$BIN" plugin validate "$INVALID_JSON" 2>&1); exit_code=$?
if [[ $exit_code -eq 0 ]]; then
    ng 3 "plugin validate 對無效 JSON 應返回非零退出碼，但返回 0"
elif [[ $exit_code -eq 2 ]]; then
    ng 3 "plugin validate 子命令不存在（exit 2）"
else
    ok 3 "plugin validate 返回非零退出碼（$exit_code）"
    # Check that error output contains something about error position
    if echo "$out" | grep -q "Error\|error\|位置\|位址"; then
        : # ok
    else
        ng 3 "錯誤輸出未顯示錯誤位置"; echo "$out"
    fi
fi

# 4 AC-063-04：執行 `ommd plugin init my-test-plugin` 後，目錄 `~/.claude/skills/my-test-plugin/` 存在且含合法 manifest，下次啟動可被識別.
# We'll run init and check if directory created.
out=$(timeout 10 "$BIN" plugin init my-test-plugin 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 4 "plugin init 子命令不存在（exit 2）"
else
    ok 4 "plugin init 子命令被接受（非 exit 2）"
    # Check if directory created
    if [[ -d "$HOME/.claude/skills/my-test-plugin" ]]; then
        ok 4a "產生目錄 $HOME/.claude/skills/my-test-plugin 存在"
        # manifest 位置：REQ-063 FR-063-08（D-267）.claude-plugin/plugin.json＋根目錄 SKILL.md，不建立根目錄 plugin.json
        P="$HOME/.claude/skills/my-test-plugin"
        if [[ -f "$P/.claude-plugin/plugin.json" && -f "$P/SKILL.md" && ! -e "$P/plugin.json" ]]; then
            ok 4b "manifest 檔案存在（.claude-plugin/plugin.json、SKILL.md；沒有根目錄 plugin.json）"
            # Validate that it's valid JSON
            if jq -e . "$P/.claude-plugin/plugin.json" >/dev/null 2>&1; then
                ok 4c "manifest 是合法 JSON"
            else
                ng 4c "manifest 不是合法 JSON"
            fi
        else
            ng 4b "manifest 檔案不存在"
        fi
    else
        ng 4a "產生目錄不存在"
    fi
fi

# 5 AC-063-05：`ommd plugin uninstall <name>` 完成後，`ommd plugin list` 不再列出該外掛，且其 skills 不再被載入.
# 本機禁止解除安裝外掛（含任何別名，假 HOME 亦同；lead 2027-01-01）。改以 CI 自動測試 sa063_* 為證，見驗收檔。
skip 5 "AC-063-05 需解除安裝外掛，本機禁止；非部署版實測，見驗收檔的 CI 證據"

# ---- 以下為不需安裝／解除安裝的條文 ----
W="$SB/SA-063-w"; rm -rf "$W"; mkdir -p "$W"
export GIT_CONFIG_NOSYSTEM=1 XDG_CONFIG_HOME="$SB/.config" XDG_DATA_HOME="$SB/.local/share" XDG_STATE_HOME="$SB/.local/state" XDG_CACHE_HOME="$SB/.cache"
BINP=$(command -v "$BIN") || { ng 0 "找不到執行檔 $BIN"; exit 1; }
RC=0; OUT=""
run() { OUT=$(cd "$W" && timeout 30 "$BINP" plugin "$@" </dev/null 2>&1); RC=$?; }
expect() { # 編號 說明 期望RC 需含字串（可空）
    if [[ "$RC" == "$3" ]] && { [[ -z "${4:-}" ]] || grep -qE -- "$4" <<<"$OUT"; }; then ok "$1" "$2（rc=$RC）"
    else ng "$1" "$2（rc=$RC 期望 $3 含 '${4:-}'）"; head -8 <<<"$OUT"; fi
}

# 3b AC-063-03：marketplace.json 語法錯誤，輸出位置、非零退出；對照：修正後 exit 0
mkdir -p "$W/m3/.claude-plugin"; printf '{"name":"m","owner":{"name":"o"},"plugins":[' > "$W/m3/.claude-plugin/marketplace.json"
run validate "$W/m3"; expect 3b "壞 marketplace.json 非零並指出行欄" 1 'line [0-9]+, column [0-9]+'
printf '{"name":"m","owner":{"name":"o"},"plugins":[]}' > "$W/m3/.claude-plugin/marketplace.json"
run validate "$W/m3"; expect 3c "對照：修正後 exit 0" 0

# 6 AC-063-06：加入本機 marketplace
HOME="$W/h6"; mkdir -p "$HOME/.ommd" "$HOME/.claude"
printf '{"theme":"dark"}' > "$HOME/.ommd/settings.json"; printf '{"model":"mine"}' > "$HOME/.claude/settings.json"
mkdir -p "$W/mk/.claude-plugin" "$W/mk/good/.claude-plugin" "$W/mk/good/skills/g"
printf '{"name":"mk","owner":{"name":"o"},"plugins":[{"name":"good","source":"./good"}]}' > "$W/mk/.claude-plugin/marketplace.json"
printf '{"name":"good","version":"1.2.3"}' > "$W/mk/good/.claude-plugin/plugin.json"
printf -- '---\nname: g\ndescription: d\n---\nbody\n' > "$W/mk/good/skills/g/SKILL.md"
src0=$(cd "$W/mk" && find . -type f -exec sha256sum {} + | sort)
cs0=$(sha256sum "$HOME/.claude/settings.json")
run marketplace list; expect 6.0 "對照：加入前 list 不含 mk" 0; grep -qw mk <<<"$OUT" && ng 6.0b "加入前已列出 mk"
run marketplace add "$W/mk"; expect 6.1 "marketplace add <目錄> exit 0" 0
if jq -e '.theme=="dark" and (.extraKnownMarketplaces|has("mk"))' "$HOME/.ommd/settings.json" >/dev/null; then ok 6.2 "~/.ommd/settings.json 出現 mk、原有鍵不變"; else ng 6.2 "設定不符"; cat "$HOME/.ommd/settings.json"; fi
[[ "$(sha256sum "$HOME/.claude/settings.json")" == "$cs0" ]] && ok 6.3 "~/.claude/settings.json 不變" || ng 6.3 "~/.claude/settings.json 改變"
run marketplace list; expect 6.4 "marketplace list 顯示 mk" 0 '(^|[^[:alnum:]])mk([^[:alnum:]]|$)'
run marketplace add "$W/mk"; expect 6.5 "重複加入 exit 0" 0
run marketplace add "$W/mk/.claude-plugin/marketplace.json"; expect 6.6 "改用 marketplace.json 路徑 exit 0" 0
HOME="$W/h6b"; mkdir -p "$HOME"
run marketplace add "$W/mk/.claude-plugin/marketplace.json"; expect 6.7 "全新 HOME 直接用 marketplace.json 路徑" 0
run marketplace list; expect 6.8 "全新 HOME list 顯示 mk" 0 '(^|[^[:alnum:]])mk([^[:alnum:]]|$)'
[[ "$(cd "$W/mk" && find . -type f -exec sha256sum {} + | sort)" == "$src0" ]] && ok 6.9 "使用者的 mk 目錄內容不變" || ng 6.9 "mk 目錄改變"

# 9 AC-063-09：加入失敗一律 exit 1、設定不變、無殘留（對照：6.1 同一命令成功）
HOME="$W/h9"; mkdir -p "$HOME/.ommd"; printf '{"theme":"dark"}' > "$HOME/.ommd/settings.json"
mkm() { mkdir -p "$W/$1/.claude-plugin"; printf '%s' "$2" > "$W/$1/.claude-plugin/marketplace.json"; }
mkdir -p "$W/a9-nofile"
mkm a9-bad '{ bad'
mkm a9-noname '{"owner":{"name":"o"},"plugins":[]}'
mkm a9-space '{"name":"a b","owner":{"name":"o"},"plugins":[]}'
mkm a9-builtin '{"name":"builtin","owner":{"name":"o"},"plugins":[]}'
snap() { (cd "$HOME" && find . -mindepth 1 | sort; cat .ommd/settings.json); }
before=$(snap)
i=0
for s in "$W/nope-dir" "$W/a9-nofile" "$W/a9-bad" "$W/a9-noname" "$W/a9-space" "$W/a9-builtin" "not a source" "http://127.0.0.1:1/x.git"; do
    i=$((i+1)); run marketplace add "$s"; expect 9.$i "add ${s#"$W/"} → exit 1" 1
    echo "    $(head -2 <<<"$OUT" | tr '\n' ' ' | cut -c1-200)"
done
after=$(snap)
[[ "$after" == "$before" ]] && ok 9.same "8 次失敗後 HOME 檔案清單與設定不變" || { ng 9.same "HOME 有變化"; diff <(echo "$before") <(echo "$after") | head; }

# 14 AC-063-14
run marketplace search x; if [[ $RC != 0 ]] && grep -qiE "unrecognized|unknown|不認得|invalid subcommand" <<<"$OUT"; then ok 14 "marketplace search x 非零、不認得的子命令（rc=$RC）"; else ng 14 "rc=$RC"; head -5 <<<"$OUT"; fi

# 16 AC-063-16：欄位檢查（目錄與直接指定檔各一次）
B='"name":"x","version":"0.1.0","description":"d"'
mkp() { mkdir -p "$W/$1/.claude-plugin"; printf '%s' "$2" > "$W/$1/.claude-plugin/plugin.json"; }
both() { # 編號 JSON 期望RC 關鍵字...
    local id=$1 json=$2 want=$3 t k good=1 msg=""; shift 3; mkp "p$id" "$json"
    for t in "$W/p$id" "$W/p$id/.claude-plugin/plugin.json"; do
        run validate "$t"; msg+="rc=$RC "
        [[ $RC == "$want" ]] || good=0
        if [[ $want == 1 ]]; then for k in plugin.json "$@"; do grep -qF -- "$k" <<<"$OUT" || good=0; done; fi
    done
    [[ $good == 1 ]] && ok "$id" "目錄與直接指定：$json → $msg" || { ng "$id" "$json → $msg"; head -8 <<<"$OUT"; }
}
both 16.1 "{$B,\"author\":\"a\"}" 1 author
both 16.2 "{$B,\"author\":{}}" 1 author.name
both 16.3 "{$B,\"author\":{\"name\":\"\"}}" 1 author.name
both 16.4 "{$B,\"author\":{\"name\":5}}" 1 author.name
both 16.5 '{"name":"my demo"}' 1 name
both 16.6 '{"name":"a\tb"}' 1 name
both 16.7 "{$B,\"homepage\":\"example.com\"}" 1 homepage
both 16.8 "{$B,\"homepage\":\"\"}" 1 homepage
both 16.9 "{$B,\"homepage\":\"http://\"}" 1 homepage
both 16.10 "{$B,\"author\":{\"name\":\"a\"}}" 0
both 16.11 "{$B}" 0
both 16.12 "{$B,\"homepage\":\"https://e.invalid/x\"}" 0
both 16.13 "{$B,\"homepage\":\"mailto:a@b.c\"}" 0
both 16.14 '{"name":"my demo","author":"a","homepage":"x"}' 1 name author homepage

# 17 AC-063-17：根目錄清單與失效連結
loc='Claude Code|\.claude-plugin'
haswarn() { grep -qE "$loc" <<<"$OUT"; }
for k in root nested; do
    d="$W/c-$k"; mkdir -p "$d"; printf '{%s}' "$B" > "$d/plugin.json"
    if [[ $k == root ]]; then s="$d/SKILL.md"; else mkdir -p "$d/skills/s1"; s="$d/skills/s1/SKILL.md"; fi
    printf -- '---\nname: s1\ndescription: d\n---\n' > "$s"
    run validate "$d"; expect 17.$k "只有根目錄清單（$k 技能）exit 0 有位置警告" 0 "$loc"
    run validate --strict "$d"; expect 17.$k-strict "同上 --strict exit 1" 1
done
mkdir -p "$W/c-syn" "$W/c-auth"; printf '{"name":"x",' > "$W/c-syn/plugin.json"; printf '{%s,"author":"a"}' "$B" > "$W/c-auth/plugin.json"
for k in syn auth; do run validate "$W/c-$k"; if [[ $RC == 1 ]] && grep -q plugin.json <<<"$OUT" && haswarn; then ok 17.$k "根目錄清單錯誤（$k）exit 1、指出檔案、有位置警告"; else ng 17.$k "rc=$RC"; head -8 <<<"$OUT"; fi; done
mkp c-two "{$B}"; printf '{"name":"x",' > "$W/c-two/plugin.json"
run validate "$W/c-two"; if [[ $RC == 0 ]] && ! haswarn; then ok 17.two "兩處清單只有根目錄損壞 → exit 0、無位置警告"; else ng 17.two "rc=$RC"; head -8 <<<"$OUT"; fi
mkdir -p "$W/c-link/.claude-plugin"; ln -s "$W/c-link/nope.json" "$W/c-link/.claude-plugin/plugin.json"
run validate "$W/c-link"; expect 17.link "失效連結 exit 1" 1
printf '{%s}' "$B" > "$W/c-link/plugin.json"
run validate "$W/c-link"; expect 17.link2 "失效連結＋根目錄正確清單 仍 exit 1" 1

# 18 AC-063-18：init（git 設定只來自本腳本建立的檔案；plugin install 子項不執行）
unset GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_CONFIG_GLOBAL
nh() { HOME="$W/h18-$1"; mkdir -p "$HOME"; [[ -z "${2:-}" ]] || printf "[user]\n$2" > "$HOME/.gitconfig"; }
author() { jq -cS 'if has("author") then .author else "MISSING" end' "$1" 2>/dev/null; }
GG='\tname = G\n\temail = g@example.invalid\n'
files() { (cd "$1" && find . -type f | sort | tr '\n' ' '); }
WANT="./.claude-plugin/plugin.json ./SKILL.md "
nh base "$GG"; run init demo; D="$HOME/.claude/skills/demo"
expect 18.1 "init demo exit 0" 0
[[ "$(files "$D")" == "$WANT" ]] && ok 18.2 "只產生兩個檔案" || ng 18.2 "$(files "$D")"
if jq -e '.skills==["./"]' "$D/.claude-plugin/plugin.json" >/dev/null && ! grep -qi author "$D/SKILL.md" && ! grep -q Unknown "$D/.claude-plugin/plugin.json" "$D/SKILL.md"; then ok 18.3 "skills [./]、SKILL.md 無作者、無 Unknown"; else ng 18.3 "產物內容不符"; fi
row() { # id gitconfig 期望author 參數...
    local id=$1 want=$3 got; nh "$id" "$2"; shift 3
    run init p "$@"; got=$(author "$HOME/.claude/skills/p/.claude-plugin/plugin.json")
    if [[ $RC == 0 && "$got" == "$want" ]]; then ok "18.$id" "author=$got"; else ng "18.$id" "rc=$RC author=$got 期望 $want"; fi
    echo "    $(grep -iE 'author|作者' <<<"$OUT" | head -2 | tr '\n' ' ')"
}
row t1 "$GG" '{"email":"g@example.invalid","name":"G"}'
row t2 "$GG" '{"email":"g@example.invalid","name":"Me"}' --author Me
row t3 "$GG" '"MISSING"' --author ""
row t4 '\tname = G\n' '{"name":"G"}'
row t5 '\temail = g@example.invalid\n' '"MISSING"'
row t6 '' '"MISSING"'
row t7 '' '{"name":"Me"}' --author Me
nh t8; mkdir -p "$W/nogit"; OUT=$(cd "$W" && timeout 30 env PATH="$W/nogit" HOME="$HOME" "$BINP" plugin init p </dev/null 2>&1); RC=$?
got=$(author "$HOME/.claude/skills/p/.claude-plugin/plugin.json"); [[ $RC == 0 && $got == '"MISSING"' ]] && ok 18.t8 "PATH 無 git：省略、exit 0" || ng 18.t8 "rc=$RC author=$got"
nh t9 "$GG"; mkdir -p "$W/proj9"; (cd "$W/proj9" && git init -q && git config user.name P && git config user.email p@example.invalid)
OUT=$(cd "$W/proj9" && timeout 30 "$BINP" plugin init p </dev/null 2>&1); RC=$?
got=$(author "$HOME/.claude/skills/p/.claude-plugin/plugin.json"); [[ $RC == 0 && $got == '{"email":"p@example.invalid","name":"P"}' ]] && ok 18.t9 "專案層值" || ng 18.t9 "rc=$RC author=$got"
n=0
for desc in 'a: b' 'say "hi" #x' $'line1\nline2'; do
    n=$((n+1)); nh "d$n" "$GG"; run init p --description "$desc"; [[ $RC == 0 ]] || ng 18.d$n "init rc=$RC"
    run validate "$HOME/.claude/skills/p"; expect 18.d$n "description 特殊字元產物 ommd validate" 0
done
if command -v claude >/dev/null; then
    for p in "$W/h18-base/.claude/skills/demo" "$W/h18-d1/.claude/skills/p" "$W/h18-d2/.claude/skills/p" "$W/h18-d3/.claude/skills/p"; do
        mkdir -p "$W/cchome"
        OUT=$(cd "$W" && timeout 60 env -i PATH="$PATH" HOME="$W/cchome" CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 ANTHROPIC_API_KEY=sk-fake ANTHROPIC_BASE_URL=http://127.0.0.1:1 claude plugin validate "$p" </dev/null 2>&1); RC=$?
        expect "18.cc:${p#"$W/"}" "claude plugin validate" 0
    done
else skip 18.cc "找不到 claude"; fi
nh nm "$GG"; for nm in "my demo" "" ../up a/b; do run init "$nm"; [[ $RC == 1 && -z "$(find "$HOME" -name plugin.json -o -name SKILL.md)" ]] && ok "18.name[$nm]" "exit 1、無新檔" || ng "18.name[$nm]" "rc=$RC"; done
run new nw; [[ $RC == 0 && "$(files "$HOME/.claude/skills/nw")" == "$WANT" ]] && ok 18.new "new 產物相同" || ng 18.new "rc=$RC"
run init dd --directory "$W/dirx"; [[ $RC == 0 && "$(files "$W/dirx/dd")" == "$WANT" ]] && ok 18.dir "--directory 產物相同" || ng 18.dir "rc=$RC"
HOME="$W/h18-base"; s0=$(cd "$D" && sha256sum SKILL.md .claude-plugin/plugin.json)
run init demo; [[ $RC == 1 && "$(cd "$D" && sha256sum SKILL.md .claude-plugin/plugin.json)" == "$s0" ]] && ok 18.dup "重複 init exit 1、檔案不變" || ng 18.dup "rc=$RC"
run init demo --force --description NEWDESC; [[ $RC == 0 ]] && grep -q NEWDESC "$D/.claude-plugin/plugin.json" && ok 18.force "--force 覆寫" || ng 18.force "rc=$RC"
nh mine "$GG"; mkdir -p "$HOME/.claude/skills/mine"; printf MINE > "$HOME/.claude/skills/mine/SKILL.md"
run init mine; [[ $RC == 0 && "$(cat "$HOME/.claude/skills/mine/SKILL.md")" == MINE && -f "$HOME/.claude/skills/mine/.claude-plugin/plugin.json" ]] && ok 18.mine "MINE 不變、產生清單" || ng 18.mine "rc=$RC"

# 4s／18s：init 產物於下一個會話可用（本機 stub；看送給模型的請求內容）
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
python3 -I - "$SB" "$BINP" "$HERE" SA-063 <<'PY' || fail=1
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
for tag, name in (("s4", "my-test-plugin"), ("s18", "demo"), ("ctl", None)):
    c = Case(tag)
    if name:
        c.run("plugin", "init", name, t=30)
    c.run("-p", "hi", t=60)
    body = json.dumps(c.reqs[0]["req"], ensure_ascii=False) if c.reqs else ""
    if name is None:
        check("4s.ctl", bool(body) and "my-test-plugin" not in body and not re.search(r"- demo(:demo)?[: \\]", body), "對照：未 init 的會話請求不含該技能（rc=%s）" % c.rc)
    else:
        lines = re.findall(r"- (%s(?::%s)?)(?=[: ]|\\n)" % (name, name), body)
        check("4s." + name, c.rc == 0 and len(lines) == 1, "init %s 後新會話請求中技能清單項目：%s（rc=%s）" % (name, lines, c.rc))
        info("4s." + name, "出現處：%s" % [body[max(0, m.start() - 60):m.start() + 60] for m in re.finditer(name, body)][:3])
sys.exit(1 if FAIL else 0)
PY
skip 7/8/10/11/12/13/19 "需安裝（或移除由其安裝的）外掛，本機禁止，未測"

exit $fail
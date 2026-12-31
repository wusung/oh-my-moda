# shellcheck shell=bash
# shellcheck disable=SC2034   # HTO、HH、HCHAIN 等由載入的 hook 讀取
# scripts/hooks/ 共用：固定 PATH／jq、shell 指令詞法正規化、擋下紀錄（2026-12-08 審查 H2／H4）。由 hook 以 `. "${BASH_SOURCE[0]%/*}/lib-hook.sh"` 載入。
#
# PATH 固定 /usr/bin:/bin 在最前（jq、git、rg、perl 一律用系統版，不受 PATH 注入影響），只追加 herdr 所在目錄。
# 測試覆寫（只給 scripts/tests/hooks-test.sh 用；hook 的環境來自 moda 啟動程序，agent 的 Bash tool 無法改）：
#   OMMD_HOOK_JQ=<jq 絕對路徑>   以指定 jq 執行（測 jq 1.7.1／損壞 jq）。不用 PATH 覆寫的理由：PATH 已固定 /usr/bin 優先，系統 jq 一定勝出。
#   OMMD_HOOK_BIN=<目錄>         取代 ~/.local/bin（測試的假 herdr）；排在 /usr/bin:/bin 之後，不能遮蔽系統工具。
# 工作階段判斷（2026-12-09 審查 Q2）：moda／ommd-moda agent＝ANTHROPIC_BASE_URL 或 OMMD_BASE_URL 指向本機 litellm（與 lib-roles.sh is_agent_session 同義）。
#   hook 載入本檔後第一件事就是 `hook_is_agent_session || exit 0`；非 agent 工作階段載入到這裡就返回（不設 PATH、不檢查 perl、不讀 stdin、不跑 fail-closed 外殼）。
#   HOOK_LIB_FULL=1：一律完整載入（unexecuted-cmd-guard --audit 在非 agent 工作階段使用）。
# herdr workspace wD 內的 Claude 工作階段同樣算 agent（2026-12-31：token b 期間各分頁改用 Claude，直接 `claude --model …` 啟動時沒有上述標記，防護全部失效）；
#   只有 coordinator pane（lib-roles.sh COORD_PANE）不受限。pane 重建換號時兩處一起改。wD 以外的工作階段不受影響。
hook_is_agent_session() {
  [ "${ANTHROPIC_BASE_URL:-}" = http://127.0.0.1:4000 ] || [ "${OMMD_BASE_URL:-}" = http://127.0.0.1:4000 ] && return 0
  [ "${HERDR_WORKSPACE_ID:-}" = wD ] && [ -n "${HERDR_PANE_ID:-}" ] && [ "${HERDR_PANE_ID:-}" != wD:p12 ]
}
hook_is_agent_session || [ -n "${HOOK_LIB_FULL:-}" ] || return 0
PATH=/usr/bin:/bin:${OMMD_HOOK_BIN:-/home/ubuntu/.local/bin}
export PATH
HOOK_JQ=/usr/bin/jq
[[ ${OMMD_HOOK_JQ:-} == /* && -x ${OMMD_HOOK_JQ:-} ]] && HOOK_JQ=$OMMD_HOOK_JQ
jq() { "$HOOK_JQ" "$@"; }
# 詞法正規化用系統 perl；沒有 perl 時載入失敗（hook 依定位 fail-closed 或可見報錯，不靜默放行）
[ -x /usr/bin/perl ] || { echo "lib-hook.sh：找不到 /usr/bin/perl" >&2; return 1; }

# hook_lex <指令>：以 perl（一次 fork）依 shell 詞法切成記號並切出簡單指令，設定 HCN（簡單指令數）、HAMP（1＝有 & 背景）、HCL（每個簡單指令一行，由 hook_words 讀）、HFULL、HSTRUCT。
#   perl 內部記號：
#   型別：W 字（引號字元去掉、內容保留；$'…' 解碼；英數前的反斜線去掉，跳脫的運算子字元換成 _；換行換成空白）
#         O 運算子（; && || | |& & ( ) $( NL；反引號與 <( >( 都轉成 $( … )）
#         R 重導向（2>&1、>、>>、&>、<、<<、<<<…；其後的 W 是目標）
#   heredoc 本文、# 註解、\＋換行續行都去掉；雙引號內的 $( )、` ` 內容附加在最後（NL $( … )），仍會被檢查。
#   每個簡單指令另算「可能含 ommd」旗標（字含 om、md、glob／brace 字元或分離執行指令名）與輸出上限（所在管線接到 head／tail／wc／grep -m；
#   ( ) { } 群組看群組之後；$( ) 內的輸出要在裡面就限制）。bash 端只循序讀 HCL，不對大陣列逐一索引（bash 陣列隨機存取是 O(n)）。
#   HFULL：所有記號以空白串接（字保留內容）——比對「NAME=」這類即使在引號內也算的寫法。
#   HSTRUCT：同上，但含空白或 shell 特殊字元的字換成 ''——比對指令結構（git 子指令、gh、cd），commit 訊息等引號內文字不算。
HOOK_LEX_PL='
use strict; use warnings;
my $s = do { local $/; <STDIN> }; $s = "" unless defined $s; $s =~ s/\r//g;
my $i = 0; my $n = length $s; my @hd; my @def; my @out;
sub dec { my $t = shift; my %m = (n=>"\n", t=>"\t", r=>"\r", a=>"\a", b=>"\b", e=>"\e", E=>"\e", f=>"\f", v=>"\x0b", "\\"=>"\\", "\x27"=>"\x27", "\""=>"\"", "?"=>"?");
  $t =~ s/\\(x[0-9A-Fa-f]{1,2}|u[0-9A-Fa-f]{1,4}|U[0-9A-Fa-f]{1,8}|[0-7]{1,3}|c.|.)/
    my $e = $1; $e =~ m{^x(.+)}s ? chr(hex $1) : $e =~ m{^[uU](.+)}s ? chr(hex $1) : $e =~ m{^([0-7]+)$} ? chr(oct $1) :
    $e =~ m{^c(.)}s ? chr(ord(uc $1) & 31) : exists $m{$e} ? $m{$e} : "\\$e"/gse; return $t; }
sub heredocs { while (my $h = shift @hd) { my ($d, $tab) = @$h;
    while ($i < $n) { my $e = index($s, "\n", $i); my $line = $e < 0 ? substr($s, $i) : substr($s, $i, $e - $i);
      $i = $e < 0 ? $n : $e + 1; my $l = $line; $l =~ s/^\t+// if $tab; last if $l eq $d; } } }
sub lex { my ($stop, $tok) = @_;
  my $w; my $depth = 0; my $pend_hd = 0;
  my $flush = sub { if (defined $w) { $w =~ s/\n/ /g; push @$tok, "W\t$w"; undef $w; }
                    if ($pend_hd) { my $d = $tok->[-1]; $d =~ s/^W\t//; push @hd, [$d, $pend_hd == 2]; $pend_hd = 0; } };
  while ($i < $n) {
    my $c = substr($s, $i, 1); my $c2 = substr($s, $i, 2); my $c3 = substr($s, $i, 3);
    if ($c eq "\\") { my $x = substr($s, $i + 1, 1); $i += 2; next if $x eq "\n";
      $w .= ($x =~ /[A-Za-z0-9_.\/=+:@,%-]/ ? $x : "_"); next; }
    if ($c eq " " || $c eq "\t") { $flush->(); $i++; next; }
    if ($c eq "\n") { $flush->(); push @$tok, "O\tNL"; $i++; heredocs(); next; }
    if ($c eq "#" && !defined $w) { my $e = index($s, "\n", $i); $i = $e < 0 ? $n : $e; next; }
    if ($c eq "\x27") { my $e = index($s, "\x27", $i + 1); $e = $n if $e < 0; $w .= substr($s, $i + 1, $e - $i - 1); $i = $e + 1; next; }
    if ($c2 eq "\$\x27") { my $j = $i + 2; my $t = "";
      while ($j < $n) { my $d = substr($s, $j, 1); if ($d eq "\\") { $t .= substr($s, $j, 2); $j += 2; next; } last if $d eq "\x27"; $t .= $d; $j++; }
      $w .= dec($t); $i = $j + 1; next; }
    if ($c eq "\"" || $c2 eq "\$\"") { $i += ($c eq "\"" ? 1 : 2); $w .= "";
      while ($i < $n) { my $d = substr($s, $i, 1);
        if ($d eq "\\") { my $x = substr($s, $i + 1, 1); $i += 2; next if $x eq "\n"; $w .= ($x =~ /[\$`"\\]/ ? $x : "\\$x"); next; }
        if ($d eq "\"") { $i++; last; }
        if (substr($s, $i, 2) eq "\$(") { $i += 2; my @sub; lex(")", \@sub); push @def, "O\tNL", "O\t\$(", @sub, "O\t)"; $w .= "\$()"; next; }
        if ($d eq "`") { $i++; my @sub; lex("`", \@sub); push @def, "O\tNL", "O\t\$(", @sub, "O\t)"; $w .= "\$()"; next; }
        $w .= $d; $i++; }
      next; }
    if ($c2 eq "\${") { my $e = index($s, "}", $i); $e = $n - 1 if $e < 0; $w .= substr($s, $i, $e - $i + 1); $i = $e + 1; next; }
    if ($c2 eq "\$(" || (($c2 eq "<(" || $c2 eq ">(") && !defined $w)) { $i += 2; my @sub; lex(")", \@sub); push @def, "O\tNL", "O\t\$(", @sub, "O\t)"; $w .= "\$()"; next; }
    if ($c eq "`") { if (defined $stop && $stop eq "`") { $flush->(); $i++; return; }
      $i++; my @sub; lex("`", \@sub); push @def, "O\tNL", "O\t\$(", @sub, "O\t)"; $w .= "\$()"; next; }
    if ($c eq ")") { $flush->(); $i++; if ($depth > 0) { $depth--; push @$tok, "O\t)"; next; }
      return if defined $stop && $stop eq ")"; push @$tok, "O\t)"; next; }
    if ($c eq "(") { $flush->(); $i++; $depth++; push @$tok, "O\t("; next; }
    if ($c =~ /[<>]/ || $c2 eq "&>") { my $fd = (defined $w && $w =~ /^[0-9]+$/) ? $w : ""; undef $w if $fd ne ""; $flush->();
      my $r; if (substr($s, $i, 3) =~ /^(&>>|&>|>>|>&|>\||<<<|<<-|<<|<&|<>|>|<)/) { $r = $1; }
      $i += length $r; if ($r eq ">&" || $r eq "<&") { if (substr($s, $i, 12) =~ /^([0-9]+-?|-)/) { $r .= $1; $i += length $1; } }
      push @$tok, "R\t$fd$r"; if ($r eq "<<" || $r eq "<<-") { $pend_hd = ($r eq "<<-") ? 2 : 1; while (substr($s, $i, 1) =~ /[ \t]/) { $i++; } }
      next; }
    if ($c2 eq "&&" || $c2 eq "||" || $c2 eq "|&" || $c2 eq ";;") { $flush->(); push @$tok, "O\t$c2"; $i += 2; next; }
    if ($c eq ";" || $c eq "|" || $c eq "&") { $flush->(); push @$tok, "O\t$c"; $i++; next; }
    $w .= $c; $i++; }
  $flush->(); }
lex(undef, \@out);
push @out, @def;
# case … in 的模式清單（`a|b*)`）不是指令：去掉模式、在 `)` 處切開；`;;` 之後回到模式、`esac` 結束（2026-12-08 重播 5907）
{ my (@o, @cs); my ($pv, $pw, $np) = ("O", "", 0);
  for my $t (@out) { my ($y, $v) = split /\t/, $t, 2; $v = "" unless defined $v;
    my $st = @cs ? $cs[-1] : ""; my $start = ($pv eq "O" || ($pv eq "W" && $pw =~ /^(?:!|then|do|else|elif|if|while|until|\{)$/));
    if ($st eq "pat") {
      if ($y eq "W" && $v eq "esac" && $np == 0) { pop @cs; push @o, "O\t;"; ($pv, $pw) = ("O", ""); next; }
      if ($y eq "O" && $v eq ")") { $cs[-1] = "body"; push @o, "O\t;"; ($pv, $pw) = ("O", ""); next; }
      $np++ if $y eq "W"; next; }
    if ($st eq "subj" && $y eq "W") { $cs[-1] = "in"; }
    elsif ($st eq "in" && $y eq "W" && $v eq "in") { push @o, $t, "O\t;"; $cs[-1] = "pat"; $np = 0; ($pv, $pw) = ("O", ""); next; }
    elsif ($y eq "W" && $start && $v eq "case") { push @cs, "subj"; }
    elsif ($st eq "body" && $y eq "O" && $v eq ";;") { push @o, $t; $cs[-1] = "pat"; $np = 0; ($pv, $pw) = ("O", ""); next; }
    elsif ($st eq "body" && $y eq "W" && $start && $v eq "esac") { pop @cs; }
    push @o, $t; ($pv, $pw) = ($y, $v); }
  @out = @o; }
my (@T, @V); for my $t (@out) { my ($y, $v) = split /\t/, $t, 2; $v = "" unless defined $v; $v =~ s/\n/ /g; push @T, $y; push @V, $v; }
my $N = @T; my (@CS, @K, @ST, @S, @E, @F); my $prev = "O"; my @stk; my $s0 = 0;
my $DET = qr/^(?:disown|tmux|screen|at|batch|script|daemonize|nohup|setsid|systemd-run|coproc|pkill|killall)$/;
for my $i (0 .. $N - 1) {
  $CS[$i] = ($prev eq "O" || ($prev eq "W" && $V[$i - 1] =~ /^(?:!|then|do|else|elif|if|while|until|\{)$/)) ? 1 : 0;
  my $k = "";
  if ($T[$i] eq "O" && ($V[$i] eq "(" || $V[$i] eq "\$(")) { $k = $V[$i]; push @stk, $k; }
  elsif ($T[$i] eq "W" && $V[$i] eq "{" && $CS[$i]) { $k = "{"; push @stk, $k; }
  elsif (($T[$i] eq "O" && $V[$i] eq ")") || ($T[$i] eq "W" && $V[$i] eq "}" && $CS[$i])) { $k = "c"; pop @stk; }
  $K[$i] = $k; $ST[$i] = join(" ", @stk); $prev = $T[$i];
  if ($T[$i] eq "O") { if ($i > $s0) { push @S, $s0; push @E, $i; } $s0 = $i + 1; }
}
if ($N > $s0) { push @S, $s0; push @E, $N; }
my (@W, @R); for my $k (0 .. $#S) { my (@w, @r); my $i = $S[$k];
  while ($i < $E[$k]) { if ($T[$i] eq "R") { if ($V[$i] =~ /[<>]&/) { push @r, $V[$i], ""; $i++; } else { push @r, $V[$i], ($i + 1 < $E[$k] ? $V[$i + 1] : ""); $i += 2; } next; }
    push @w, $V[$i]; $i++; }
  push @W, [@w]; push @R, join("\x1f", @r); }
for my $k (0 .. $#S) { my $f = 0; for my $b (@{$W[$k]}) { (my $x = $b) =~ s{.*/}{}; if ($x =~ /om|md|[*?\[{]/i || $x =~ $DET) { $f = 1; last; } } push @F, $f; }
# 管線輸出上限：簡單指令 k 的輸出（含所在 ( ) { } 群組）是否接到 | head／tail／wc／grep -m；$( ) 內的輸出被吃進記憶體，要在裡面就限制
my %AT; $AT{$S[$_]} = $_ for 0 .. $#S;
my %WRAP = map { $_ => 1 } qw(env command exec nice ionice stdbuf nohup setsid chrt taskset xargs watch sudo doas time unbuffer flock parallel timeout);
sub headword { my @w = @{$W[$_[0]]}; while (@w) { my $x = $w[0]; (my $b = $x) =~ s{.*/}{};
    if ($x =~ /^[A-Za-z_][A-Za-z0-9_]*\+?=/ || $x =~ /^(?:!|\{|\}|then|do|else)$/ || $x =~ /^-/ || $x =~ /^[0-9.]+[smhd]?$/ || $WRAP{$b}) { shift @w; next; } return ($b, "\x1f" . join("\x1f", @w) . "\x1f"); } return ("", ""); }
sub limited { my ($j, @st) = @_; my $depth = 0;
  while ($j < $N) { my $k = $K[$j];
    if ($k ne "" && $k ne "c") { $depth++; $j++; next; }
    if ($k eq "c") { if ($depth > 0) { $depth--; $j++; next; } my $top = pop @st; return 0 if !defined $top || $top eq "\$("; $j++; next; }
    if ($depth == 0 && $T[$j] eq "O") {
      if ($V[$j] eq "|" || $V[$j] eq "|&") { my $c = $AT{$j + 1};
        if (defined $c) { my ($h, $a) = headword($c); return 1 if $h =~ /^(?:head|tail|wc)$/ || ($h eq "grep" && $a =~ /\x1f(?:-m\x1f?[0-9]|--max-count)/); } }
      else { return 0 unless @st; my $d2 = 0; $j++;
        while ($j < $N) { my $kk = $K[$j]; if ($kk eq "c") { last if $d2 == 0; $d2--; } elsif ($kk ne "") { $d2++; } $j++; } next; } }
    $j++; }
  return 0; }
my $amp = (grep { $T[$_] eq "O" && $V[$_] eq "&" } 0 .. $N - 1) ? 1 : 0;
my ($full, $struct) = ("", "");
for my $i (0 .. $N - 1) { my $v = ($T[$i] eq "O" && $V[$i] eq "NL") ? "\x1f" : $V[$i]; $full .= "$v ";
  $struct .= (($T[$i] eq "W" && ($v eq "" || $v =~ /[\s;&|<>()`]/)) ? "\x27\x27" : $v) . " "; }
# 輸出：第 1 行「簡單指令數 有無 & 背景」；之後每個簡單指令一行：旗標 \x1e 輸出上限 \x1e 字（\x1f 分隔）\x1e 重導向（運算子\x1f目標…）；最後兩行 FULL、STRUCT（換行以 \x1f 表示）
print scalar(@S), " $amp\n";
for my $k (0 .. $#S) { my $lim = $F[$k] ? limited($E[$k], grep { $_ ne "" } split / /, $ST[$E[$k] - 1]) : 0;
  print "$F[$k]\x1e$lim\x1e", join("\x1f", @{$W[$k]}), "\x1e$R[$k]\n"; }
print "$full\n$struct\n";
'
hook_lex() {
  local h
  mapfile -t HCL < <(printf '%s' "$1" | perl -e "$HOOK_LEX_PL" 2>/dev/null)
  [ -n "${HCL[0]:-}" ] || { echo "hook：指令詞法分析失敗（perl），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
  h=${HCL[0]:-0 0}; HCN=${h%% *}; HAMP=${h#* }
  HFULL=${HCL[HCN+1]:-}; HFULL=${HFULL//$'\x1f'/$'\n'}; HSTRUCT=${HCL[HCN+2]:-}; HSTRUCT=${HSTRUCT//$'\x1f'/$'\n'}
}

# hook_deny <hook 名> <類別> <紀錄內容（原指令或「工具 路徑」）> <理由>：寫擋下紀錄（經 hook_log 遮蔽 TOKEN／KEY）並輸出 PreToolUse deny JSON，exit 0。
#   5 支 PreToolUse hook 一律經此擋下（2026-12-09 審查 Q8）
hook_deny() { hook_log "$1" "$2" "$3"; jq -n --arg r "$4" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'; exit 0; }
# hook_log <hook 名> <類別> <原指令>：寫一行擋下紀錄；GH_TOKEN／*_TOKEN／*KEY／Bearer 值遮成 ***，換行轉 ⏎，截 200 字
hook_log() {
  local r; r=$(sed -zE 's/(([A-Za-z0-9_]*(TOKEN|KEY|token|key|SECRET|secret|PASSWORD|password))=)("[^"]*"|'"'"'[^'"'"']*'"'"'|[^[:space:];&|]*)/\1***/g; s/(Bearer|bearer|token|Token)([[:space:]]+)[^[:space:]"'"'"']+/\1\2***/g' <<<"$3")
  r=${r%$'\n'}; r=${r//$'\n'/⏎}
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY $1${2:+/$2} | ${r:0:200}" 2>/dev/null >> /home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log
}

# ── 受保護路徑（2026-12-08 安全審查）─────────────────────────────────────
# hook_norm <字> <目錄>：~、$HOME、${HOME} 展開成 /home/ubuntu，相對路徑接在 <目錄> 後，realpath -m 正規化（.. 與符號連結）
# hook_pathclass <絕對路徑>：cred（憑證，讀寫都擋）／guard（主 tree 的防護與建置設定，寫入擋）／approved（PR 核准登記，寫入擋）／空字串
# 只防出錯的 agent，擋不住惡意 agent（變數組路徑、腳本檔、cd 進去再用相對路徑讀寫…；見 guards.md 殘餘風險）
HOOK_HOME=/home/ubuntu
HOOK_ROOT=/home/ubuntu/Workspace/oh-my-moda
hook_norm() {
  local w=$1 d=$2
  # shellcheck disable=SC2088   # 比對字面的 ~（agent 寫的字）
  case $w in '~'|'~/'*) w=$HOOK_HOME${w#\~} ;; '$HOME'*) w=$HOOK_HOME${w#\$HOME} ;; '${HOME}'*) w=$HOOK_HOME${w#\$\{HOME\}} ;; esac
  [[ $w == /* ]] || w=$d/$w
  realpath -m -- "$w" 2>/dev/null || printf '%s\n' "$w"
}
hook_pathclass() {
  case $1 in
    "$HOOK_HOME"/.config/gh|"$HOOK_HOME"/.config/gh/*|"$HOOK_HOME"/.config/claude-oauth|"$HOOK_HOME"/.config/claude-oauth/*|\
    "$HOOK_HOME"/.config/litellm-moda/master_key*|"$HOOK_HOME"/.config/nvidia|"$HOOK_HOME"/.config/nvidia/*|"$HOOK_HOME"/.config/litellm-moda/*[*?[]*) echo cred ;;
    "$HOOK_ROOT"/scripts/hooks|"$HOOK_ROOT"/scripts/hooks/*|"$HOOK_ROOT"/scripts/git-hooks|"$HOOK_ROOT"/scripts/git-hooks/*|"$HOOK_ROOT"/.github|"$HOOK_ROOT"/.github/*|\
    "$HOOK_ROOT"/oh-my-moda/rust-toolchain.toml|"$HOOK_ROOT"/oh-my-moda/.cargo|"$HOOK_ROOT"/oh-my-moda/.cargo/*) echo guard ;;
    "$HOOK_HOME"/.local/state/oh-my-moda/pr-approved|"$HOOK_HOME"/.local/state/oh-my-moda/pr-approved/*) echo approved ;;
  esac
}
# 字可能指向受保護路徑（先用 glob 篩，避免每個字都 fork realpath）
hook_maybeprot() { [[ $1 == *.config* || $1 == *hooks* || $1 == *.github* || $1 == *rust-toolchain* || $1 == *.cargo* || $1 == *pr-approved* || $1 == *..* ]]; }

# ── PreToolUse hook 的 fail-closed 外殼 ─────────────────────────────────────
# 用法（hook 載入 lib 後、讀 stdin 前）：hook_failclosed <hook 名> "$0" "$@"
# 外層以 --hook-inner 重跑同一支 hook（stdin 直接繼承），內層結束碼不是 0／2（例：set -u 的 unbound、語法錯、
# 指令崩潰；Claude Code 對 rc=1 視為非阻擋錯誤＝放行）時，改成 exit 2 擋下、stderr 印「hook 內部錯誤：<行號>」、寫 HOOKERR 紀錄。
# 測試掛點：OMMD_HOOK_TEST_CRASH=1 時內層必然觸發 unbound（hooks-test 用來斷言 rc=2）。
hook_failclosed() {
  local name=$1 self=$2 ef rc ln
  if [ "${3:-}" = --hook-inner ]; then
    # shellcheck disable=SC2154   # 刻意引用未設定的變數（測試掛點）
    [ -z "${OMMD_HOOK_TEST_CRASH:-}" ] || : "$__ommd_hook_test_unbound"
    return 0
  fi
  ef=$(mktemp 2>/dev/null) || { echo "hook 內部錯誤：mktemp 失敗（$name），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
  /bin/bash "$self" --hook-inner 2>"$ef"; rc=$?
  [ -s "$ef" ] && cat "$ef" >&2
  if [ "$rc" -ne 0 ] && [ "$rc" -ne 2 ]; then
    ln=$(grep -oP -m1 "[^/ ]+: line [0-9]+" "$ef" 2>/dev/null)
    echo "hook 內部錯誤：${ln:-?}（$name rc=$rc），為安全起見擋下；請回報 coordinator 修 hook" >&2
    hook_log "$name" HOOKERR "rc=$rc line=${ln:-?}"
    rm -f "$ef"; exit 2
  fi
  rm -f "$ef"; exit "$rc"
}

# ── 簡單指令（不 fork；結果放全域變數）────────────────────────────────────
# hook_words <k>：第 k 個簡單指令的字 → HW（重導向與其目標已去掉；2>&1、>&- 這類沒有目標）
hook_words() { # 第 k 個簡單指令（0 起算）→ HW（字；重導向與目標已去掉）、HR（重導向：運算子、目標交錯）、HCF（可能含 ommd）、HLIM（輸出接到 head／tail…）
  local l=${HCL[$1+1]} IFS=$'\x1f'
  HCF=${l%%$'\x1e'*}; l=${l#*$'\x1e'}; HLIM=${l%%$'\x1e'*}; l=${l#*$'\x1e'}
  set -f
  # shellcheck disable=SC2206
  HW=(${l%%$'\x1e'*})
  # shellcheck disable=SC2206
  HR=(${l#*$'\x1e'})
  set +f
}
# 包裝指令：後面接另一個指令；值為「需要參數的單字母選項」
declare -A HOOK_WRAP=([env]=uCS [command]="" [exec]=a [nice]=n [ionice]=cnp [stdbuf]=ioe [nohup]="" [setsid]="" [chrt]=p [taskset]=c
  [xargs]=ILnPsdaE [watch]=nd [sudo]=ugCphrtU [doas]=uC [time]=fo [unbuffer]="" [flock]=wE [parallel]=jSn [systemd-run]=pupMEH [coproc]="" [builtin]="" [timeout]=sk)
# hook_head：HW → HH（實際指令在 HW 的索引）、HCHAIN（經過的包裝指令名，前後空白）、
#            HTO（1＝經過 timeout）、HTOBAD（timeout 不合規的原因；時長 >0 且 ≤600 秒、-s 只能 TERM／KILL／INT／HUP、不得 --foreground）
hook_head() {
  local j=0 n=${#HW[@]} w b o a
  HCHAIN=" "; HTO=0; HTOBAD=""
  while [ "$j" -lt "$n" ]; do
    w=${HW[j]}
    if hook_isassign "$w"; then j=$((j + 1)); continue; fi
    case $w in !|if|then|do|else|elif|while|until|\{|\}) j=$((j + 1)); continue ;; esac
    b=${w##*/}
    [[ -n $b && $b != *[!a-z-]* && -v "HOOK_WRAP[$b]" ]] || break
    [ "$b" = command ] && [[ ${HW[j+1]:-} == -[vV] ]] && { HH=$n; return; }   # command -v：查詢，不執行
    HCHAIN+="$b "; a=${HOOK_WRAP[$b]}; j=$((j + 1))
    while [ "$j" -lt "$n" ]; do
      o=${HW[j]}
      if [ "$b" = timeout ]; then
        case $o in
          --foreground) HTOBAD="不得使用 --foreground（子程序不會被 kill）"; j=$((j + 1)); continue ;;
          -s|-k|--signal|--kill-after) [ "$o" = -s ] || [ "$o" = --signal ] && hook_sig "${HW[j+1]:-}"; j=$((j + 2)); continue ;;
          --signal=*) hook_sig "${o#*=}"; j=$((j + 1)); continue ;;
          -s?*) hook_sig "${o#-s}"; j=$((j + 1)); continue ;;
          --kill-after=*|-k?*|-v|--verbose|--preserve-status) j=$((j + 1)); continue ;;
          -*) HTOBAD="不認得的 timeout 選項 $o"; j=$((j + 1)); continue ;;
        esac
        hook_dur "$o" || HTOBAD="時長須 >0 且 ≤600 秒（$o）"; HTO=1; j=$((j + 1)); break
      fi
      if [[ $o == -[A-Za-z] && -n $a && $a == *"${o#-}"* ]]; then j=$((j + 2)); continue; fi
      if [[ $o == -* || $o == '{}' || ( -n $o && $o != *[!0-9]* ) ]] || hook_isassign "$o"; then j=$((j + 1)); continue; fi
      [ "$b" = flock ] && { j=$((j + 1)); b=; continue; }   # flock <鎖檔> <指令>
      break
    done
  done
  HH=$j
}
hook_sig() { case ${1^^} in TERM|KILL|INT|HUP|SIGTERM|SIGKILL|SIGINT|SIGHUP|15|9|2|1) ;; *) HTOBAD="-s 只能 TERM／KILL／INT／HUP（$1）" ;; esac; }
hook_dur() { # 純 bash、不用正規式：>0 且 ≤600 秒
  local v=$1 m=1 ip fp up
  case $v in *s) v=${v%s} ;; *m) v=${v%m}; m=60 ;; *h) v=${v%h}; m=3600 ;; *d) v=${v%d}; m=86400 ;; esac
  [[ -n $v && $v != *[!0-9.]* && $v != *.*.* && $v != . ]] || return 1
  ip=${v%%.*}; ip=${ip:-0}; fp=""; [[ $v == *.* ]] && fp=${v#*.}
  [ ${#ip} -le 6 ] || return 1
  if [[ $fp == *[1-9]* ]]; then up=$(( (10#$ip + 1) * m )); else up=$(( 10#$ip * m )); fi
  [ "$up" -le 600 ] && { [ $((10#$ip)) -gt 0 ] || [[ $fp == *[1-9]* ]]; }
}
# hook_isassign <字>：NAME=… 或 NAME+=…（只用 glob，不用 [[ =~ ]]：bash 每次都重新編譯正規式，大量呼叫很慢）
hook_isassign() {
  [[ $1 == *=* ]] || return 1
  local nm=${1%%=*}; nm=${nm%+}
  [[ -n $nm && $nm != *[!A-Za-z0-9_]* && $nm != [0-9]* ]]
}

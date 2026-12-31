#!/usr/bin/env bash
# Verify the proposed .bash_profile/.bash_login placeholder contents. Usage: chain.sh <base dir outside any git repo>
base=$(mktemp -d "$1/chain-XXXXXX")
H='# ommd sandbox placeholder (safe to delete)'
BP="$H
if [ -r ~/.bash_login ];then . ~/.bash_login;elif [ -r ~/.profile ];then . ~/.profile;fi"
BL="$H
if [ -r ~/.profile ];then . ~/.profile;fi"
for c in none profile login-real login-ph; do
  h="$base/$c"; mkdir -p "$h"; case "$h" in "$base"/*) ;; *) exit 1;; esac
  [ $c = none ] || echo 'echo GOT-PROFILE' > "$h/.profile"
  [ $c = login-real ] && echo 'echo GOT-LOGIN' > "$h/.bash_login"
  [ $c = login-ph ] && printf '%s\n' "$BL" > "$h/.bash_login"
  printf '%s\n' "$BP" > "$h/.bash_profile"
  echo "--- $c"; env -i HOME="$h" PATH=/usr/bin:/bin timeout 10 bash -l -c 'echo END' </dev/null 2>&1
done
printf '%s\n' "$BP" | wc -c

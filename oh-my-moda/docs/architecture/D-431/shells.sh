#!/usr/bin/env bash
# What a concurrently opened user shell does with each placeholder type. Usage: shells.sh <base dir outside any git repo>
base=$(mktemp -d "$1/shells-XXXXXX")
mk() { h="$base/$1"; mkdir -p "$h"; case "$h" in "$base"/*) ;; *) exit 1;; esac; printf 'echo GOT-PROFILE\n' > "$h/.profile"; printf 'echo GOT-BASHRC\n' > "$h/.bashrc"; }
show() { echo "--- $1 : ${*:2}"; env -i HOME="$base/$1" PATH=/usr/bin:/bin TERM=dumb timeout 10 "${@:2}" </dev/null 2>&1 | grep -v -e 'job control' -e 'terminal process group' | head -8; }
for name in .bash_profile .bash_login; do
  mk none$name
  mk empty$name;   : > "$base/empty$name/$name"
  mk comment$name; printf '# ommd sandbox placeholder (safe to delete)\n' > "$base/comment$name/$name"
  mk json$name;    printf '{}\n \n  \n' > "$base/json$name/$name"
  mk dir$name;     mkdir "$base/dir$name/$name"
  mk chain$name;   printf '[ -f ~/.profile ] && . ~/.profile\n' > "$base/chain$name/$name"
  for k in none empty comment json dir chain; do show $k$name bash -l -c 'echo END'; done
done
mk zsh-empty; for f in .zshenv .zprofile .zshrc .zlogin; do : > "$base/zsh-empty/$f"; done; show zsh-empty zsh -l -i -c 'echo END'
mk zsh-comment; for f in .zshenv .zprofile .zshrc .zlogin; do echo '# x' > "$base/zsh-comment/$f"; done; show zsh-comment zsh -l -i -c 'echo END'
mk zsh-json; printf '{}\n \n  \n' > "$base/zsh-json/.zshenv"; show zsh-json zsh -c 'echo END'
mk sh-comment; echo '# x' > "$base/sh-comment/.profile"; show sh-comment dash -l -c 'echo END'

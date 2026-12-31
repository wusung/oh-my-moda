#!/usr/bin/env bash
# 每個案例一個獨立 bwrap：根目錄唯讀，只有 /tmp（tmpfs）可寫，不掛真實家目錄與 repo，斷網
H=/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d388
CC=$(readlink -f /home/ubuntu/.local/share/claude/versions/2.1.358); OM=$(readlink -f /home/ubuntu/.cargo/bin/ommd)
one() { # tool case mode ui rule
  local bin=$CC; [ "$1" = ommd ] && bin=$OM
  timeout 90 bwrap --unshare-all --die-with-parent --clearenv --ro-bind /usr /usr --ro-bind /etc /etc --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 --proc /proc --dev /dev --tmpfs /tmp --ro-bind "$bin" "/tmp/$1-bin" --ro-bind $H/probe-full.py /tmp/probe.py --remount-ro / /usr/bin/python3 -I /tmp/probe.py "/tmp/$1-bin" "$1" "$2" "$3" "$4" "$5" </dev/null > "$H/out/full/$1-$2-$3-$4-$5.json" 2>&1
}
export -f one; export H CC OM
mkdir -p $H/out/full
for t in cc ommd; do
  modes="bypassPermissions auto"; [ $t = ommd ] && modes="bypassPermissions prompts-auto"
  for m in $modes; do for c in 0 1 2 3 4 5 6 7; do for u in p i; do for r in none allow; do echo "$t $c $m $u $r"; done; done; done; done
done | xargs -P 4 -n 5 bash -c 'one "$@"' _

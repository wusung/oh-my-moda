# scripts/tests/gen-transcript.pl <目標 MB> <tail|cross|ok>：hooks-test 的 unexecuted-cmd-guard 效能測試用合成 transcript（每輪：user 文字、assistant tool_use Bash、user tool_result、assistant 文字）
use strict; my ($mb, $mode) = @ARGV; my $target = $mb * 1024 * 1024; my $n = 0; my $pad = "x" x 2000;
sub u { my $t = shift; print qq({"type":"user","message":{"role":"user","content":"$t"}}\n); }
sub tu { my $c = shift; print qq({"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"t","name":"Bash","input":{"command":"$c"}}]}}\n); }
sub tr_ { print qq({"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"t","content":"$pad"}]}}\n); }
sub at { my $t = shift; print qq({"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"$t"}]}}\n); }
my $size = 0;
while ($size < $target) { u("做第 $n 件事"); tu("git -C /tmp/w$n commit -m x"); tr_(); at("已執行 git -C /tmp/w$n commit -m x"); $n++; $size += 2400; }
if ($mode eq "tail") {            # 最後一輪：列出 git commit 但沒執行 → 應擋
  u("最後一件"); at("請執行：git -C /tmp/last commit -m y");
} elsif ($mode eq "cross") {      # 最後一輪 user 在截斷點之前；之後很多 tool_result（> 截斷大小），最後列出「上一輪」執行過、本輪沒執行的指令 → 應擋
  u("最後一件（跨截斷）"); for (1 .. 3000) { tu("ls /tmp"); tr_(); }
  at("接著：git -C /tmp/w0 commit -m x");
} elsif ($mode eq "ok") {         # 最後一輪有執行 → 放行
  u("最後一件"); tu("git -C /tmp/last commit -m y"); tr_(); at("已執行 git -C /tmp/last commit -m y");
}

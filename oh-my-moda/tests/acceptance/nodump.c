#define _GNU_SOURCE
#include <stdarg.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <unistd.h>
int prctl(int op, ...){ va_list v; va_start(v,op); unsigned long a=va_arg(v,unsigned long),b=va_arg(v,unsigned long),c=va_arg(v,unsigned long),d=va_arg(v,unsigned long); va_end(v); if(op==PR_SET_DUMPABLE) return 0; return syscall(SYS_prctl,op,a,b,c,d); }

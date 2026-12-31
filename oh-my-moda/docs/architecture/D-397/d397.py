import sys; sys.path.insert(0,'/tmp/probe'); from lib import *
import re,glob
K={'skipDangerousModePermissionPrompt':True}
def footer(c): return [l.strip()[:110] for l in c.screen() if ' on (' in l or 'shortcuts' in l or 'mode' in l.lower() or 'shift+tab' in l]
def probe(tag,bgargs,attargs=(),user=None):
    c=Case(tag,git=False,user=dict({'skipDangerousModePermissionPrompt':True,'skipAutoPermissionPrompt':True},**(user or {})))
    rc,o,e=c.run(['--bg',*bgargs,'hi'],timeout=60); m=re.search(r'\b([0-9a-f]{8})\b',o)
    if not m: print(tag,'bg 失敗',rc,o,e); return
    i=m.group(1); time.sleep(6); c.start(['attach',i,*attargs]); f=footer(c)
    out=c.w+'/att.txt'; c.type(f'DOWRITE:{out}',wait=6); asked=any('Do you want' in l for l in c.screen())
    print(f'{tag:14} bg={bgargs} attach_extra={list(attargs)} footer={f} 寫檔詢問={asked} 已寫={os.path.exists(out)}',flush=True)
    if asked: c.key('Escape')
    return c,i
for tag,a in (('default',[]),('acceptEdits',['--permission-mode','acceptEdits']),('plan',['--permission-mode','plan']),('dontAsk',['--permission-mode','dontAsk']),('bypass',['--dangerously-skip-permissions']),('manual',['--permission-mode','manual'])):
    r=probe(tag,a)
    if r: r[0].kill()
print('=== 切換模式後 detach 再 attach')
c,i=probe('switch',[])
c.key('BTab'); print('切換後:',footer(c)); c.key('C-z',wait=4); print('detach:',short(c,3)); c.kill(); c.start(['attach',i]); print('再 attach:',footer(c)); c.kill()
print('=== stop 後 respawn／attach 喚醒')
for tag,act in (('respawn','respawn'),('wake','attach')):
    c,i=probe(tag,['--permission-mode','acceptEdits']); c.kill(); c.run(['stop',i]); time.sleep(3)
    if act=='respawn': print(c.run(['respawn',i])); time.sleep(5)
    c.start(['attach',i],wait=8); print(tag,'之後 footer=',footer(c)); c.kill()
print('=== attach 目錄的 defaultMode 不影響')
r=probe('udefault',['--permission-mode','plan'],user={'permissions':{'defaultMode':'acceptEdits'}}); r and r[0].kill()
print('=== attach 帶旗標')
r=probe('attflag',[],('--permission-mode','acceptEdits')); 
if r: print('   screen',short(r[0],6)); r[0].kill()
os._exit(0)

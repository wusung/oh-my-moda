import sys; sys.path.insert(0,'/tmp/probe'); from lib import *
D=['--dangerously-skip-permissions']; M=['--permission-mode','bypassPermissions']; A=['--allow-dangerously-skip-permissions']
K={'skipDangerousModePermissionPrompt':True}
print('=== 全文');c=Case('text');c.start(D);print('\n'.join(c.screen()));c.key('Enter');print('Enter(預設):',short(c,3),'| settings',c.settings());c.kill()
for tag,keys in (('esc',['Escape']),('ctrlc',['C-c']),('ctrlc2',['C-c','C-c']),('num1',['1']),('num2',['2']),('down-enter',['Down','Enter'])):
    c=Case(tag);c.start(D)
    for k in keys: c.key(k,wait=1)
    time.sleep(3);print(f'key {tag}:',short(c,4),'| settings',c.settings())
    if tag=='down-enter':
        c.kill();c.start(D);print('  接受後再啟動:',short(c,3))
    c.kill()
print('=== 觸發方式')
for tag,args,kw in (('flag-mode',M,{}),('flag-allow',A,{}),('user-default',[],{'user':{'permissions':{'defaultMode':'bypassPermissions'}}}),('proj-default',[],{'project':{'permissions':{'defaultMode':'bypassPermissions'}}}),('local-default',[],{'local':{'permissions':{'defaultMode':'bypassPermissions'}}}),('disabled',D,{'user':{'permissions':{'disableBypassPermissionsMode':'disable'}}})):
    c=Case(tag,**kw);c.start(args);s=c.screen();print(tag,'dialog=',any('Bypass Permissions mode' in l for l in s),'|',short(c,3));c.kill()
print('=== 各層同意鍵')
for tag,kw,extra in (('k-user',{'user':K},[]),('k-project',{'project':K},[]),('k-local',{'local':K},[]),('k-settingsflag',{},['--settings',json.dumps(K)]),('k-legacy',{'legacy':True},[]),('k-user-srcproj',{'user':K},['--setting-sources','project,local']),('k-user-false',{'user':{'skipDangerousModePermissionPrompt':False}},[])):
    c=Case(tag,**kw);c.start(D+extra);s=c.screen();print(tag,'dialog=',any('Yes, I accept' in l for l in s),'|',short(c,2),'| user settings after',c.settings());c.kill()
print('=== 信任框順序')
c=Case('trust',trusted=False);c.start(D);print('第一框:',short(c,10));c.key('Down',wait=1) if any('❯' in l and 'No' in l for l in c.screen()) else None;c.key('Enter');print('第二框:',short(c,10));c.kill()
c=Case('trust-no',trusted=False);c.start(D);c.key('Escape');print('信任框 Esc:',short(c,4));c.kill()
print('=== 非 TTY')
c=Case('p');print('-p',c.run(['-p','hi',*D]),'settings',c.settings())
c=Case('pipe');print('無 -p、stdin/stdout 為管線',c.run(D,stdin='hi\n'),'settings',c.settings())
c=Case('p-write');r=c.run(['-p',f'DOWRITE:{c.w}/o.txt',*D]);print('-p 寫入',r[0],os.path.exists(c.w+'/o.txt'))
print('=== --bg')
def bg(c,args):
    rc,o,e=c.run(['--bg',*args,f'DOWRITE:{c.w}/bg.txt'],timeout=60); time.sleep(6)
    print(c.tag,'--bg',args,'rc=',rc,'out=',o.strip()[:300].replace('\n',' ¦ '),'err=',e.strip()[:400].replace('\n',' ¦ '),'| wrote=',os.path.exists(c.w+'/bg.txt'))
    import re; m=re.search(r'\b([0-9a-f]{8})\b',o); return m.group(1) if m else None
for tag,kw,args in (('bg-none-D',{},D),('bg-none-M',{},M),('bg-none-A',{},A),('bg-user',{'user':K},D),('bg-local',{'local':K},D),('bg-local-A',{'local':K},A),('bg-project',{'project':K},D),('bg-userdefault',{'user':{'permissions':{'defaultMode':'bypassPermissions'}}},[])):
    c=Case(tag,**kw);i=bg(c,args)
    if i:
        c.start(['attach',i]);print('   attach:',short(c,6));c.kill();c.run(['stop',i])
c=Case('bg-settings');bg(c,['--settings',json.dumps(K),*D])
print('=== respawn')
c=Case('respawn',user=K);i=bg(c,D)
if i:
    print('stop',c.run(['stop',i])[0]); os.remove(c.h+'/.claude/settings.json')
    print('撤回同意後 respawn',c.run(['respawn',i])); time.sleep(5)
    c.start(['attach',i]);print('  attach:',short(c,8));c.type(f'DOWRITE:{c.w}/r.txt',wait=5);print('  寫入:',os.path.exists(c.w+'/r.txt'),short(c,6));c.kill()
os._exit(0)

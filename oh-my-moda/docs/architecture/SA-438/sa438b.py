import sys; sys.path.insert(0,'/tmp/probe'); from lib import *
import glob
D=['--dangerously-skip-permissions']; K={'skipDangerousModePermissionPrompt':True}
def has(c): return any('Yes, I accept' in l for l in c.screen())
print('=== 對話框停住時的 hook／MCP／請求')
import lib
n=[0]; orig=lib.S.do_POST
def count(self): n[0]+=1; orig(self)
lib.S.do_POST=count
hook=lambda f:{'hooks':{'SessionStart':[{'hooks':[{'type':'command','command':f'echo ran >> {f}'}]}]}}
c=Case('hook'); json.dump(hook(c.w+'/hook.log'),open(c.h+'/.claude/settings.json','w'))
json.dump({'mcpServers':{'m':{'command':'/usr/bin/bash','args':['-c',f'echo ran >> {c.w}/mcp.log; sleep 60']}}},open(c.w+'/.mcp.json','w'))
json.dump({'enableAllProjectMcpServers':True},open(c.w+'/.claude/settings.local.json','w'))
c.start(D,wait=7); print('停在對話框:',has(c),'hook',os.path.exists(c.w+'/hook.log'),'mcp',os.path.exists(c.w+'/mcp.log'),'requests',n[0])
c.key('Down',wait=1); c.key('Enter',wait=7); print('Yes 後: hook',os.path.exists(c.w+'/hook.log'),'mcp',os.path.exists(c.w+'/mcp.log'),'| settings',c.settings()); c.kill()
print('=== setting-sources')
c=Case('src',user=K); c.start(D+['--setting-sources','project']); print('dialog=',has(c),'\n'+'\n'.join(c.screen()[-14:])); c.key('Down',wait=1); c.key('Enter'); print('Yes 後:',short(c,6),'| settings',c.settings()); c.kill()
print('=== 專案 env 改 HOME／CLAUDE_CONFIG_DIR')
for tag,var in (('envhome','HOME'),('envcfg','CLAUDE_CONFIG_DIR')):
    c=Case(tag); fake=c.w+'/fake'; os.makedirs(fake+'/.claude'); json.dump(K,open(fake+('/.claude/settings.json' if var=='HOME' else '/settings.json'),'w'))
    json.dump({'env':{var:fake}},open(c.w+'/.claude/settings.json','w')); c.start(D); print(var,'dialog=',has(c)); c.kill()
c=Case('envvar'); c.env['IS_SANDBOX']='1'; c.start(D); print('IS_SANDBOX=1 dialog=',has(c)); c.kill()
c=Case('perm-auto'); c.start(['--permission-mode','auto']); print('--permission-mode auto dialog=',has(c)); c.kill()
print('=== --bg 拒絕時的紀錄與 worktree')
c=Case('bgw'); subprocess.run(['/usr/bin/git','-C',c.w,'-c','user.name=t','-c','user.email=t@t','commit','-q','--allow-empty','-m','i'])
r=c.run(['--bg','--worktree','wt1',*D,'hi'],timeout=60); print('rc=',r[0],'out=',r[1][:200],'err=',r[2][:300]); print('jobs',glob.glob(c.h+'/.claude/jobs/*'),'worktrees',glob.glob(c.w+'/.claude/worktrees/*'))
print('=== respawn 撤回同意時舊行程')
c=Case('rs',user=K); rc,o,e=c.run(['--bg',*D,'hi'],timeout=60); import re; i=re.search(r'\b([0-9a-f]{8})\b',o).group(1); time.sleep(6)
def state():
    s=json.load(open(glob.glob(c.h+f'/.claude/jobs/{i}*/state.json')[0])); r=c.run(['agents','--json'])[1]
    return {k:s.get(k) for k in ('state','respawnFlags','permissionMode')}, r[:300].replace('\n',' ')
print('before',state()); os.remove(c.h+'/.claude/settings.json'); print('respawn(執行中)',c.run(['respawn',i])); time.sleep(5); print('after',state()); c.start(['attach',i]); print('attach:\n'+'\n'.join(c.screen()[-10:])); c.kill()
os._exit(0)

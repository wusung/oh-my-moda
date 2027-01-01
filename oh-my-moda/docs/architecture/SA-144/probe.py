"""SA-144 待問項與 SA-446（plugin list --json）。全離線，本機 marketplace。"""
import json,os,sys,subprocess,shutil,time
exe=sys.argv[1]
def mk(root,name,plugins,extra={}):
    os.makedirs(root+'/.claude-plugin',exist_ok=True)
    ent=[]
    for n,m in plugins.items():
        os.makedirs(f'{root}/{n}/.claude-plugin',exist_ok=True); os.makedirs(f'{root}/{n}/commands',exist_ok=True)
        open(f'{root}/{n}/commands/{n}c.md','w').write('---\ndescription: c\n---\nhi\n')
        json.dump(dict({'name':n,'version':'1.0.0','description':'d-'+n,'author':{'name':'a'}},**m),open(f'{root}/{n}/.claude-plugin/plugin.json','w'))
        ent.append({'name':n,'source':'./'+n,'description':'d-'+n})
    json.dump(dict({'name':name,'owner':{'name':'o'},'plugins':ent},**extra),open(root+'/.claude-plugin/marketplace.json','w'))
class Env:
    def __init__(s,k,plugins,extra={},plugins2=None):
        s.d='/tmp/c/'+k; s.h=s.d+'/h'; s.w=s.d+'/w'; os.makedirs(s.h); os.makedirs(s.w); s.m=s.d+'/mk'; mk(s.m,'mk',plugins,extra)
        s.run('plugin','marketplace','add',s.m,quiet=True)
        if plugins2 is not None: mk(s.d+'/mk2','mk2',plugins2); s.run('plugin','marketplace','add',s.d+'/mk2',quiet=True)
    def run(s,*a,quiet=False,cut=1400):
        r=subprocess.run([exe,*a],cwd=s.w,env={'HOME':s.h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1'},stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=40)
        if not quiet:
            out=r.stdout.replace(s.d,'$D').strip(); err=r.stderr.replace(s.d,'$D').strip()
            print(f'$ {" ".join(a).replace(s.d,"$D")}  → rc={r.returncode}'+(f'\n   out: {out[:cut]}' if out else '')+(f'\n   err: {err[:cut]}' if err else ''),flush=True)
        return r
    def enabled(s):
        try: return json.load(open(s.h+'/.claude/settings.json')).get('enabledPlugins')
        except Exception: return None
    def inst(s):
        try: return json.load(open(s.h+'/.claude/plugins/installed_plugins.json'))
        except Exception as e: return str(e)
def H(t): print('\n##### '+t,flush=True)
BASE={'p':{'optionalDependencies':['q','r']},'q':{},'r':{}}
H('A 安裝與 list（SA-446 欄位）'); e=Env('a',BASE); e.run('plugin','install','p@mk'); e.run('plugin','list'); e.run('plugin','list','--json',cut=3000); e.run('plugin','list','--json','--available',cut=1500); os.makedirs(e.h+'/.claude/plugins/data/q-mk',exist_ok=True); open(e.h+'/.claude/plugins/data/q-mk/f','w').write('x'*100); e.run('plugin','list','--json','--data-size',cut=2500)
print('installed_plugins.json=',json.dumps(e.inst())[:1500].replace(e.d,'$D'))
H('B 停用相依／主外掛停用時的 prune'); e.run('plugin','disable','p@mk'); e.run('plugin','prune','--dry-run'); e.run('plugin','enable','p@mk'); e.run('plugin','disable','q@mk'); e.run('plugin','prune','--dry-run'); e.run('plugin','list')
H('C 解除主外掛後 prune'); e.run('plugin','uninstall','p@mk'); e.run('plugin','list','--json',cut=1500); e.run('plugin','prune','--dry-run'); e.run('plugin','prune'); print('   data/q-mk 存在=',os.path.exists(e.h+'/.claude/plugins/data/q-mk'))
# TTY 確認提示
def tm(*a): return subprocess.run(['tmux','-S',e.d+'/tm',*a],capture_output=True,text=True).stdout
tm('new-session','-d','-x','150','-y','40','-c',e.w,f'env -i HOME={e.h} PATH=/usr/bin:/bin TERM=xterm-256color CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 {exe} plugin prune; echo rc=$?; sleep 30'); time.sleep(4); print('TTY prune 畫面:',[l.rstrip() for l in tm('capture-pane','-p').splitlines() if l.strip()]); tm('send-keys','-l','y'); tm('send-keys','Enter'); time.sleep(4); print('答 y 後:',[l.rstrip() for l in tm('capture-pane','-p').splitlines() if l.strip()]); tm('kill-server')
print('   data/q-mk 存在=',os.path.exists(e.h+'/.claude/plugins/data/q-mk'),' enabled=',e.enabled())
H('D update／重裝是否帶入新相依'); e=Env('d',{'p':{'optionalDependencies':['q']},'q':{},'n':{}}); e.run('plugin','install','p@mk')
pj=e.m+'/p/.claude-plugin/plugin.json'; j=json.load(open(pj)); j.update(version='2.0.0',optionalDependencies=['q','n']); json.dump(j,open(pj,'w'))
e.run('plugin','marketplace','update','mk'); e.run('plugin','update','p@mk'); e.run('plugin','list'); e.run('plugin','install','p@mk'); e.run('plugin','list')
H('D2 被解除的相依，重裝主外掛是否帶回'); e.run('plugin','uninstall','q@mk'); e.run('plugin','install','p@mk'); e.run('plugin','list')
H('E validate 與非字串元素')
for k,v in (('str','q'),('mixed',[1,{'x':1},'q',None]),('obj',[{'name':'q'},{'name':'r','version':'^1'}]),('badname',['Bad Name!','']),('num',5)):
    e=Env('e'+k,{'p':{'optionalDependencies':v},'q':{},'r':{}}); print('--',k,json.dumps(v)); e.run('plugin','validate',e.m+'/p',cut=700); e.run('plugin','install','p@mk',cut=500); print('   enabled=',e.enabled())
H('F 相依 defaultEnabled:false'); e=Env('f',{'p':{'optionalDependencies':['s']},'s':{'defaultEnabled':False},'t':{'dependencies':['s']}}); e.run('plugin','install','p@mk'); print('   enabled=',e.enabled()); e.run('plugin','list')
e.run('plugin','uninstall','p@mk'); e.run('plugin','uninstall','s@mk'); e.run('plugin','install','t@mk'); print('   必要相依 enabled=',e.enabled())
H('G 跨 marketplace 與同名異來源')
for k,extra in (('noallow',{}),('allow',{'allowCrossMarketplaceDependenciesOn':['mk2']})):
    e=Env('g'+k,{'p':{'optionalDependencies':['q@mk2']},'q':{}},extra,plugins2={'q':{}}); print('--',k); e.run('plugin','install','p@mk'); print('   enabled=',e.enabled()); e.run('plugin','install','p@mk','--json')
e=Env('gsame',{'p':{'optionalDependencies':['q']},'q':{}},plugins2={'q':{}}); e.run('plugin','install','q@mk2'); e.run('plugin','install','p@mk'); print('   enabled=',e.enabled())
H('H --json 下 left out 位置'); e=Env('h',{'p':{'optionalDependencies':['missing']},'q':{}}); e.run('plugin','install','p@mk','--json'); e2=Env('h2',{'p':{'optionalDependencies':['missing']}}); e2.run('plugin','install','p@mk')
H('I --plugin-dir 是否安裝相依'); e=Env('i',BASE); e.run('--plugin-dir',e.m+'/p','plugin','list','--json'); print('   installed=',json.dumps(e.inst())[:300])
os._exit(0)

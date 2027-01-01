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

import re
def lj(e,*x,env_note=''):
    r=e.run(*x,'plugin','list','--json',*[],quiet=True) if False else e.run('plugin','list','--json',*x,quiet=True)
    try:
        j=json.loads(r.stdout); inst=j if isinstance(j,list) else j['installed']
        out=[{k:v for k,v in i.items() if k not in('installedAt','lastUpdated','summary','displayName','category','defaultEnabled','hasUserConfig')} for i in inst if not i['id'].endswith('@builtin')]
        extra='' if isinstance(j,list) else ' available=%s'%json.dumps(j.get('available'))[:500]
        print(f'$ plugin list --json {" ".join(x)} → rc={r.returncode} 非內建={json.dumps(out).replace(e.d,"$D")}{extra.replace(e.d,"$D")} err={r.stderr.replace(e.d,"$D")[:300]!r}',flush=True)
    except Exception as ex: print(f'$ list --json {x} rc={r.returncode} 非 JSON: {r.stdout[:400]!r} err={r.stderr[:400]!r}',flush=True)
H('無任何外掛'); e=Env('none',{'p':{}}); lj(e); e.run('plugin','list',cut=300)
H('--verbose'); e.run('plugin','list','--json','--verbose',cut=200); e.run('plugin','list','--verbose',cut=200)
H('--available 與停用'); e=Env('av',{'p':{},'z':{}}); e.run('plugin','install','p@mk',quiet=True); e.run('plugin','disable','p@mk',quiet=True); lj(e); lj(e,'--available'); e.run('plugin','list','--available',cut=300)
H('project／local scope'); e=Env('sc',{'p':{},'z':{}}); e.run('plugin','install','p@mk','-s','project'); e.run('plugin','install','z@mk','-s','local'); lj(e)
H('git 來源'); e=Env('git',{'p':{}}); g=e.d+'/repo'; os.makedirs(g+'/.claude-plugin'); json.dump({'name':'gp','version':'1.0.0'},open(g+'/.claude-plugin/plugin.json','w'))
ge={'HOME':e.h,'PATH':'/usr/bin','GIT_AUTHOR_NAME':'p','GIT_AUTHOR_EMAIL':'p@example.invalid','GIT_COMMITTER_NAME':'p','GIT_COMMITTER_EMAIL':'p@example.invalid'}
for a in (['init','-q','-b','main'],['add','-A'],['commit','-qm','c']): subprocess.run(['git','-C',g,*a],env=ge,check=True,capture_output=True)
mj=json.load(open(e.m+'/.claude-plugin/marketplace.json')); mj['plugins'].append({'name':'gp','source':{'source':'url','url':'file://'+g}}); json.dump(mj,open(e.m+'/.claude-plugin/marketplace.json','w')); e.run('plugin','marketplace','update','mk',quiet=True); e.run('plugin','install','gp@mk'); lj(e)
H('skills-dir 與 --plugin-dir'); e=Env('sd',{'p':{}}); d=e.h+'/.claude/skills/sk/.claude-plugin'; os.makedirs(d); json.dump({'name':'sk','version':'2.0.0'},open(d+'/plugin.json','w')); lj(e)
r=e.run('--plugin-dir',e.d+'/nope','plugin','list','--json',quiet=True); print('--plugin-dir 不存在 rc=',r.returncode,[i for i in json.loads(r.stdout) if not i['id'].endswith('@builtin')] if r.stdout.startswith('[') else r.stdout[:200],r.stderr[:200].replace(e.d,'$D'))
H('壞欄位 manifest'); e=Env('bf',{'p':{'keywords':5,'optionalDependencies':'q','nosuch':1}}); e.run('plugin','install','p@mk'); lj(e); e.run('plugin','list',cut=400)
H('安裝後 manifest 壞掉'); e=Env('bm',{'p':{},'z':{}}); e.run('plugin','install','p@mk',quiet=True); e.run('plugin','install','z@mk',quiet=True); open(e.m+'/p/.claude-plugin/plugin.json','w').write('{bad'); lj(e); e.run('plugin','list',cut=600)
H('cache／來源資料夾消失'); shutil.rmtree(e.m+'/z'); shutil.rmtree(e.h+'/.claude/plugins/cache',ignore_errors=True); lj(e)
H('registry 損壞'); e=Env('rg',{'p':{}}); e.run('plugin','install','p@mk',quiet=True); f=e.h+'/.claude/plugins/installed_plugins.json'; open(f,'w').write('{bad'); lj(e); e.run('plugin','list',cut=500); print('   檔案內容事後=',repr(open(f).read()[:80]))
os._exit(0)

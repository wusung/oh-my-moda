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
        r=subprocess.run([exe,*a],cwd=s.w,env={'HOME':s.h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','DISABLE_AUTOUPDATER':'1'},stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=40)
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
H('D update／重裝是否帶入新相依'); e=Env('d',{'p':{'optionalDependencies':['q']},'q':{},'n':{}}); e.run('plugin','install','p@mk')
pj=e.m+'/p/.claude-plugin/plugin.json'; j=json.load(open(pj)); j.update(version='2.0.0',optionalDependencies=['q','n']); json.dump(j,open(pj,'w'))
e.run('plugin','marketplace','update','mk'); e.run('plugin','update','p@mk'); e.run('plugin','list'); e.run('plugin','install','p@mk'); e.run('plugin','list')
H('D2 被解除的相依，重裝主外掛是否帶回'); e.run('plugin','uninstall','q@mk'); e.run('plugin','install','p@mk'); e.run('plugin','list')
H('D3 停用主外掛後 enable 是否補帶'); e=Env('d3',{'p':{'optionalDependencies':['q']},'q':{},'n':{}}); e.run('plugin','install','p@mk'); e.run('plugin','disable','p@mk'); pj=e.m+'/p/.claude-plugin/plugin.json'; j=json.load(open(pj)); j.update(optionalDependencies=['q','n']); json.dump(j,open(pj,'w')); e.run('plugin','enable','p@mk'); e.run('plugin','list',cut=600); print('   enabled=',e.enabled())
os._exit(0)

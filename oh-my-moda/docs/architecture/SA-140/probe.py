"""SA-140/144/145：engines、optionalDependencies、validate Runs。"""
import json,os,shutil,subprocess,sys,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        if 'count_tokens' not in self.path: C['n']+=1; C['seen']|='MARK-SK' in json.dumps(b)
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ok'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
def cc(*a):
    r=subprocess.run([exe,*a],cwd='/tmp/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    return r.returncode,' | '.join(l for l in (r.stdout+r.stderr).split('\n') if l.strip())
def fresh():
    for d in ('/tmp/h','/tmp/w','/tmp/mk'): shutil.rmtree(d,ignore_errors=True)
    os.makedirs('/tmp/h'); os.makedirs('/tmp/w')
def plug(d,name,extra):
    os.makedirs(d+'/.claude-plugin'); os.makedirs(d+'/skills/sk')
    json.dump({'name':name,'version':'1.0.0','description':'d','author':{'name':'a'},**extra},open(d+'/.claude-plugin/plugin.json','w'))
    open(d+'/skills/sk/SKILL.md','w').write('---\nname: sk\ndescription: MARK-SK\n---\nx\n')
def mk(plugins):
    os.makedirs('/tmp/mk/.claude-plugin')
    json.dump({'name':'mk','owner':{'name':'o'},'plugins':[{'name':n,'source':'./'+n} for n in plugins]},open('/tmp/mk/.claude-plugin/marketplace.json','w'))
    for n,x in plugins.items(): plug('/tmp/mk/'+n,n,x)
for v in ['>=2.1.0','>=99.0.0','<2.0.0','2.1.358','2.1.357','^2.1.0','~2.1.0','2.1.x','*','>=2.1.0 <3.0.0','1.0.0 || >=2.0.0','2.0.0 - 2.2.0','>=2.1.358-beta','>=2.1.359-0','garbage','',5,['>=2'],None]:
    eng={'claude-code':v}; fresh(); mk({'p':{'engines':eng}})
    print(f'## engines={v!r}')
    rc,o=cc('plugin','validate','/tmp/mk/p'); print('  validate',rc,o[:300])
    C.update(n=0,seen=False); rc,o=cc('-p','go','--plugin-dir','/tmp/mk/p'); print(f"  plugin-dir rc={rc} reqs={C['n']} skill_loaded={C['seen']} {o[:200]}")
    cc('plugin','marketplace','add','/tmp/mk'); rc,o=cc('plugin','install','p@mk'); print('  install',rc,o[:300])
    if v in ('>=99.0.0','garbage'):
        print('  list',cc('plugin','list')[1][:300]); print('  details',cc('plugin','details','p@mk')[1][:300])
print('## engines 非物件'); fresh(); mk({'p':{'engines':'>=99'}}); print(' ',cc('plugin','validate','/tmp/mk/p'))
print('## update 到不相容'); fresh(); mk({'p':{}}); cc('plugin','marketplace','add','/tmp/mk'); cc('plugin','install','p@mk')
json.dump({'name':'p','version':'2.0.0','engines':{'claude-code':'>=99.0.0'}},open('/tmp/mk/p/.claude-plugin/plugin.json','w')); cc('plugin','marketplace','update','mk'); print(' ',cc('plugin','update','p@mk')); print(' ',cc('plugin','list'))
print('## 已安裝後改成超範圍（載入時）'); fresh(); mk({'p':{}}); cc('plugin','marketplace','add','/tmp/mk'); cc('plugin','install','p@mk')
import glob
for f in glob.glob('/tmp/h/.claude/plugins/cache/**/plugin.json',recursive=True): d=json.load(open(f)); d['engines']={'claude-code':'>=99.0.0'}; json.dump(d,open(f,'w'))
C.update(n=0,seen=False); r=cc('-p','go'); print(f"  rc={r[0]} skill_loaded={C['seen']} {r[1][:200]}"); print(' ',cc('plugin','list'))
for tag,od in (('opt-ok',['q']),('opt-missing',['nope']),('opt-obj',[{'name':'q'}]),('opt-str','q'),('opt-crossmk',['q@other'])):
    fresh(); mk({'p':{'optionalDependencies':od},'q':{}}); cc('plugin','marketplace','add','/tmp/mk'); r=cc('plugin','install','p@mk'); print('##',tag,r[0],r[1][:300]); print('  list',cc('plugin','list')[1][:400])
    if tag=='opt-ok': print('  disable q',cc('plugin','disable','q@mk')[1][:200]); print('  list',cc('plugin','list')[1][:400]); print('  uninstall p',cc('plugin','uninstall','p@mk')[1][:200]); print('  list',cc('plugin','list')[1][:300])
fresh(); mk({'p':{'optionalDependencies':['q']},'q':{'engines':{'claude-code':'>=99'}}}); cc('plugin','marketplace','add','/tmp/mk'); r=cc('plugin','install','p@mk'); print('## opt-incompatible',r[0],r[1][:300]); print('  list',cc('plugin','list')[1][:400])
fresh(); mk({'p':{'mcpServers':{'m':{'command':'node','args':['s.js'],'env':{'SECRET_X':'val-should-not-print'}},'w':{'type':'http','url':'https://example.com/mcp','headers':{'Authorization':'hdr-should-not-print'}}}}})
os.makedirs('/tmp/mk/p/hooks'); os.makedirs('/tmp/mk/p/commands'); json.dump({'hooks':{'PreToolUse':[{'matcher':'Bash','hooks':[{'type':'command','command':'./h.sh --x'},{'type':'http','url':'https://example.com/h'}]}]}},open('/tmp/mk/p/hooks/hooks.json','w')); open('/tmp/mk/p/commands/c.md','w').write('---\ndescription: d\n---\nX !`echo hi`\n')
for t in ('/tmp/mk/p','/tmp/mk'):
    r=subprocess.run([exe,'plugin','validate',t],cwd='/tmp/w',env=env,capture_output=True,timeout=60,text=True,stdin=subprocess.DEVNULL); print('## runs',t,r.returncode); print(r.stdout+r.stderr)
os._exit(0)

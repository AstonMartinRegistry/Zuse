from pathlib import Path
import html,json,re
root=Path(__file__).resolve().parents[1]
q=html.escape
url='https://github.com/dkkgto/Zuse'
title=(root/'art/zuse.svg').read_text()
mods=json.loads((root/'scripts/modules.json').read_text())
instruction=(root/'README.md').read_text().split('```text\n')[1].split('\n```')[0]
out="""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Zuse · Rust performance toolkit</title>
<style>
*{box-sizing:border-box}html{color-scheme:dark;scroll-behavior:smooth}body{background:#111213;color:#e9e9e8;font:16px/1.56 -apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;margin:0}
main{max-width:1190px;margin:auto;padding:0 4vw 70px}header,.links,nav,.row{display:flex;align-items:center;justify-content:space-between;gap:20px}header{height:70px;border-bottom:1px solid #393a3b}header,button,nav,.tag,small,.row{font:12px/1.5 ui-monospace,Menlo,monospace;letter-spacing:1px;text-transform:uppercase}button,summary{cursor:pointer}a{color:inherit;text-decoration:none}a:hover{color:white;text-decoration:underline}header span,small,.tag{color:#afafaf}svg{width:100%;height:auto;display:block}a.button,button{border:1px solid #5a5a5a;padding:9px 15px;background:transparent;color:#eee}button:hover,a.button:hover{background:#e4e4e3;color:#111;text-decoration:none}.row{margin:30px 0 12px}.prompt{font:14px/1.67 ui-monospace,Menlo,monospace;display:block;overflow-wrap:anywhere;border:1px solid #555;padding:18px 20px;background:#191a1b;color:#f4f4f4;border-left:3px solid #eee}h1{font-size:clamp(26px,4.3vw,53px);line-height:1.12;font-weight:550;letter-spacing:-.045em;margin:25px 0 15px}p{color:#bcbdbf;margin:10px 0 18px;max-width:74ch}.grid{display:grid;grid-template-columns:repeat(4,1fr);gap:1px;background:#383838;border:1px solid #383838;margin-top:38px}.grid div{background:#151617;padding:21px 18px}.grid b{display:block;font-size:clamp(24px,3.4vw,38px);letter-spacing:-1px;font-weight:500}nav{margin:45px 0 30px;justify-content:start;flex-wrap:wrap}nav a{border-bottom:1px solid #999;padding:6px 0}section{margin-top:32px;scroll-margin-top:22px}section svg{border:1px solid #434343}details{border-bottom:1px solid #373839}summary{display:grid;grid-template-columns:25% 45% 1fr 20px;align-items:center;min-height:67px;padding:10px}summary:after{content:'+';color:#aaa;font:20px monospace}details[open] summary:after{content:'−'}summary:hover{background:#1d1e1f}summary::-webkit-details-marker{display:none}summary strong{font:600 18px ui-monospace,Menlo,monospace;color:white}summary span{color:#c7c7c6}.content{padding:0 15px 22px 25.8%}.content a{text-decoration:underline;color:#eee}.content p{overflow-wrap:anywhere}footer{margin:50px 0 0;white-space:pre;color:#bbb;font:12px/1.3 monospace}code{color:#fff}::selection{background:#ddd;color:#111}
@media(max-width:730px){.links>a:first-child,summary .tag{display:none}.grid{grid-template-columns:1fr 1fr}.grid div{padding:14px}.grid small{font-size:10px}summary{grid-template-columns:32% 1fr 18px;font-size:14px}summary strong{font-size:15px}.content{padding-left:10px}nav{gap:15px}.prompt{font-size:12px}button{white-space:nowrap;padding:8px 11px}.row{font-size:10px;gap:10px}summary strong{font-size:14px}.row a{letter-spacing:0}header{font-size:10px}main{padding-top:8px}header{height:55px}footer{font-size:8px}}
summary{grid-template-columns:22% 47% 1fr 20px;gap:8px}summary strong{overflow-wrap:anywhere}.measure{padding:10px 0}.measure b{display:block;font-size:21px;letter-spacing:-.03em}.measure span{font-size:14px;display:block}.measure small{display:block;letter-spacing:0;text-transform:none;margin:4px 0;font-size:12px}.content{padding-left:23%}
@media(max-width:730px){summary{grid-template-columns:1fr 20px;padding:14px 6px;gap:0}summary strong{font-size:17px}summary:after{grid-row:1;grid-column:2}.measure{grid-row:2;grid-column:1/3;padding-bottom:0}.content{padding-left:6px}}
summary .measure .guidance{font:600 12px/1.5 ui-monospace,monospace;letter-spacing:.04em;text-transform:uppercase;margin-right:4px;color:#eee}
</style><main><header><div>▨　 ZUSE <span>　/　α.03</span></div><div class="links"><a href="#modules">MODULE_COUNT modules</a><a class="button" href="REPO">GitHub ↗</a></div></header>""".replace('REPO',url).replace('MODULE_COUNT',str(len(mods)))
results={}
for line in (root/'README.md').read_text().splitlines():
 if line.startswith('| [**'):
  key,origin,result,base,use=[v.strip() for v in line.strip('|').split('|')]
  results.setdefault(key.split('**')[1], []).append((re.sub(r'\[([^]]+)\]\([^)]+\)', r'\1', result).replace('**',''),origin,base,use))
assert len(results)==len(mods)
cats=['Build','Algorithms','Crates','Systems']
out+=title+'''<h1>Rust optimizations by workload</h1><p><a href="https://github.com/dkkgto/Zuse/blob/main/docs/ROUTING.md">Intelligent routing ↗</a> · 51 comparisons · 92 measured profiles. Start with a <a href="https://github.com/dkkgto/Zuse/blob/main/docs/USAGE.md#run-the-demo">local demo</a> or scan your project before comparing release builds.</p><p>Research preview. Choose a module based on the work that takes time in your application. Some measurements used previously compiled binaries. See the <a href="https://github.com/dkkgto/Zuse/tree/main/docs/samples/selected-six-7229113#component-measurements">benchmark details</a>. Keep the original whenever safety or edge cases remain unresolved.</p>
<div class="row"><span>One agent instruction</span><button id="copy">Copy ↗</button></div><div class="prompt" id="instruction">'''+q(instruction)+'''</div>
'''
out+='<nav id="modules">'+''.join(f'<a href="#{t.lower()}">{t}</a>' for t in cats)+'</nav>'
def md(text,name):
 a=q(text)
 a=re.sub(r'`([^`]+)`',r'<code>\1</code>',a)
 return re.sub(r'\[([^\]]+)\]\(([^)]+)\)',lambda m:'<a href="'+url+'/blob/main/'+(root/name/m[2]).resolve().relative_to(root).as_posix()+'">'+m[1]+'</a>',a)
for i,cat in enumerate(cats,1):
 slug=cat.lower()
 out+=f'<section id="{slug}">'+(root/f'art/{slug}.svg').read_text()
 for n,key,display,kind,lead,body in mods:
  if n!=i:continue
  measurements='<br><br>'.join(
   f'<b>{q(r)}</b><small>{q(origin)} · Baseline — {q(b)}</small><span><strong class="guidance">When to use it</strong> {q(h)}</span>'
   for r,origin,b,h in results[key])
  out+=f'<details><summary><strong>{key}</strong><div class="measure">{measurements}</div><span class="tag">{kind}</span></summary><div class="content"><strong>{q(display)}</strong><p>{md(lead,key)}</p><p>{md(body,key)}</p><a href="{url}/tree/main/{key}">View {key} on GitHub ↗</a></div></details>'
 out+='</section>'
out+='<footer>'+q((root/'README.md').read_text().split('```text\n')[-1].split('\n```')[0])+'''</footer></main><script>
const btn=document.querySelector('#copy'),promptText=document.querySelector('#instruction');
btn.onclick=async()=>{try{await navigator.clipboard.writeText(promptText.textContent);btn.textContent='Copied ✓'}catch{const r=document.createRange();r.selectNodeContents(promptText);const s=getSelection();s.removeAllRanges();s.addRange(r);btn.textContent='Selected'}setTimeout(()=>btn.textContent='Copy ↗',1800)}
</script></html>'''
print(out)

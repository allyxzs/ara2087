//! Trilingual page for ARA 2087 (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2087 — De-extinction Scenarios Lab</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#2dd4bf55,transparent),radial-gradient(820px 520px at 112% 112%,#a3e63555,transparent),#070b14;color:#f1f5f9}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e2e8f0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#2dd4bf,#a3e635);color:#0b1020}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 4px;line-height:1.05}.sub{color:#cbd5e1;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:1.2fr 1fr;gap:18px;margin-top:22px}@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);min-width:0}
.hero{border-radius:26px 26px 90px 90px;overflow:hidden}.node{cursor:pointer}.node circle{fill:#2dd4bf;stroke:#fff;stroke-width:2}.node text{fill:#f8fafc;font:600 13px system-ui}.node.sel circle{fill:#a3e635}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(135px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:#cbd5e1;font-size:12px;text-transform:uppercase;letter-spacing:.07em}
.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:12px 15px;border-radius:15px;background:rgba(255,255,255,.06);margin-top:9px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#2dd4bf}.bar{height:8px;border-radius:99px;background:rgba(255,255,255,.14);margin-top:8px;overflow:hidden}.bar i{display:block;height:100%;background:linear-gradient(90deg,#2dd4bf,#a3e635)}
textarea{width:100%;min-height:125px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050914;color:#f1f5f9;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#2dd4bf,#a3e635);color:#0b1020;cursor:pointer;margin-top:12px}
.note{color:#aebdd2;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 2087</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card hero"><h2 data-i18n="hero"></h2>
<svg viewBox="0 0 640 430" style="width:100%;height:auto" role="img"><circle cx="540" cy="80" r="42" fill="#2dd4bf" opacity=".8"/><ellipse cx="160" cy="430" rx="330" ry="150" fill="#a3e635" opacity=".28"/><ellipse cx="500" cy="450" rx="340" ry="165" fill="#2dd4bf" opacity=".24"/><g id="nodes"></g></svg>
<p class="note" data-i18n="heroHint"></p></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis">
<div class="kpi"><span data-i18n="k1"></span><b id="k1">–</b></div>
<div class="kpi"><span data-i18n="k2"></span><b id="k2">–</b></div>
<div class="kpi"><span data-i18n="k3"></span><b id="k3">–</b></div>
<div class="kpi"><span data-i18n="k4"></span><b id="k4">–</b></div></div>
<h2 data-i18n="cards"></h2><div id="cards"></div></section></div>
<section class="card" style="margin-top:18px"><h2 data-i18n="tryIt"></h2><p class="note" data-i18n="tryHint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "De-extinction Scenarios Lab", "subtitle": "A revived-species meadow where every candidate is weighed against habitat, ecology, cost and ethics — private and offline.", "hero": "Revived species meadow", "heroHint": "Each marker is a candidate scenario; select one to inspect its verdict.", "indicators": "Lab indicators", "k1": "Scenarios", "k2": "Avg readiness", "k3": "Avg ethics risk", "k4": "Ethics flags", "cards": "Scenario cards", "tryIt": "Test your scenarios", "tryHint": "Paste JSON like the example ({\"scenarios\":[...]}) and analyze locally.", "analyze": "Analyze scenarios", "ok": "Scenarios updated.", "err": "Invalid JSON or scenarios.", "limits": "Honest limits: a local scenario notebook, not a scientific, ecological, legal or ethical approval. It does not replace conservation biologists, animal-welfare review, community consent or regulators.", "score": "readiness", "detail": "ethics risk · verdict"}, "pt": {"title": "Laboratório de Cenários de Desextinção", "subtitle": "Prado de espécies revividas onde cada candidato é pesado contra habitat, ecologia, custo e ética — privado e offline.", "hero": "Prado de espécies revividas", "heroHint": "Cada marcador é um cenário candidato; selecione um para ver seu veredito.", "indicators": "Indicadores do laboratório", "k1": "Cenários", "k2": "Prontidão média", "k3": "Risco ético médio", "k4": "Alertas de ética", "cards": "Cartões de cenários", "tryIt": "Teste seus cenários", "tryHint": "Cole JSON como o exemplo ({\"scenarios\":[...]}) e analise localmente.", "analyze": "Analisar cenários", "ok": "Cenários atualizados.", "err": "JSON ou cenários inválidos.", "limits": "Limites honestos: caderno local de cenários, não é aprovação científica, ecológica, jurídica ou ética. Não substitui biólogos da conservação, revisão de bem-estar animal, consentimento das comunidades nem reguladores.", "score": "prontidão", "detail": "risco ético · veredito"}, "es": {"title": "Laboratorio de Escenarios de Desextinción", "subtitle": "Prado de especies revividas donde cada candidato se pesa contra hábitat, ecología, costo y ética — privado y sin conexión.", "hero": "Prado de especies revividas", "heroHint": "Cada marcador es un escenario candidato; selecciona uno para ver su veredicto.", "indicators": "Indicadores del laboratorio", "k1": "Escenarios", "k2": "Preparación media", "k3": "Riesgo ético medio", "k4": "Alertas de ética", "cards": "Fichas de escenarios", "tryIt": "Prueba tus escenarios", "tryHint": "Pega JSON como el ejemplo ({\"scenarios\":[...]}) y analiza localmente.", "analyze": "Analizar escenarios", "ok": "Escenarios actualizados.", "err": "JSON o escenarios no válidos.", "limits": "Límites honestos: cuaderno local de escenarios, no es una aprobación científica, ecológica, legal ni ética. No sustituye a biólogos de la conservación, revisión de bienestar animal, consentimiento comunitario ni reguladores.", "score": "preparación", "detail": "riesgo ético · veredicto"}};
let lang=localStorage.getItem("ara2087-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const XY=[[90,300],[210,190],[330,310],[450,180],[550,300],[160,110],[500,95],[300,90]];
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 ["k1","k2","k3","k4"].forEach(k=>document.getElementById(k).textContent=data[k]);
 document.getElementById("nodes").innerHTML=data.items.map((p,i)=>{const xy=XY[i%XY.length];
  return '<g class="node'+(i===sel?" sel":"")+'" data-i="'+i+'"><line x1="'+xy[0]+'" y1="60" x2="'+xy[0]+'" y2="'+xy[1]+'" stroke="rgba(255,255,255,.25)"/><circle cx="'+xy[0]+'" cy="'+xy[1]+'" r="13"/><text x="'+(xy[0]+18)+'" y="'+(xy[1]+4)+'">'+esc(p.name)+'</text></g>';}).join("");
 document.getElementById("cards").innerHTML=data.items.map((p,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><div style="flex:1;min-width:180px"><strong>'+esc(p.name)+'</strong><div class="note" style="margin:3px 0">'+esc(p.meta)+' · '+t.detail+': '+esc(p.detail)+'</div><div class="bar"><i style="width:'+Math.max(0,Math.min(100,p.score))+'%"></i></div></div><b>'+p.score+' '+t.score+'</b></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara2087-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/scenarios",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"scenarios": [{"name": "Woolly mammoth proxy", "genome": 82, "habitat": 55, "ecology": 78, "surrogate": 64, "ethics_risk": 68, "cost_musd": 420, "years": 18}]},null,2);
apply();
</script></body></html>
"##;

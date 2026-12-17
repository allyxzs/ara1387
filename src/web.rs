//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1387 — Historic Cities Archive</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#2fbf7133,transparent),radial-gradient(800px 500px at 110% 110%,#b08d5733,transparent),#07130c;color:#eafff2}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#eafff2;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#2fbf71,#b08d57);color:#101418}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a9cbb4;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.fichas{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:16px}.ficha{position:relative;border-radius:6px 22px 22px 22px;padding:34px 18px 18px;background:linear-gradient(160deg,rgba(255,255,255,.13),rgba(255,255,255,.04));border:1px solid rgba(255,255,255,.2)}.ficha::before{content:'';position:absolute;top:0;left:0;width:46%;height:22px;border-radius:6px 14px 0 0;background:linear-gradient(90deg,#2fbf71,#b08d57)}.ficha b{font-size:42px;display:block}.ficha small{color:#a9cbb4}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#2fbf71}.row .bar{flex:1 1 160px;height:10px;border-radius:99px;background:rgba(255,255,255,.15);align-self:center;overflow:hidden}.row .bar i{display:block;height:100%;background:linear-gradient(90deg,#2fbf71,#b08d57)}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#eafff2;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#2fbf71,#b08d57);color:#101418;cursor:pointer;margin-top:12px}
.note{color:#a9cbb4;font-size:14px;line-height:1.55;margin-top:16px}ul{line-height:1.7}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1387</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div>
<h3 id="selname">–</h3><ul id="actions"></ul></section>
<section class="card"><h2 data-i18n="ranking"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Historic Cities Archive", "subtitle": "A heritage filing cabinet in green and bronze: preservation risk per record, with a safeguarding checklist — private and offline.", "hero": "Filing cards", "ranking": "Records by preservation risk", "try": "Assess your records", "tryhint": "Paste JSON like the example ({\"records\":[...]}) and assess locally.", "run": "Assess", "score": "risk", "ok": "Archive updated.", "err": "Invalid JSON or records.", "urgent": "urgent", "watch": "watch", "stable": "stable", "digitize": "Digitize at archival quality", "make_copies": "Make at least two extra copies", "complete_metadata": "Complete the metadata sheet", "climate_storage": "Move to climate-controlled storage", "catalog_review": "Schedule the next catalog review", "restore": "Request conservation assessment", "limits": "Honest limits: a local organizing aid based on data you provide. It does not replace archivists, conservators or official heritage bodies, and it does not digitize or store the records themselves."}, "pt": {"title": "Arquivo de Cidades Históricas", "subtitle": "Um fichário de tombamento em verde e bronze: risco de preservação por registro, com lista de salvaguarda — privado e offline.", "hero": "Fichas de tombamento", "ranking": "Registros por risco de preservação", "try": "Avalie seus registros", "tryhint": "Cole JSON como o exemplo ({\"records\":[...]}) e avalie localmente.", "run": "Avaliar", "score": "risco", "ok": "Arquivo atualizado.", "err": "JSON ou registros inválidos.", "urgent": "urgente", "watch": "atenção", "stable": "estável", "digitize": "Digitalizar em qualidade arquivística", "make_copies": "Fazer ao menos duas cópias extras", "complete_metadata": "Completar a ficha de metadados", "climate_storage": "Mover para reserva climatizada", "catalog_review": "Agendar a próxima revisão do catálogo", "restore": "Solicitar avaliação de conservação", "limits": "Limites honestos: ajuda local de organização a partir dos dados que você fornece. Não substitui arquivistas, conservadores nem órgãos oficiais de patrimônio, e não digitaliza nem guarda os registros em si."}, "es": {"title": "Archivo de Ciudades Históricas", "subtitle": "Un fichero de catalogación en verde y bronce: riesgo de preservación por registro, con lista de salvaguarda — privado y sin conexión.", "hero": "Fichas de catalogación", "ranking": "Registros por riesgo de preservación", "try": "Evalúa tus registros", "tryhint": "Pega JSON como el ejemplo ({\"records\":[...]}) y evalúa localmente.", "run": "Evaluar", "score": "riesgo", "ok": "Archivo actualizado.", "err": "JSON o registros no válidos.", "urgent": "urgente", "watch": "atención", "stable": "estable", "digitize": "Digitalizar en calidad archivística", "make_copies": "Hacer al menos dos copias extra", "complete_metadata": "Completar la ficha de metadatos", "climate_storage": "Mover a reserva climatizada", "catalog_review": "Programar la próxima revisión del catálogo", "restore": "Solicitar evaluación de conservación", "limits": "Límites honestos: ayuda local de organización a partir de los datos que aportas. No sustituye a archiveros, conservadores ni organismos oficiales de patrimonio, y no digitaliza ni guarda los registros en sí."}};
let lang=localStorage.getItem("ara1387-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById('hero').innerHTML='<div class="fichas">'+data.items.slice(0,4).map(r=>'<div class="ficha"><strong>'+r.name+'</strong><b>'+r.score.toFixed(1)+'</b><small>'+t.score+' · '+t[r.level]+'<br>'+r.detail+'</small></div>').join('')+'</div>';
 document.getElementById("selname").textContent=data.items[sel].name;
 document.getElementById("actions").innerHTML=data.items[sel].actions.map(x=>"<li>"+t[x]+"</li>").join("");
 document.getElementById("rows").innerHTML=data.items.map((r,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+r.name+'</strong><span class="bar"><i style="width:'+Math.min(100,r.score)+'%"></i></span><span>'+t.score+' '+r.score.toFixed(1)+' · '+t[r.level]+' · '+r.detail+'</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1387-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/archive",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"records": [{"name": "Council minutes 1742", "city": "Ouro Preto", "type": "minutes", "year": 1742, "condition": 38, "copies": 1, "metadata": 55}, {"name": "Harbor customs ledger", "city": "Paraty", "type": "ledger", "year": 1820, "condition": 64, "copies": 2, "metadata": 80}, {"name": "Cathedral baptism book", "city": "Olinda", "type": "register", "year": 1690, "condition": 25, "copies": 0, "metadata": 40}, {"name": "Tram line photographs", "city": "Santos", "type": "photos", "year": 1912, "condition": 82, "copies": 4, "metadata": 92}, {"name": "Market hall blueprints", "city": "Belém", "type": "blueprints", "year": 1901, "condition": 57, "copies": 1, "metadata": 68}]},null,2);
apply();
</script></body></html>
"#;

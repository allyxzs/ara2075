pub const PAGE: &str = r####"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2075 — Augmented Reality World Builder</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#06303d,#0b0f17 60%);color:#f2f5fa}
.wrap{max-width:1060px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{margin:4px 0;font-size:clamp(26px,4vw,42px)}.sub{color:#b9c4d6;max-width:660px}.pill{border:1px solid #22d3ee66;background:#ffffff10;border-radius:999px;padding:7px 13px;color:#a5f3fc}
.langs button{background:#ffffff12;color:#e8eef7;border:1px solid #ffffff2a;border-radius:999px;padding:7px 14px;cursor:pointer}
.langs button.on{background:#22d3ee;color:#04202b;font-weight:700}
.street{position:relative;height:340px;border-radius:24px;overflow:hidden;border:1px solid #22d3ee44;margin:20px 0;background:linear-gradient(#0a1626 55%,#141c2a 55%)}
.bldg{position:absolute;bottom:38%;background:linear-gradient(#16233a,#0e1728);border:1px solid #ffffff22;border-bottom:0}
.win{position:absolute;width:12px;height:15px;background:#ffd67899}
.road{position:absolute;left:0;right:0;bottom:0;height:38%;background:linear-gradient(#1a2436,#0d1420);clip-path:polygon(38% 0,62% 0,100% 100%,0 100%)}
.tag{position:absolute;transform:translate(-50%,-100%);background:#06202bcc;border:1px solid #22d3ee;border-radius:12px;padding:6px 10px;font-size:13px;color:#cffafe;white-space:nowrap;animation:f 3s infinite}
.tag:after{content:"";position:absolute;left:50%;top:100%;width:2px;height:26px;background:#22d3ee}
@keyframes f{50%{margin-top:-8px}}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px}
.card{border:1px solid #ffffff22;border-radius:20px;background:#ffffff0d;padding:18px;backdrop-filter:blur(8px)}.big{font-size:44px;font-weight:800;color:#22d3ee}
label{display:block;color:#b9c4d6;margin:10px 0 5px}input,select{width:100%;padding:10px;border-radius:12px;border:1px solid #ffffff2e;background:#0d1320;color:#fff}
button.go{margin-top:14px;background:linear-gradient(90deg,#22d3ee,#67e8f9);border:0;border-radius:999px;padding:12px 20px;font-weight:800;cursor:pointer;color:#04202b}
li{margin:7px 0}.note{color:#93a3ba;font-size:14px}</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 2075 · 127.0.0.1:20750</span><h1 data-i="title"></h1><p class="sub" data-i="sub"></p></div>
<div class="langs"><button data-l="en">EN</button><button data-l="pt">PT</button><button data-l="es">ES</button></div></header>
<section class="street" id="street"></section>
<div class="grid">
<div class="card"><div data-i="mean"></div><div class="big" id="mean">–</div></div>
<div class="card"><div data-i="layers"></div><div class="big" id="layers">–</div></div>
<div class="card"><div data-i="battery"></div><div class="big" id="battery">–</div></div>
<div class="card"><label data-i="light"></label><input id="light" type="range" min="0" max="100" value="70">
<label data-i="anchorSel"></label><select id="at"><option>plane</option><option>image</option><option>geo</option><option>object</option><option>face</option></select>
<label><input id="consent" type="checkbox" style="width:auto"> <span data-i="consent"></span></label>
<button class="go" id="apply" data-i="apply"></button></div>
<div class="card"><h3 data-i="scenarios"></h3><ul id="scenarios"></ul></div>
<div class="card"><h3 data-i="recs"></h3><ul id="recs"></ul></div>
</div><p class="note" data-i="note"></p></div>
<script id="i18n" type="application/json">{"en": {"title": "Augmented Reality World Builder", "sub": "AR layers, anchors and everyday scenarios — stability, clutter and consent before you build.", "mean": "Mean anchor stability", "layers": "Layers", "battery": "Est. battery (min)", "scenarios": "Scenarios", "recs": "Recommendations", "light": "Light level", "anchorSel": "New anchor type", "consent": "People consent", "apply": "Add anchor and rebuild", "note": "Demo data is fictional and offline. Nothing leaves 127.0.0.1.", "anchors": "anchors", "rec_ask_consent": "Face/body anchor needs explicit consent", "rec_no_persist_people": "Do not persist anchors on people without consent", "rec_improve_anchor": "Improve light/texture or pick a stronger anchor", "rec_enable_occlusion": "Enable occlusion for safety layers", "rec_reduce_clutter": "Too many anchors in one scenario — reduce clutter", "rec_all_clear": "All clear: stable, consented and uncluttered"}, "pt": {"title": "Construtor de Mundos em Realidade Aumentada", "sub": "Camadas de RA, âncoras e cenários do dia a dia — estabilidade, poluição visual e consentimento antes de construir.", "mean": "Estabilidade média das âncoras", "layers": "Camadas", "battery": "Bateria estimada (min)", "scenarios": "Cenários", "recs": "Recomendações", "light": "Nível de luz", "anchorSel": "Tipo da nova âncora", "consent": "Consentimento das pessoas", "apply": "Adicionar âncora e reconstruir", "note": "Dados da demo são fictícios e offline. Nada sai de 127.0.0.1.", "anchors": "âncoras", "rec_ask_consent": "Âncora em rosto/corpo exige consentimento explícito", "rec_no_persist_people": "Não persistir âncoras em pessoas sem consentimento", "rec_improve_anchor": "Melhorar luz/textura ou escolher âncora mais forte", "rec_enable_occlusion": "Ativar oclusão nas camadas de segurança", "rec_reduce_clutter": "Âncoras demais num cenário — reduzir a poluição", "rec_all_clear": "Tudo certo: estável, consentido e limpo"}, "es": {"title": "Constructor de Mundos de Realidad Aumentada", "sub": "Capas de RA, anclas y escenarios cotidianos — estabilidad, saturación y consentimiento antes de construir.", "mean": "Estabilidad media de anclas", "layers": "Capas", "battery": "Batería estimada (min)", "scenarios": "Escenarios", "recs": "Recomendaciones", "light": "Nivel de luz", "anchorSel": "Tipo de la nueva ancla", "consent": "Consentimiento de las personas", "apply": "Añadir ancla y reconstruir", "note": "Los datos demo son ficticios y offline. Nada sale de 127.0.0.1.", "anchors": "anclas", "rec_ask_consent": "El ancla en rostro/cuerpo exige consentimiento explícito", "rec_no_persist_people": "No persistir anclas en personas sin consentimiento", "rec_improve_anchor": "Mejorar luz/textura o elegir un ancla más fuerte", "rec_enable_occlusion": "Activar oclusión en capas de seguridad", "rec_reduce_clutter": "Demasiadas anclas en un escenario — reducir saturación", "rec_all_clear": "Todo bien: estable, consentido y limpio"}}</script>
<script>
const I=JSON.parse(document.getElementById('i18n').textContent);let lang=localStorage.getItem('ara2075-lang')||'en';let last=null;
function t(k){return I[lang][k]||k}
function applyLang(){document.documentElement.lang=lang==='pt'?'pt-BR':lang;document.querySelectorAll('[data-i]').forEach(e=>e.textContent=t(e.dataset.i));
document.querySelectorAll('.langs button').forEach(b=>b.classList.toggle('on',b.dataset.l===lang));if(last)render(last)}
document.querySelectorAll('.langs button').forEach(b=>b.onclick=()=>{lang=b.dataset.l;localStorage.setItem('ara2075-lang',lang);applyLang()});
function streetScene(r){let h='<div class="road"></div>';
 for(let i=0;i<6;i++){const w=13,hgt=34+((i*17)%26);h+=`<div class="bldg" style="left:${2+i*16.5}%;width:${w}%;height:${hgt}%">`+
  Array.from({length:8},(_,k)=>`<span class="win" style="left:${12+(k%3)*30}%;top:${10+Math.floor(k/3)*26}%"></span>`).join('')+'</div>'}
 h+=r.anchors.slice(0,6).map((a,i)=>`<div class="tag" style="left:${12+i*15}%;top:${30+((i*13)%34)}%">${a.layer} · ${a.anchor} · ${a.stability}</div>`).join('');
 street.innerHTML=h}
function render(r){last=r;mean.textContent=r.mean_stability;layers.textContent=r.layers;battery.textContent=r.battery_min;
scenarios.innerHTML=r.scenarios.map(x=>`<li><b>${x.scenario}</b> · ${x.anchors} ${t('anchors')} · ${x.stability}</li>`).join('');
recs.innerHTML=r.recommendations.map(x=>`<li>${t('rec_'+x.code)}${x.target?' — '+x.target:''}</li>`).join('');streetScene(r)}
async function load(){render(await (await fetch('/api/demo')).json())}
apply.onclick=async()=>{const d=await (await fetch('/api/demo')).json();const anchors=d.anchors.slice();
 anchors.push({name:'New anchor',scenario:'Commute',layer:'info',anchor:at.value,light:+light.value,texture:60,occlusion:true,people:at.value==='face',consent:consent.checked,persistent:false});
 render(await (await fetch('/api/build',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({anchors})})).json())};
applyLang();load();
</script></body></html>"####;

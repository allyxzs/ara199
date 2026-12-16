pub const PAGINA: &str = r##"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 199 — Central Suprema de Fundamentos</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(1100px 650px at 50% -15%,#3a2a12,#120d20 55%,#0d0a18);color:#faf3e0;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:28px 20px 48px}
nav{display:flex;gap:8px;flex-wrap:wrap;justify-content:center}.pilula{border:1px solid #5e4a1f;background:rgba(255,255,255,.05);color:#e8d9ae;border-radius:999px;padding:7px 14px;font-size:13px;cursor:pointer}
.pilula.ativa{background:linear-gradient(90deg,#b8860b,#d4a017);color:#1c1405;border-color:#d4a017;font-weight:700}
h1{font-size:clamp(32px,5.5vw,56px);margin:20px 0 4px;text-align:center}
h1 span{background:linear-gradient(90deg,#f5c542,#c084fc);-webkit-background-clip:text;background-clip:text;color:transparent}
.sub{color:#c9b98f;max-width:700px;line-height:1.6;text-align:center;margin:0 auto}
.busca{display:flex;gap:10px;max-width:640px;margin:26px auto 6px}
.busca input{flex:1;background:rgba(255,255,255,.06);border:1px solid #8a6d2f;color:#faf3e0;border-radius:999px;padding:15px 22px;font-size:16px;outline:none}
.busca input:focus{border-color:#f5c542;box-shadow:0 0 0 3px rgba(245,197,66,.25)}
.numeros{display:grid;grid-template-columns:repeat(3,1fr);gap:12px;max-width:720px;margin:18px auto}
.num{background:rgba(255,255,255,.05);border:1px solid rgba(212,160,23,.35);border-radius:18px;padding:14px;text-align:center}
.num b{font-size:34px;display:block;color:#f5c542}.num span{color:#b8a888;font-size:12px;text-transform:uppercase;letter-spacing:.06em}
.grade{display:grid;grid-template-columns:repeat(auto-fill,minmax(255px,1fr));gap:14px;margin-top:22px}
.cartao{background:rgba(255,255,255,.045);border:1px solid rgba(192,132,252,.25);border-radius:20px;padding:18px;backdrop-filter:blur(8px);transition:.2s}
.cartao:hover{border-color:#d4a017;transform:translateY(-2px)}
.cartao .n{font-size:30px;font-weight:800;background:linear-gradient(90deg,#f5c542,#c084fc);-webkit-background-clip:text;background-clip:text;color:transparent}
.cartao h3{margin:4px 0 6px;font-size:17px}
.cartao p{color:#c9b98f;font-size:13.5px;line-height:1.55;margin:0 0 10px}
.tag{display:inline-block;background:rgba(139,92,246,.18);color:#e9d5ff;border-radius:999px;padding:3px 10px;font-size:11.5px}
.porta{color:#8f7f5c;font-size:12px;margin-left:8px}
footer{color:#8f7f5c;font-size:13px;margin-top:30px;line-height:1.6;text-align:center}
</style></head><body><div class="wrap">
<nav id="faixas"></nav>
<h1>Central Suprema de <span>Fundamentos</span></h1>
<p class="sub">O hub da família ARA 1xx: 99 agentes de fundamentos e aprendizado, do 100 Lógica Básica ao 198 Carreira em Tecnologia. Busque por tema, nome ou número.</p>
<div class="busca"><input id="q" type="search" placeholder="Buscar: lógica, saúde, música, 137…" aria-label="Buscar no catálogo"></div>
<div class="numeros">
<div class="num"><b>99</b><span>agentes 100–198</span></div>
<div class="num"><b>8</b><span>faixas temáticas</span></div>
<div class="num"><b id="nMostrando">99</b><span>mostrando agora</span></div>
</div>
<div class="grade" id="grade"></div>
<footer>ARA 199 · família 1xx Fundamentos &amp; Aprendizado · catálogo local e privado, zero dependências. Cada agente roda na sua própria porta (número × 10) e só na sua máquina.</footer>
</div>
<script>
const $=id=>document.getElementById(id);
let catalogo=[],faixaAtiva='';
function mostra(lista){
  $('nMostrando').textContent=lista.length;
  $('grade').innerHTML=lista.map(a=>'<article class="cartao"><div class="n">'+a.numero+'</div><h3>'+a.nome+'</h3><p>'+a.slogan+'</p><span class="tag">'+a.faixa+'</span><span class="porta">127.0.0.1:'+a.porta+'</span></article>').join('')
    || '<p style="color:#c9b98f">Nenhum agente com esse termo. Tente “estudo”, “saúde” ou um número.</p>';
}
async function busca(){
  const termo=$('q').value.trim();
  const r=await fetch('/api/buscar',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({termo:faixaAtiva||termo})});
  const d=await r.json();
  mostra(d.resultados);
}
fetch('/api/demo').then(r=>r.json()).then(d=>{
  catalogo=d.catalogo;
  $('faixas').innerHTML='<span class="pilula ativa" data-f="">Todos · 99</span>'+d.faixas.map(f=>'<span class="pilula" data-f="'+f.faixa+'">'+f.faixa+' · '+f.quantidade+'</span>').join('')+'<span class="pilula">127.0.0.1:1990 · local</span>';
  document.querySelectorAll('#faixas .pilula[data-f]').forEach(p=>p.onclick=()=>{
    document.querySelectorAll('#faixas .pilula').forEach(x=>x.classList.remove('ativa'));
    p.classList.add('ativa');faixaAtiva=p.dataset.f;$('q').value='';busca();
  });
  mostra(catalogo);
});
let timer;$('q').oninput=()=>{faixaAtiva='';clearTimeout(timer);timer=setTimeout(busca,180);};
</script></body></html>
"##;

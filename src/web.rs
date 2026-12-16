//! Servidor web local (só 127.0.0.1) e o laboratório de treino:
//! braço robótico cirúrgico sobre manequim, monitor com as curvas de
//! erro e controles de escala/filtro/latência. Sem CDN, 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json::{escapar, resultado_json};
use crate::precisao::{resultado_demo, simular, Parametros};

pub const PORTA_PADRAO: u16 = 9590;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 959 · Cirurgia Robótica — laboratório em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    println!("Simulação de pesquisa/treino: não opera ninguém.");
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (
        status,
        JSON,
        format!("{{\"erro\":\"{}\"}}", escapar(msg)),
    )
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"status\":\"ok\",\"agente\":\"ara959\",\"nome\":\"Cirurgia Robótica\",\
             \"porta\":9590,\"simulacao\":true}"
                .to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, resultado_json(&resultado_demo())),
        ("POST", "/api/simular") => match Parametros::de_json(corpo)
            .and_then(|p| simular(&p))
        {
            Ok(r) => ("200 OK", JSON, resultado_json(&r)),
            Err(msg) => erro("400 Bad Request", &msg),
        },
        _ => {
            let conhecidas = ["/", "/api/health", "/api/demo", "/api/simular"];
            if conhecidas.contains(&rota) {
                erro("405 Method Not Allowed", "método não aceito nesta rota")
            } else {
                erro("404 Not Found", "rota não existe neste laboratório")
            }
        }
    }
}

pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 959 — Cirurgia Robótica (simulação de treino)</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#123c3a;background:#d7e6e2}
  .lab{max-width:1020px;margin:0 auto;padding:22px 18px 34px}
  header{text-align:center}
  header h1{margin:0;font-size:30px;letter-spacing:2px;text-transform:uppercase}
  header p{margin:6px 0 0;font-style:italic;color:#3d6b66}
  .aviso{font-family:ui-monospace,Menlo,monospace;font-size:12.5px;background:#fff3cf;
    border:2px dashed #a8842c;border-radius:4px;padding:9px 12px;margin:16px 0;text-align:center;color:#5a4510}
  .palco{display:grid;grid-template-columns:1fr 290px;gap:20px;align-items:start}
  @media(max-width:820px){.palco{grid-template-columns:1fr}}
  .sala{background:#e8f0ee;border:6px solid #9db8b2;border-radius:6px;box-shadow:0 16px 34px rgba(18,60,58,.3)}
  .sala svg{display:block;width:100%;height:auto}
  .painel{background:#f4f8f7;border:1px solid #9db8b2;border-radius:6px;padding:16px 18px;
    box-shadow:0 10px 22px rgba(18,60,58,.25)}
  .painel h2{margin:0 0 10px;font-size:15px;letter-spacing:2px;text-transform:uppercase;color:#14707a}
  .painel label{display:block;font-size:12.5px;letter-spacing:1px;text-transform:uppercase;color:#3d6b66;margin-top:12px}
  .painel input[type=range]{width:100%;accent-color:#14707a}
  .painel output{font-family:ui-monospace,monospace;font-size:13px}
  button{margin-top:16px;width:100%;background:#14707a;color:#eef7f6;border:2px solid #0d4d54;
    border-radius:6px;font-family:Georgia,serif;font-size:16px;letter-spacing:1px;padding:10px;cursor:pointer}
  button:hover{background:#1a8694}
  .placar{font-family:ui-monospace,monospace;font-size:13px;margin-top:14px;line-height:1.65}
  .veredito{margin-top:10px;padding:9px;border-radius:4px;font-size:14px;background:#dcebe8;border:1px solid #14707a}
  .erro{color:#c0392b;font-family:ui-monospace,monospace;font-size:13px;margin-top:8px}
  footer{margin-top:24px;text-align:center;color:#3d6b66;font-style:italic;font-size:13px}
</style>
</head>
<body>
<div class="lab">
  <header>
    <h1>Laboratório · ARA 959</h1>
    <p>Cirurgia Robótica — pesquisa em precisão cirúrgica assistida por robôs, em simulação rotulada.</p>
  </header>
  <div class="aviso">SIMULAÇÃO de pesquisa/treino: braço fictício sobre manequim de treino.
  Não opera ninguém, não diagnostica, não prescreve e não substitui equipe cirúrgica nem equipamento real.</div>
  <div class="palco">
    <div class="sala"><svg id="sala" viewBox="0 0 820 560" role="img"
      aria-label="Braço robótico cirúrgico de laboratório sobre manequim de treino, com monitor de erro"></svg></div>
    <aside class="painel">
      <h2>Console de treino</h2>
      <label>Escala de movimento <output id="o-esc">3:1</output></label>
      <input id="esc" type="range" min="1" max="8" step="0.5" value="3">
      <label>Filtro de tremor <output id="o-fil">8 Hz</output></label>
      <input id="fil" type="range" min="1" max="20" step="0.5" value="8">
      <label>Latência <output id="o-lat">10 ms</output></label>
      <input id="lat" type="range" min="0" max="250" step="2" value="10">
      <label>Tremor da mão <output id="o-tre">0,35 mm</output></label>
      <input id="tre" type="range" min="0" max="1" step="0.05" value="0.35">
      <button id="simular" type="button">Simular no manequim</button>
      <div class="placar" id="placar"></div>
      <div class="veredito" id="veredito"></div>
      <div class="erro" id="erro"></div>
    </aside>
  </div>
  <footer>Modelo local e privado em 127.0.0.1:9590 · sem rede, sem telemetria, sem paciente.</footer>
</div>
<script>
var svg=document.getElementById("sala");
function el(nome,attrs){var e=document.createElementNS("http://www.w3.org/2000/svg",nome);
  for(var k in attrs)e.setAttribute(k,attrs[k]);return e}
function texto(x,y,conteudo,tam,cor,fonte){
  var t=el("text",{x:x,y:y,"font-size":tam,fill:cor,"font-family":fonte||"monospace"});
  t.textContent=conteudo;svg.appendChild(t);return t}
var anim=null;
function mostrar(r){
  svg.innerHTML="";
  svg.appendChild(el("rect",{width:820,height:560,fill:"#e8f0ee"}));
  svg.appendChild(el("rect",{y:430,width:820,height:130,fill:"#cfe0dc"}));
  for(var tx=0;tx<820;tx+=82)
    svg.appendChild(el("line",{x1:tx,y1:430,x2:tx,y2:560,stroke:"#b4ccc6","stroke-width":2}));
  // Luminária cirúrgica.
  svg.appendChild(el("line",{x1:410,y1:0,x2:410,y2:64,stroke:"#7d9a94","stroke-width":8}));
  svg.appendChild(el("ellipse",{cx:410,cy:82,rx:96,ry:26,fill:"#f4f8f7",stroke:"#7d9a94","stroke-width":4}));
  [-56,-20,20,56].forEach(function(dx){
    svg.appendChild(el("circle",{cx:410+dx,cy:86,r:11,fill:"#ffe9a8",stroke:"#d9b84a","stroke-width":2}));
  });
  svg.appendChild(el("polygon",{points:"330,104 490,104 560,360 260,360",fill:"rgba(255,233,168,.28)"}));
  // Mesa e manequim de treino (tronco de silicone com alvo marcado).
  svg.appendChild(el("rect",{x:170,y:392,width:480,height:26,rx:6,fill:"#9db8b2"}));
  svg.appendChild(el("rect",{x:250,y:418,width:26,height:96,fill:"#7d9a94"}));
  svg.appendChild(el("rect",{x:544,y:418,width:26,height:96,fill:"#7d9a94"}));
  svg.appendChild(el("path",{d:"M230 392 q10 -64 90 -72 l180 0 q80 8 90 72 z",
    fill:"#e8c39a",stroke:"#c49a6c","stroke-width":4}));
  svg.appendChild(el("circle",{cx:205,cy:352,r:34,fill:"#e8c39a",stroke:"#c49a6c","stroke-width":4}));
  svg.appendChild(el("circle",{cx:410,cy:352,r:30,fill:"none",stroke:"#c0392b","stroke-width":3,"stroke-dasharray":"6 5"}));
  svg.appendChild(el("circle",{cx:410,cy:352,r:5,fill:"#c0392b"}));
  texto(352,306,"alvo do treino",13,"#8a4a2b","Georgia,serif");
  // Base e braço robótico articulado (anima a ponta sobre o alvo).
  svg.appendChild(el("rect",{x:664,y:330,width:86,height:184,rx:10,fill:"#dcebe8",stroke:"#7d9a94","stroke-width":4}));
  svg.appendChild(el("circle",{cx:707,cy:368,r:17,fill:"#14707a"}));
  texto(668,548,"base do braço",12,"#3d6b66");
  var braco=el("g",{});svg.appendChild(braco);
  // Monitor com as curvas de erro da simulação.
  svg.appendChild(el("rect",{x:36,y:120,width:252,height:168,rx:8,fill:"#123c3a",stroke:"#7d9a94","stroke-width":5}));
  texto(52,146,"erro (mm) × tempo",12,"#a8d8d2");
  var maxE=0.1,maxT=1;
  r.serie.forEach(function(s){maxE=Math.max(maxE,s[1],s[2]);maxT=Math.max(maxT,s[0])});
  function curva(idx,cor){
    var pts=r.serie.map(function(s){
      return (52+(s[0]/maxT)*220)+","+(262-(s[idx]/maxE)*96)}).join(" ");
    svg.appendChild(el("polyline",{points:pts,fill:"none",stroke:cor,"stroke-width":2.4}));
  }
  curva(1,"#e07856");curva(2,"#57c4ad");
  texto(52,282,"sem assistência",11,"#e07856");
  texto(168,282,"com assistência",11,"#57c4ad");
  svg.appendChild(el("line",{x1:162,y1:288,x2:162,y2:392,stroke:"#7d9a94","stroke-width":7}));
  // Ponta do instrumento perseguindo o alvo com tremor residual visível.
  if(anim)cancelAnimationFrame(anim);
  var t0=performance.now();
  var tremorVisual=Math.max(1,r.erro_rms_com_mm*26);
  function passo(agora){
    var t=(agora-t0)/1000;
    var px=410+Math.cos(t*0.94)*30+Math.sin(t*56)*tremorVisual*0.4;
    var py=352+Math.sin(t*0.94)*18+Math.cos(t*56)*tremorVisual*0.3;
    braco.innerHTML=
      '<line x1="707" y1="368" x2="590" y2="196" stroke="#b9d2cc" stroke-width="30" stroke-linecap="round"/>'
      +'<line x1="707" y1="368" x2="590" y2="196" stroke="#7d9a94" stroke-width="30" stroke-linecap="round" stroke-dasharray="4 46"/>'
      +'<circle cx="590" cy="196" r="24" fill="#14707a"/>'
      +'<line x1="590" y1="196" x2="'+px+'" y2="'+(py-58)+'" stroke="#b9d2cc" stroke-width="22" stroke-linecap="round"/>'
      +'<circle cx="'+px+'" cy="'+(py-58)+'" r="15" fill="#14707a"/>'
      +'<line x1="'+px+'" y1="'+(py-58)+'" x2="'+px+'" y2="'+py+'" stroke="#5a6e6a" stroke-width="5"/>'
      +'<path d="M'+(px-7)+' '+py+' l7 12 l7 -12" stroke="#5a6e6a" stroke-width="4" fill="none"/>'
      +'<circle cx="'+px+'" cy="'+py+'" r="4" fill="#ffd34d"/>';
    anim=requestAnimationFrame(passo);
  }
  anim=requestAnimationFrame(passo);
  document.getElementById("placar").innerHTML=
    "erro RMS sem: "+r.erro_rms_sem_mm.toFixed(3)+" mm<br>"+
    "erro RMS com: "+r.erro_rms_com_mm.toFixed(3)+" mm<br>"+
    "redução: "+r.reducao_pct.toFixed(1)+"%<br>"+
    "tremor residual: "+r.tremor_residual_mm.toFixed(3)+" mm<br>"+
    "custo da latência: "+r.deslocamento_latencia_mm.toFixed(3)+" mm";
  document.getElementById("veredito").textContent=r.veredito;
}
function ligar(id,outId,fmt){
  var inp=document.getElementById(id);
  inp.addEventListener("input",function(){
    document.getElementById(outId).textContent=fmt(inp.value)});
}
ligar("esc","o-esc",function(v){return String(v).replace(".",",")+":1"});
ligar("fil","o-fil",function(v){return String(v).replace(".",",")+" Hz"});
ligar("lat","o-lat",function(v){return v+" ms"});
ligar("tre","o-tre",function(v){return String(v).replace(".",",")+" mm"});
document.getElementById("simular").addEventListener("click",function(){
  var corpo={escala:Number(document.getElementById("esc").value),
    filtro_hz:Number(document.getElementById("fil").value),
    latencia_ms:Number(document.getElementById("lat").value),
    tremor_mm:Number(document.getElementById("tre").value)};
  fetch("/api/simular",{method:"POST",headers:{"Content-Type":"application/json"},
    body:JSON.stringify(corpo)}).then(function(r){return r.json()}).then(function(r){
      if(r.erro)throw new Error(r.erro);
      document.getElementById("erro").textContent="";mostrar(r);
    }).catch(function(e){document.getElementById("erro").textContent="erro: "+e.message});
});
fetch("/api/demo").then(function(r){return r.json()}).then(mostrar)
  .catch(function(e){document.getElementById("erro").textContent="erro: "+e.message});
</script>
</body>
</html>
"##;

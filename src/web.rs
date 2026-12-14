//! Servidor web local (só 127.0.0.1) e a página da recepção.
//! Sem crates: TcpListener da stdlib, um fio por conexão.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

use crate::exemplo;
use crate::json::{analisar_json, relatorio_json, Valor};
use crate::nucleo::analisar;

pub const PORTA_PADRAO: u16 = 4650;
pub const ANO_SIMULACAO: i32 = 2026;
const LIMITE_CORPO: usize = 1_000_000;

fn erro(status: u16, mensagem: &str) -> (u16, &'static str, String) {
    (
        status,
        "application/json; charset=utf-8",
        format!(
            "{{\"erro\":\"{}\"}}",
            crate::json::escapar(mensagem)
        ),
    )
}

/// Roteador puro (testável sem socket): método, caminho e corpo.
pub fn responder(metodo: &str, caminho_bruto: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho_bruto.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", pagina()),
        ("GET", "/api/saude") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ARA 465 Fuso\",\"porta\":4650}".to_string(),
        ),
        ("GET", "/api/demo") => {
            let rel = analisar(&exemplo::arquivos());
            (
                200,
                "application/json; charset=utf-8",
                relatorio_json(&rel, ANO_SIMULACAO),
            )
        }
        ("POST", "/api/scan") => match escanear_corpo(corpo) {
            Ok(json) => (200, "application/json; charset=utf-8", json),
            Err(msg) => erro(400, &msg),
        },
        (_, "/") | (_, "/api/saude") | (_, "/api/demo") | (_, "/api/scan") => {
            erro(405, "método não permitido neste caminho")
        }
        _ => erro(404, "caminho não encontrado na recepção"),
    }
}

fn escanear_corpo(corpo: &str) -> Result<String, String> {
    if corpo.len() > LIMITE_CORPO {
        return Err("corpo grande demais (limite de 1 MB)".to_string());
    }
    let valor = analisar_json(corpo).map_err(|e| format!("JSON inválido: {}", e))?;
    let mut arquivos: Vec<(String, String)> = Vec::new();
    if let Some(Valor::Lista(itens)) = valor.campo("arquivos") {
        if itens.len() > 200 {
            return Err("arquivos demais (limite de 200)".to_string());
        }
        for item in itens {
            let nome = item
                .campo("nome")
                .and_then(|v| v.texto())
                .ok_or("cada arquivo precisa de \"nome\" (texto)")?;
            let conteudo = item
                .campo("conteudo")
                .and_then(|v| v.texto())
                .ok_or("cada arquivo precisa de \"conteudo\" (texto)")?;
            arquivos.push((nome.to_string(), conteudo.to_string()));
        }
    } else if let Some(texto) = valor.campo("texto").and_then(|v| v.texto()) {
        let nome = valor
            .campo("nome")
            .and_then(|v| v.texto())
            .unwrap_or("colado.txt");
        arquivos.push((nome.to_string(), texto.to_string()));
    }
    if arquivos.is_empty() {
        return Err(
            "envie {\"texto\": \"...\", \"nome\": \"arquivo.py\"} ou {\"arquivos\": [{\"nome\": ..., \"conteudo\": ...}]}"
                .to_string(),
        );
    }
    let rel = analisar(&arquivos);
    Ok(relatorio_json(&rel, ANO_SIMULACAO))
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 465 Fuso — recepção aberta em http://127.0.0.1:{}/ (só nesta máquina; Ctrl+C fecha)",
        porta
    );
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(fluxo) => {
                std::thread::spawn(move || {
                    let _ = atender(fluxo);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(mut fluxo: std::net::TcpStream) -> std::io::Result<()> {
    fluxo.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut buffer: Vec<u8> = Vec::new();
    let mut pedaco = [0u8; 8192];
    let fim_cabecalho;
    loop {
        let n = fluxo.read(&mut pedaco)?;
        if n == 0 {
            return Ok(());
        }
        buffer.extend_from_slice(&pedaco[..n]);
        if let Some(pos) = encontrar(&buffer, b"\r\n\r\n") {
            fim_cabecalho = pos + 4;
            break;
        }
        if buffer.len() > 64 * 1024 {
            return responder_socket(&mut fluxo, erro(400, "cabeçalho grande demais"));
        }
    }
    let cabecalho = String::from_utf8_lossy(&buffer[..fim_cabecalho]).to_string();
    let mut linhas = cabecalho.lines();
    let primeira = linhas.next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let mut tamanho_corpo = 0usize;
    for linha in linhas {
        if let Some((nome, valor)) = linha.split_once(':') {
            if nome.trim().eq_ignore_ascii_case("content-length") {
                tamanho_corpo = valor.trim().parse().unwrap_or(0);
            }
        }
    }
    if tamanho_corpo > LIMITE_CORPO {
        return responder_socket(&mut fluxo, erro(400, "corpo grande demais (limite de 1 MB)"));
    }
    let mut corpo_bytes: Vec<u8> = buffer[fim_cabecalho..].to_vec();
    while corpo_bytes.len() < tamanho_corpo {
        let n = fluxo.read(&mut pedaco)?;
        if n == 0 {
            break;
        }
        corpo_bytes.extend_from_slice(&pedaco[..n]);
    }
    corpo_bytes.truncate(tamanho_corpo);
    let corpo = String::from_utf8_lossy(&corpo_bytes).to_string();
    let resposta = responder(&metodo, &caminho, &corpo);
    responder_socket(&mut fluxo, resposta)
}

fn encontrar(haystack: &[u8], agulha: &[u8]) -> Option<usize> {
    haystack
        .windows(agulha.len())
        .position(|janela| janela == agulha)
}

fn responder_socket(
    fluxo: &mut std::net::TcpStream,
    (status, tipo, corpo): (u16, &'static str, String),
) -> std::io::Result<()> {
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Erro",
    };
    let cabecalho = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        status,
        razao,
        tipo,
        corpo.len()
    );
    fluxo.write_all(cabecalho.as_bytes())?;
    fluxo.write_all(corpo.as_bytes())?;
    fluxo.flush()
}

pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 465 · Fuso — recepção</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: Georgia, "Times New Roman", serif; color:#2b2118;
         background:#3a2a1c repeating-linear-gradient(90deg,#3a2a1c 0 118px,#35261a 118px 120px); }
  .parede { max-width:1180px; margin:0 auto; padding:26px 22px 40px; }
  .placa { text-align:center; color:#e8cf9a; border:3px double #c9a45c; padding:14px 10px 10px;
           background:linear-gradient(#4a3520,#3d2c1b); box-shadow:0 4px 14px rgba(0,0,0,.45); }
  .placa .hotel { letter-spacing:.45em; font-size:13px; color:#c9a45c; }
  .placa h1 { margin:4px 0 2px; font-size:42px; font-weight:normal; letter-spacing:.14em; }
  .placa .slogan { font-style:italic; color:#e8cf9a; }
  .relogios { display:flex; flex-wrap:wrap; gap:14px; justify-content:center; margin:24px 0 6px; }
  .relogio { text-align:center; width:158px; }
  .relogio svg { filter: drop-shadow(0 5px 6px rgba(0,0,0,.5)); }
  .plaquinha { display:inline-block; margin-top:6px; padding:3px 12px; font-size:12px; letter-spacing:.22em;
               color:#3a2a12; background:linear-gradient(#e3c37e,#b98f45); border:1px solid #8a6a2f;
               border-radius:2px; box-shadow:inset 0 1px 0 #f4e2b0, 0 2px 4px rgba(0,0,0,.4); }
  .digital { color:#e8cf9a; font-size:13px; margin-top:4px; font-variant-numeric:tabular-nums; }
  .balcao { display:grid; grid-template-columns: 1.15fr .85fr; gap:22px; margin-top:26px; }
  @media (max-width: 880px) { .balcao { grid-template-columns: 1fr; } }
  .quadro { background:linear-gradient(#543d24,#463219); border:6px solid #2e2013; padding:16px;
            box-shadow:inset 0 0 0 2px #7a5a34, 0 8px 20px rgba(0,0,0,.5); }
  .quadro h2, .livro h2 { margin:0 0 4px; font-weight:normal; letter-spacing:.18em; font-size:17px; }
  .quadro h2 { color:#e8cf9a; text-align:center; }
  .quadro .sub { text-align:center; color:#cdb27f; font-style:italic; font-size:13px; margin-bottom:12px; }
  .escaninhos { display:grid; grid-template-columns:repeat(auto-fill,minmax(86px,1fr)); gap:10px; }
  .escaninho { background:#2e2013; border:1px solid #7a5a34; box-shadow:inset 0 3px 8px rgba(0,0,0,.8);
               min-height:104px; padding:6px 4px 4px; text-align:center; cursor:pointer; position:relative; }
  .escaninho:hover, .escaninho.aberto { background:#3d2c1b; outline:1px solid #c9a45c; }
  .escaninho .numero { color:#c9a45c; font-size:12px; letter-spacing:.2em; }
  .escaninho .gancho { width:8px; height:8px; border-radius:50%; margin:5px auto 0;
                       background:radial-gradient(circle at 35% 30%, #f4e2b0, #8a6a2f); }
  .chave { display:block; margin:1px auto 0; transform-origin:50% 4px; }
  .escaninho:hover .chave { animation:balanco 1.1s ease-in-out infinite; }
  @keyframes balanco { 0%,100%{transform:rotate(5deg)} 50%{transform:rotate(-5deg)} }
  .etiqueta { display:inline-block; margin-top:3px; padding:1px 7px; font-size:10.5px; letter-spacing:.08em;
              background:#f3ead8; color:#4a3520; border:1px solid #b8a67e; transform:rotate(-2deg); }
  .etiqueta.alto { background:#8c2f39; color:#f7e8e4; border-color:#5e1f27; }
  .etiqueta.medio { background:#e9d9ae; }
  .etiqueta.baixo { background:#cfdccf; }
  .livro { background:#f7efdb repeating-linear-gradient(#f7efdb 0 27px,#e3d5b4 27px 28px);
           border:1px solid #b8a67e; box-shadow:0 8px 20px rgba(0,0,0,.5); padding:20px 24px;
           border-left:14px solid #6d2430; min-height:420px; }
  .livro h2 { color:#6d2430; text-align:center; }
  .livro .sub { text-align:center; font-style:italic; color:#7a6a4a; font-size:13px; margin-bottom:14px; }
  .livro p, .livro li { line-height:28px; margin:0; font-size:15.5px; }
  .livro code { font-family:"Courier New", monospace; font-size:13.5px; background:rgba(107,74,47,.12); padding:0 4px; }
  .livro .carimbo { display:inline-block; border:2px solid #8c2f39; color:#8c2f39; padding:1px 10px;
                    letter-spacing:.25em; transform:rotate(-4deg); font-size:13px; margin:8px 0; }
  .livro .nota { font-size:30px; color:#6d2430; }
  .ficha { margin-top:22px; background:#f3ead8; border:1px solid #b8a67e; padding:16px 20px;
           box-shadow:0 8px 20px rgba(0,0,0,.5); }
  .ficha h2 { margin:0 0 6px; font-weight:normal; letter-spacing:.18em; font-size:16px; color:#4a3520; }
  .ficha textarea { width:100%; min-height:110px; font-family:"Courier New", monospace; font-size:13.5px;
                    background:#fffaf0; border:1px solid #b8a67e; padding:10px; color:#2b2118; }
  .ficha .linha { display:flex; gap:12px; align-items:center; margin-top:10px; flex-wrap:wrap; }
  .ficha input { font-family:inherit; padding:7px 10px; border:1px solid #b8a67e; background:#fffaf0; }
  button.sino { font-family:inherit; font-size:15px; letter-spacing:.12em; cursor:pointer;
                padding:9px 20px; color:#3a2a12; background:linear-gradient(#e3c37e,#b98f45);
                border:1px solid #8a6a2f; border-radius:3px; box-shadow:0 3px 6px rgba(0,0,0,.35); }
  button.sino:active { transform:translateY(2px); }
  .rodape { text-align:center; color:#cdb27f; font-style:italic; margin-top:26px; font-size:13.5px; }
  .sino-svg { vertical-align:-8px; margin-right:6px; }
  .tocando { animation:ding .5s ease-in-out 3; transform-origin:50% 0; }
  @keyframes ding { 0%,100%{transform:rotate(0)} 25%{transform:rotate(7deg)} 75%{transform:rotate(-7deg)} }
</style>
</head>
<body>
<div class="parede">
  <div class="placa">
    <div class="hotel">HOTEL&nbsp;&nbsp;·&nbsp;&nbsp;RECEPÇÃO</div>
    <h1>ARA 465 · FUSO</h1>
    <div class="slogan">Cada hora, no seu fuso.</div>
  </div>

  <div class="relogios" id="relogios"></div>

  <div class="balcao">
    <section class="quadro">
      <h2>QUADRO DE CHAVES</h2>
      <div class="sub" id="quadro-sub">cada chave é um achado da demo — clique para abrir o escaninho</div>
      <div class="escaninhos" id="escaninhos"></div>
    </section>
    <section class="livro" id="livro">
      <h2>LIVRO DE HÓSPEDES</h2>
      <div class="sub">registro de chegadas, partidas e tropeços de relógio</div>
      <div id="livro-corpo"><p>Consultando o registro…</p></div>
    </section>
  </div>

  <section class="ficha">
    <h2>FICHA DE REGISTRO — AUDITE UM TRECHO</h2>
    <p style="margin:0 0 10px">Cole código de qualquer linguagem; a leitura é local, nada sai desta máquina.</p>
    <textarea id="trecho" spellcheck="false">from datetime import datetime
def agora():
    return datetime.now()
def vence(txt):
    return datetime.strptime(txt, "%d/%m/%Y")</textarea>
    <div class="linha">
      <label>Nome do arquivo <input id="nome" value="colado.py" size="16"></label>
      <button class="sino" id="registrar" type="button">
        <svg class="sino-svg" id="sino" width="26" height="22" viewBox="0 0 26 22" aria-hidden="true">
          <path d="M13 3 a8 8 0 0 1 8 8 H5 a8 8 0 0 1 8-8z" fill="#c9a45c" stroke="#8a6a2f"/>
          <rect x="3" y="11" width="20" height="3" rx="1.5" fill="#8a6a2f"/>
          <circle cx="13" cy="2.4" r="2" fill="#e3c37e" stroke="#8a6a2f"/>
        </svg>TOCAR O SINO E AUDITAR
      </button>
      <button class="sino" id="demo" type="button">VOLTAR À DEMO</button>
    </div>
  </section>

  <p class="rodape">Auditoria textual e local — nenhum código é executado, nenhuma rede é acessada.
  Simulação de DST simplificada, pela regra atual dos EUA.</p>
</div>

<script>
"use strict";
const CIDADES = [
  ["SÃO PAULO", "America/Sao_Paulo"],
  ["NOVA YORK", "America/New_York"],
  ["LONDRES", "Europe/London"],
  ["LISBOA", "Europe/Lisbon"],
  ["TÓQUIO", "Asia/Tokyo"],
  ["SYDNEY", "Australia/Sydney"]
];

function relogioSVG() {
  let marcas = "";
  for (let i = 0; i < 12; i++) {
    const a = i * Math.PI / 6, r1 = i % 3 === 0 ? 40 : 45;
    marcas += `<line x1="${60 + r1 * Math.sin(a)}" y1="${60 - r1 * Math.cos(a)}"
      x2="${60 + 50 * Math.sin(a)}" y2="${60 - 50 * Math.cos(a)}"
      stroke="#6b4a2f" stroke-width="${i % 3 === 0 ? 3.4 : 1.6}"/>`;
  }
  return `<svg width="120" height="120" viewBox="0 0 120 120" role="img">
    <circle cx="60" cy="60" r="57" fill="#4a3520"/>
    <circle cx="60" cy="60" r="52" fill="#fffaf0" stroke="#c9a45c" stroke-width="2"/>
    ${marcas}
    <line class="ponteiro-h" x1="60" y1="60" x2="60" y2="34" stroke="#2b2118" stroke-width="5" stroke-linecap="round"/>
    <line class="ponteiro-m" x1="60" y1="60" x2="60" y2="22" stroke="#2b2118" stroke-width="3.4" stroke-linecap="round"/>
    <line class="ponteiro-s" x1="60" y1="68" x2="60" y2="18" stroke="#8c2f39" stroke-width="1.6"/>
    <circle cx="60" cy="60" r="4" fill="#8a6a2f"/>
  </svg>`;
}

const caixaRelogios = document.getElementById("relogios");
for (const [cidade, fuso] of CIDADES) {
  const div = document.createElement("div");
  div.className = "relogio";
  div.dataset.fuso = fuso;
  div.innerHTML = relogioSVG() +
    `<div><span class="plaquinha">${cidade}</span></div><div class="digital">--:--:--</div>`;
  caixaRelogios.appendChild(div);
}

function girarRelogios() {
  const agora = new Date();
  for (const div of caixaRelogios.children) {
    const partes = new Intl.DateTimeFormat("pt-BR", {
      timeZone: div.dataset.fuso, hour12: false,
      hour: "2-digit", minute: "2-digit", second: "2-digit"
    }).formatToParts(agora);
    const pega = t => Number(partes.find(p => p.type === t).value) % 24;
    const h = pega("hour"), m = pega("minute"), s = pega("second");
    const gira = (classe, graus) =>
      div.querySelector(classe).setAttribute("transform", `rotate(${graus} 60 60)`);
    gira(".ponteiro-h", (h % 12 + m / 60) * 30);
    gira(".ponteiro-m", (m + s / 60) * 6);
    gira(".ponteiro-s", s * 6);
    div.querySelector(".digital").textContent =
      [h, m, s].map(n => String(n).padStart(2, "0")).join(":");
  }
}
girarRelogios();
setInterval(girarRelogios, 1000);

const esc = t => String(t).replace(/[&<>"']/g, c =>
  ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

const CHAVE = `<svg class="chave" width="26" height="52" viewBox="0 0 26 52" aria-hidden="true">
  <circle cx="13" cy="9" r="7" fill="none" stroke="#c9a45c" stroke-width="3.4"/>
  <line x1="13" y1="16" x2="13" y2="46" stroke="#c9a45c" stroke-width="4"/>
  <line x1="13" y1="38" x2="21" y2="38" stroke="#c9a45c" stroke-width="4"/>
  <line x1="13" y1="46" x2="20" y2="46" stroke="#c9a45c" stroke-width="4"/>
</svg>`;

let relatorioAtual = null;

function mostrarResumo(rel) {
  const corpo = document.getElementById("livro-corpo");
  const viradas = rel.simulacao_dst.map(v =>
    `<li><strong>${esc(v.data)}</strong> — ${v.tipo === "adianta" ? "adianta" : "atrasa"} o relógio,
     o dia tem <strong>${v.horas_do_dia}h</strong>.<br><code>${esc(v.exemplo)}</code></li>`).join("");
  corpo.innerHTML = `
    <p>Nota do relógio: <span class="nota">${rel.nota}/100</span></p>
    <p>${rel.arquivos} arquivo(s), ${rel.linhas} linhas, <strong>${rel.achados.length} achado(s)</strong>
       — alto ${rel.resumo.alto}, médio ${rel.resumo.medio}, baixo ${rel.resumo.baixo}.</p>
    <p>Clique numa chave do quadro para ler a evidência de cada achado.</p>
    <p><span class="carimbo">VIRADAS DE 2026</span></p>
    <ul style="margin:0;padding-left:20px">${viradas}</ul>`;
}

function mostrarAchado(a, numero) {
  document.getElementById("livro-corpo").innerHTML = `
    <p><span class="carimbo">ESCANINHO Nº ${numero} · RISCO ${esc(a.risco.toUpperCase())}</span></p>
    <p><strong>${esc(a.titulo)}</strong></p>
    <p><code>${esc(a.arquivo)}:${a.linha}</code></p>
    <p><code>${esc(a.trecho)}</code></p>
    <p>${esc(a.mensagem)}</p>
    <p><em>Correção:</em> ${esc(a.correcao)}</p>`;
}

function pendurarChaves(rel) {
  relatorioAtual = rel;
  const grade = document.getElementById("escaninhos");
  grade.innerHTML = "";
  rel.achados.forEach((a, i) => {
    const celula = document.createElement("div");
    celula.className = "escaninho";
    celula.title = a.titulo;
    celula.innerHTML = `<div class="numero">Nº ${i + 1}</div><div class="gancho"></div>${CHAVE}
      <span class="etiqueta ${esc(a.risco)}">${esc(a.risco)}</span>`;
    celula.addEventListener("click", () => {
      for (const c of grade.children) c.classList.remove("aberto");
      celula.classList.add("aberto");
      mostrarAchado(a, i + 1);
    });
    grade.appendChild(celula);
  });
  document.getElementById("quadro-sub").textContent =
    rel.achados.length + " chave(s) pendurada(s) — clique para abrir o escaninho";
  mostrarResumo(rel);
}

async function carregarDemo() {
  const r = await fetch("/api/demo");
  pendurarChaves(await r.json());
}
carregarDemo().catch(() => {
  document.getElementById("livro-corpo").innerHTML =
    "<p>O registro não respondeu. Confira se o servidor local está de pé.</p>";
});

document.getElementById("demo").addEventListener("click", carregarDemo);
document.getElementById("registrar").addEventListener("click", async () => {
  const sino = document.getElementById("sino");
  sino.classList.remove("tocando");
  void sino.getBBox;
  sino.classList.add("tocando");
  const corpo = {
    nome: document.getElementById("nome").value || "colado.txt",
    texto: document.getElementById("trecho").value
  };
  const r = await fetch("/api/scan", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(corpo)
  });
  const dados = await r.json();
  if (!r.ok) {
    document.getElementById("livro-corpo").innerHTML =
      `<p><span class="carimbo">RECUSADO</span></p><p>${esc(dados.erro || "erro desconhecido")}</p>`;
    return;
  }
  pendurarChaves(dados);
});
</script>
</body>
</html>
"##;

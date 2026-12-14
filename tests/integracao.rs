use ara465::exemplo;
use ara465::grafico;
use ara465::json::{analisar_json, escapar, Valor};
use ara465::nucleo::*;
use ara465::web::responder;

fn um(nome: &str, conteudo: &str) -> Relatorio {
    analisar(&[(nome.to_string(), conteudo.to_string())])
}

fn regras(rel: &Relatorio) -> Vec<&'static str> {
    rel.achados.iter().map(|a| a.regra).collect()
}

// ---------- demo e âncoras ----------

#[test]
fn demo_ancoras() {
    let rel = analisar(&exemplo::arquivos());
    assert_eq!(rel.arquivos, 4);
    assert_eq!(rel.linhas, 47);
    assert_eq!(rel.achados.len(), 21);
    assert_eq!(rel.contar(Risco::Alto), 8);
    assert_eq!(rel.contar(Risco::Medio), 11);
    assert_eq!(rel.contar(Risco::Baixo), 2);
    assert_eq!(rel.nota(), 17);
}

#[test]
fn demo_por_regra() {
    let rel = analisar(&exemplo::arquivos());
    let conta = |regra: &str| rel.achados.iter().filter(|a| a.regra == regra).count();
    assert_eq!(conta("agora-local"), 5);
    assert_eq!(conta("dia-24h"), 4);
    assert_eq!(conta("segundos-ms"), 3);
    assert_eq!(conta("ingenuo"), 2);
    assert_eq!(conta("sem-offset"), 2);
    assert_eq!(conta("parse-ambiguo"), 1);
    assert_eq!(conta("compara-string"), 1);
    assert_eq!(conta("log-local"), 1);
    assert_eq!(conta("bissexto-manual"), 1);
    assert_eq!(conta("offset-fixo"), 1);
}

#[test]
fn exemplo_embutido_igual_ao_disco() {
    let raiz = env!("CARGO_MANIFEST_DIR");
    for (nome, conteudo) in exemplo::arquivos() {
        let disco = std::fs::read_to_string(format!("{}/{}", raiz, nome))
            .unwrap_or_else(|_| panic!("não li {}", nome));
        assert_eq!(disco, conteudo, "exemplo {} divergiu do embutido", nome);
    }
}

// ---------- detecções ----------

#[test]
fn ingenuo_python() {
    let rel = um("a.py", "x = datetime.now()\ny = datetime.utcnow()\nz = datetime.now(timezone.utc)\n");
    assert_eq!(regras(&rel), vec!["ingenuo", "ingenuo"]);
    assert!(rel.achados.iter().all(|a| a.risco == Risco::Alto));
}

#[test]
fn localdatetime_nao_vira_ingenuo() {
    let rel = um("A.java", "LocalDateTime t = LocalDateTime.now();\n");
    assert_eq!(regras(&rel), vec!["agora-local"]);
}

#[test]
fn datetime_nao_vira_time_now_do_go() {
    let rel = um("a.py", "x = datetime.now()\n");
    assert_eq!(regras(&rel), vec!["ingenuo"]);
}

#[test]
fn go_utc_nao_acusa() {
    let rel = um("a.go", "t := time.Now().UTC()\nu := time.Now()\n");
    assert_eq!(regras(&rel), vec!["agora-local"]);
    assert_eq!(rel.achados[0].linha, 2);
}

#[test]
fn parse_ambiguo_formatos_e_literal() {
    let rel = um(
        "a.py",
        "a = datetime.strptime(txt, \"%d/%m/%Y\")\nb = datetime.strptime(txt, \"%Y-%m-%d\")\n",
    );
    assert_eq!(regras(&rel), vec!["parse-ambiguo"]);
    let rel2 = um("a.js", "const d = Date.parse(\"03/04/2026\");\n");
    assert_eq!(regras(&rel2), vec!["parse-ambiguo"]);
}

#[test]
fn dia_24h_varias_linguagens() {
    let rel = analisar(&[
        ("a.py".into(), "x = base + timedelta(hours=24)\ny = base + timedelta(days=1)\n".into()),
        ("a.js".into(), "const t = inicio.getTime() + 86400000;\n".into()),
        ("a.go".into(), "t := base.Add(24 * time.Hour)\nu := base.AddDate(0, 0, 1)\n".into()),
        ("A.java".into(), "Instant i = base.plus(24, ChronoUnit.HOURS);\n".into()),
    ]);
    assert_eq!(rel.achados.iter().filter(|a| a.regra == "dia-24h").count(), 4);
}

#[test]
fn segundos_ms_manual_e_mistura() {
    let rel = analisar(&[
        ("a.py".into(), "ms = int(time.time() * 1000)\n".into()),
        ("a.js".into(), "const s = Date.now() / 1000;\n".into()),
    ]);
    // 2 conversões manuais (médio) + 1 mistura do projeto (alto)
    assert_eq!(rel.achados.len(), 3);
    assert_eq!(rel.contar(Risco::Alto), 1);
    let mistura = rel
        .achados
        .iter()
        .find(|a| a.titulo.contains("misturados"))
        .expect("mistura");
    assert_eq!(mistura.arquivo, "a.js");
    assert!(mistura.mensagem.contains("a.py:1"));
}

#[test]
fn sem_mistura_quando_so_uma_unidade() {
    let rel = um("a.js", "const agora = Date.now();\n");
    assert!(rel.achados.is_empty());
}

#[test]
fn compara_string_e_sem_offset() {
    let rel = um(
        "a.py",
        "ok = a.strftime(\"%Y-%m-%d\") < b.strftime(\"%Y-%m-%d\")\ns = dt.strftime(\"%Y-%m-%dT%H:%M:%S\")\nt = dt.strftime(\"%Y-%m-%dT%H:%M:%S%z\")\n",
    );
    assert_eq!(regras(&rel), vec!["compara-string", "sem-offset"]);
}

#[test]
fn log_local_e_offset_fixo_e_bissexto() {
    let rel = analisar(&[
        ("a.js".into(), "console.log(new Date().toLocaleString());\n".into()),
        ("A.java".into(), "boolean b(int ano) { return ano % 4 == 0; }\nString f = \"-03:00\";\n".into()),
    ]);
    let conta = |r: &str| rel.achados.iter().filter(|a| a.regra == r).count();
    assert_eq!(conta("log-local"), 1);
    assert_eq!(conta("bissexto-manual"), 1);
    assert_eq!(conta("offset-fixo"), 1);
}

#[test]
fn comentarios_nao_acusam() {
    let rel = um("a.py", "# datetime.now() é ingênuo, não use\n// new Date()\nx = 1\n");
    assert!(rel.achados.is_empty());
}

#[test]
fn codigo_limpo_nota_100() {
    let rel = um(
        "a.py",
        "from datetime import datetime, timezone\nagora = datetime.now(timezone.utc)\n",
    );
    assert!(rel.achados.is_empty());
    assert_eq!(rel.nota(), 100);
}

// ---------- calendário e simulação ----------

#[test]
fn bissexto_regra_completa() {
    assert!(eh_bissexto(2024));
    assert!(!eh_bissexto(2026));
    assert!(eh_bissexto(2000));
    assert!(!eh_bissexto(2100));
    assert!(!eh_bissexto(1900));
    assert_eq!(dias_no_ano(2024), 366);
    assert_eq!(dias_no_ano(2026), 365);
    assert_eq!(dias_no_mes(2024, 2), 29);
    assert_eq!(dias_no_mes(2100, 2), 28);
}

#[test]
fn dia_da_semana_conhecidos() {
    assert_eq!(dia_da_semana(1970, 1, 1), 4); // quinta
    assert_eq!(dia_da_semana(2026, 3, 8), 0); // domingo da virada
    assert_eq!(dia_da_semana(2026, 11, 1), 0); // domingo da volta
    assert_eq!(dia_da_semana(2000, 1, 1), 6); // sábado
}

#[test]
fn dst_2026_ancoras() {
    let v = simular_dst(2026);
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].tipo, "adianta");
    assert_eq!(v[0].data, "2026-03-08");
    assert_eq!(v[0].horas_do_dia, 23);
    assert!(v[0].exemplo.contains("2026-03-08 13:00 EDT"));
    assert!(v[0].exemplo.contains("só 23h decorridas"));
    assert_eq!(v[1].tipo, "atrasa");
    assert_eq!(v[1].data, "2026-11-01");
    assert_eq!(v[1].horas_do_dia, 25);
    assert!(v[1].exemplo.contains("2026-11-01 11:00 EST"));
    assert!(v[1].exemplo.contains("25h decorridas"));
}

#[test]
fn dst_outro_ano() {
    // 2025: 2º domingo de março = 9; 1º de novembro = 2.
    let v = simular_dst(2025);
    assert_eq!(v[0].data, "2025-03-09");
    assert_eq!(v[1].data, "2025-11-02");
    assert!(v[1].exemplo.contains("2025-11-01 12:00 EDT"));
}

// ---------- gráfico ----------

#[test]
fn grafico_bate_com_o_arquivo() {
    let raiz = env!("CARGO_MANIFEST_DIR");
    let disco = std::fs::read_to_string(format!("{}/assets/grafico.svg", raiz))
        .expect("assets/grafico.svg existe");
    assert_eq!(disco, grafico::gerar_svg());
    assert!(disco.ends_with('\n'));
    assert!(disco.contains("nota 17/100"));
}

// ---------- JSON ----------

#[test]
fn json_parser_e_escape() {
    let v = analisar_json(r#"{"nome":"a.py","texto":"x = \"oi\"\nlinha2","n":3,"ok":true,"lista":[1,null]}"#)
        .expect("json válido");
    assert_eq!(v.campo("nome").and_then(|x| x.texto()), Some("a.py"));
    assert_eq!(
        v.campo("texto").and_then(|x| x.texto()),
        Some("x = \"oi\"\nlinha2")
    );
    assert_eq!(v.campo("ok"), Some(&Valor::Bool(true)));
    assert!(analisar_json("{quebrado").is_err());
    assert!(analisar_json("").is_err());
    assert_eq!(escapar("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
}

// ---------- API ----------

#[test]
fn api_pagina_e_saude() {
    let (status, tipo, corpo) = responder("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("ARA 465"));
    assert!(corpo.contains("QUADRO DE CHAVES"));
    assert!(corpo.contains("America/Sao_Paulo"));
    assert!(!corpo.contains("http://") && !corpo.contains("https://"));
    let (status, _, corpo) = responder("GET", "/api/saude", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
}

#[test]
fn api_demo_ancoras() {
    let (status, tipo, corpo) = responder("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("application/json"));
    let v = analisar_json(&corpo).expect("demo é JSON válido");
    assert_eq!(v.campo("nota"), Some(&Valor::Numero(17.0)));
    assert_eq!(v.campo("arquivos"), Some(&Valor::Numero(4.0)));
    match v.campo("achados") {
        Some(Valor::Lista(itens)) => assert_eq!(itens.len(), 21),
        outro => panic!("achados inesperado: {:?}", outro),
    }
    match v.campo("simulacao_dst") {
        Some(Valor::Lista(itens)) => {
            assert_eq!(itens.len(), 2);
            assert_eq!(
                itens[0].campo("data").and_then(|x| x.texto()),
                Some("2026-03-08")
            );
        }
        outro => panic!("simulacao inesperada: {:?}", outro),
    }
}

#[test]
fn api_scan_texto_e_arquivos() {
    let (status, _, corpo) = responder(
        "POST",
        "/api/scan",
        r#"{"nome":"x.py","texto":"x = datetime.now()\n"}"#,
    );
    assert_eq!(status, 200);
    let v = analisar_json(&corpo).unwrap();
    match v.campo("achados") {
        Some(Valor::Lista(itens)) => {
            assert_eq!(itens.len(), 1);
            assert_eq!(
                itens[0].campo("regra").and_then(|x| x.texto()),
                Some("ingenuo")
            );
        }
        outro => panic!("achados inesperado: {:?}", outro),
    }
    let (status, _, corpo) = responder(
        "POST",
        "/api/scan",
        r#"{"arquivos":[{"nome":"a.js","conteudo":"const d = new Date();"}]}"#,
    );
    assert_eq!(status, 200);
    assert!(corpo.contains("agora-local"));
}

#[test]
fn api_erros_400_404_405() {
    assert_eq!(responder("POST", "/api/scan", "{quebrado").0, 400);
    assert_eq!(responder("POST", "/api/scan", "{}").0, 400);
    assert_eq!(responder("POST", "/api/scan", "").0, 400);
    assert_eq!(responder("GET", "/nao-existe", "").0, 404);
    assert_eq!(responder("DELETE", "/api/demo", "").0, 405);
    assert_eq!(responder("GET", "/api/scan", "").0, 405);
    assert_eq!(responder("POST", "/", "").0, 405);
}

#[test]
fn servidor_socket_responde_e_fecha() {
    use std::io::{Read, Write};
    // Porta efêmera só para o teste; o serve de verdade é 127.0.0.1:4650.
    let ouvinte = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    let fio = std::thread::spawn(move || {
        let (mut fluxo, _) = ouvinte.accept().unwrap();
        let mut buf = [0u8; 4096];
        let n = fluxo.read(&mut buf).unwrap();
        let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
        assert!(pedido.starts_with("GET /api/saude"));
        let (status, tipo, corpo) = responder("GET", "/api/saude", "");
        assert_eq!(status, 200);
        let resposta = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            tipo,
            corpo.len(),
            corpo
        );
        fluxo.write_all(resposta.as_bytes()).unwrap();
    });
    let mut cliente = std::net::TcpStream::connect(("127.0.0.1", porta)).unwrap();
    cliente
        .write_all(b"GET /api/saude HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut resposta = String::new();
    cliente.read_to_string(&mut resposta).unwrap();
    assert!(resposta.starts_with("HTTP/1.1 200"));
    assert!(resposta.contains("\"ok\":true"));
    fio.join().unwrap();
}

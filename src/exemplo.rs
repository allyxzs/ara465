//! Exemplo embutido da demo: os mesmos arquivos de `exemplo/`,
//! com os tropeços clássicos de fuso de propósito.

pub fn arquivos() -> Vec<(String, String)> {
    vec![
        ("exemplo/pedidos.py".to_string(), r#"from datetime import datetime, timedelta
import time


def criado_em():
    return datetime.now()


def vencimento(txt):
    return datetime.strptime(txt, "%d/%m/%Y")


def amanha(base):
    return base + timedelta(hours=24)


def carimbo_ms():
    return int(time.time() * 1000)


def expira_em():
    return datetime.utcnow()


def formata(dt):
    return dt.strftime("%Y-%m-%dT%H:%M:%S")
"#.to_string()),
        ("exemplo/relatorio.js".to_string(), r#"function agora() { return new Date(); }
function limite() { return Date.now() / 1000; }
function ordena(a, b) { return a.toISOString() < b.toISOString(); }
function rotulo() { return new Date().toLocaleString(); }
console.log("gerado em", new Date().toLocaleString());
function prazo(inicio) { return new Date(inicio.getTime() + 86400000); }
"#.to_string()),
        ("exemplo/servidor.go".to_string(), r#"package main

import "time"

func carimbo() string { return time.Now().Format("2006-01-02 15:04:05") }
func amanha(t time.Time) time.Time { return t.Add(24 * time.Hour) }
func epoch() int64 { return time.Now().UTC().Unix() }
"#.to_string()),
        ("exemplo/Cobranca.java".to_string(), r#"import java.time.*;

class Cobranca {
    LocalDateTime vencimento() { return LocalDateTime.now(); }
    Instant amanha(Instant i) { return i.plus(24, ChronoUnit.HOURS); }
    boolean bissexto(int ano) { return ano % 4 == 0; }
    String fuso() { return "-03:00"; }
}
"#.to_string()),
    ]
}

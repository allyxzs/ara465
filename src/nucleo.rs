//! Núcleo do ARA 465 — Fuso.
//!
//! Auditoria textual e local de datas, fusos horários e relógios.
//! Nada aqui executa o código auditado nem acessa a rede: são
//! heurísticas de linha, com evidência arquivo:linha, mais uma
//! simulação simplificada (e declarada) de viradas de horário de
//! verão e de anos bissextos.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risco {
    Baixo,
    Medio,
    Alto,
}

impl Risco {
    pub fn nome(&self) -> &'static str {
        match self {
            Risco::Alto => "alto",
            Risco::Medio => "médio",
            Risco::Baixo => "baixo",
        }
    }
    pub fn chave(&self) -> &'static str {
        match self {
            Risco::Alto => "alto",
            Risco::Medio => "medio",
            Risco::Baixo => "baixo",
        }
    }
    fn desconto(&self) -> i32 {
        match self {
            Risco::Alto => 6,
            Risco::Medio => 3,
            Risco::Baixo => 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Achado {
    pub regra: &'static str,
    pub titulo: &'static str,
    pub risco: Risco,
    pub arquivo: String,
    pub linha: usize,
    pub trecho: String,
    pub mensagem: String,
    pub correcao: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct Relatorio {
    pub arquivos: usize,
    pub linhas: usize,
    pub achados: Vec<Achado>,
}

impl Relatorio {
    pub fn contar(&self, risco: Risco) -> usize {
        self.achados.iter().filter(|a| a.risco == risco).count()
    }

    /// Nota de 0 a 100: cada achado desconta conforme o risco.
    pub fn nota(&self) -> i32 {
        let desconto: i32 = self.achados.iter().map(|a| a.risco.desconto()).sum();
        (100 - desconto).clamp(0, 100)
    }

    /// Contagem por regra, ordenada por quantidade (desc) e regra (asc).
    pub fn por_regra(&self) -> Vec<(&'static str, &'static str, Risco, usize)> {
        let mut mapa: Vec<(&'static str, &'static str, Risco, usize)> = Vec::new();
        for a in &self.achados {
            if let Some(item) = mapa.iter_mut().find(|i| i.0 == a.regra) {
                item.3 += 1;
            } else {
                mapa.push((a.regra, a.titulo, a.risco, 1));
            }
        }
        mapa.sort_by(|x, y| y.3.cmp(&x.3).then_with(|| x.0.cmp(y.0)));
        mapa
    }
}

/// Como `contains`, mas exige que o caractere antes não seja letra —
/// para `datetime.now()` não casar dentro de `LocalDateTime.now()`
/// nem `time.now()` dentro de `datetime.now()`.
fn contem_isolado(l: &str, agulha: &str) -> bool {
    let mut inicio = 0;
    while let Some(pos) = l[inicio..].find(agulha) {
        let absoluto = inicio + pos;
        let antes_ok = absoluto == 0
            || !l.as_bytes()[absoluto - 1].is_ascii_alphabetic();
        if antes_ok {
            return true;
        }
        inicio = absoluto + 1;
    }
    false
}

fn eh_comentario(linha: &str) -> bool {
    let t = linha.trim_start();
    t.starts_with('#') || t.starts_with("//") || t.starts_with('*') || t.starts_with("<!--")
}

/// Data literal dd/dd/dddd (ou mm/dd/aaaa) dentro da linha.
fn tem_data_literal(l: &str) -> bool {
    let b = l.as_bytes();
    if b.len() < 10 {
        return false;
    }
    for i in 0..=b.len() - 10 {
        let d = |j: usize| b[i + j].is_ascii_digit();
        if d(0) && d(1) && b[i + 2] == b'/' && d(3) && d(4) && b[i + 5] == b'/' && d(6) && d(7) && d(8) && d(9) {
            return true;
        }
    }
    false
}

struct Fonte {
    arquivo: String,
    linha: usize,
    trecho: String,
}

/// Analisa um conjunto de arquivos (nome, conteúdo) já lidos do disco.
pub fn analisar(arquivos: &[(String, String)]) -> Relatorio {
    let mut rel = Relatorio {
        arquivos: arquivos.len(),
        linhas: 0,
        achados: Vec::new(),
    };
    let mut fonte_seg: Option<Fonte> = None;
    let mut fonte_ms: Option<Fonte> = None;

    for (nome, conteudo) in arquivos {
        for (idx, linha_bruta) in conteudo.lines().enumerate() {
            rel.linhas += 1;
            let numero = idx + 1;
            if eh_comentario(linha_bruta) {
                continue;
            }
            let l = linha_bruta.to_lowercase();
            let trecho = linha_bruta.trim().to_string();
            let mut empurra = |regra, titulo, risco, mensagem: &str, correcao| {
                rel.achados.push(Achado {
                    regra,
                    titulo,
                    risco,
                    arquivo: nome.clone(),
                    linha: numero,
                    trecho: trecho.clone(),
                    mensagem: mensagem.to_string(),
                    correcao,
                });
            };

            // 1. Datetime ingênuo (sem timezone) — Python.
            if contem_isolado(&l, "datetime.now()")
                || contem_isolado(&l, "datetime.utcnow(")
                || contem_isolado(&l, "datetime.today()")
                || (contem_isolado(&l, "datetime.fromtimestamp(") && !l.contains("tz="))
            {
                empurra(
                    "ingenuo",
                    "Datetime ingênuo, sem fuso",
                    Risco::Alto,
                    "O valor nasce sem timezone: quem lê não sabe em que relógio ele foi marcado, e comparar com um datetime ciente quebra ou mente.",
                    "Use datetime.now(timezone.utc) (ou ZoneInfo do fuso do negócio) e guarde sempre com offset.",
                );
            }

            // 2. Relógio local sem fuso explícito — JS/Java/Go/Ruby.
            let agora_local = l.contains("new date()")
                || l.contains("localdatetime.now(")
                || l.contains("localdate.now(")
                || (contem_isolado(&l, "time.now()") && !l.contains(".utc()") && !l.contains(".in("));
            if agora_local {
                empurra(
                    "agora-local",
                    "Relógio local sem fuso explícito",
                    Risco::Medio,
                    "O \"agora\" vem do relógio da máquina, sem declarar o fuso: muda de sentido conforme onde o processo roda.",
                    "Declare o fuso (UTC no servidor, ZoneId/Location explícito na borda) em vez de herdar o da máquina.",
                );
            }

            // 3. Parse de data ambíguo (dd/mm vs mm/dd).
            let contexto_parse = l.contains("strptime")
                || l.contains("parse")
                || l.contains("moment(")
                || l.contains("dayjs(")
                || l.contains("date(");
            let formato_ambiguo = l.contains("%d/%m")
                || l.contains("%m/%d")
                || l.contains("dd/mm/yyyy")
                || l.contains("mm/dd/yyyy");
            if (contexto_parse && formato_ambiguo)
                || (contexto_parse && tem_data_literal(&l))
            {
                empurra(
                    "parse-ambiguo",
                    "Parse de data ambíguo (dd/mm × mm/dd)",
                    Risco::Alto,
                    "03/04 pode ser 3 de abril ou 4 de março: o formato com barras não diz a ordem, e o erro só aparece em produção, em silêncio.",
                    "Aceite ISO 8601 (aaaa-mm-dd) na fronteira; se vier formato local, declare a ordem e valide com testes dos dois lados.",
                );
            }

            // 4. Conversão manual segundos <-> milissegundos.
            let fala_de_tempo = l.contains("time")
                || l.contains("timestamp")
                || l.contains("date")
                || l.contains("unix")
                || l.contains("epoch")
                || l.contains("agora")
                || l.contains("carimbo");
            if fala_de_tempo
                && (l.contains("* 1000") || l.contains("*1000") || l.contains("/ 1000") || l.contains("/1000"))
            {
                empurra(
                    "segundos-ms",
                    "Conversão manual entre segundos e milissegundos",
                    Risco::Medio,
                    "Multiplicar ou dividir por 1000 na mão é onde nasce o timestamp 1000× maior (ano 55000) ou menor (1970).",
                    "Use o tipo da biblioteca (Instant, fromtimestamp com unidade declarada) e nomeie a unidade na variável: *_ms ou *_s.",
                );
            }
            if fonte_seg.is_none()
                && (l.contains("time.time()")
                    || l.contains(".unix()")
                    || l.contains("unixepoch")
                    || l.contains("epochsecond"))
            {
                fonte_seg = Some(Fonte {
                    arquivo: nome.clone(),
                    linha: numero,
                    trecho: trecho.clone(),
                });
            }
            if fonte_ms.is_none()
                && (l.contains("date.now()")
                    || l.contains("gettime()")
                    || l.contains("currenttimemillis")
                    || l.contains("unixmilli"))
            {
                fonte_ms = Some(Fonte {
                    arquivo: nome.clone(),
                    linha: numero,
                    trecho: trecho.clone(),
                });
            }

            // 5. Dia tratado como 24 horas fixas (quebra na virada de DST).
            if l.contains("86400000")
                || l.contains("86400")
                || l.contains("24 * 60 * 60")
                || l.contains("24*60*60")
                || l.contains("add(24 * time.hour")
                || l.contains("duration.ofhours(24)")
                || l.contains("plus(24, chronounit.hours")
                || l.contains("timedelta(hours=24)")
            {
                empurra(
                    "dia-24h",
                    "Dia tratado como 24 horas fixas",
                    Risco::Alto,
                    "Na virada do horário de verão o dia tem 23h ou 25h: somar 24h absolutas desloca o relógio de parede em 1h (ver simulação).",
                    "Some dias de calendário (plusDays, timedelta(days=1) em data ciente, AddDate) quando a intenção é \"amanhã no mesmo horário\".",
                );
            }

            // 6. Comparação de datas como texto.
            let compara = l.contains(" < ") || l.contains(" > ") || l.contains(" <= ") || l.contains(" >= ");
            if compara
                && (l.contains("strftime")
                    || l.contains("toisostring")
                    || l.contains(".format(")
                    || l.contains("localecompare"))
            {
                empurra(
                    "compara-string",
                    "Datas comparadas como texto",
                    Risco::Medio,
                    "Comparar a representação formatada depende do formato e do fuso de quem formatou; fora do ISO estrito, a ordem alfabética não é a ordem do tempo.",
                    "Compare os instantes (datetime/Instant), e formate só na hora de mostrar.",
                );
            }

            // 7. Formato de data/hora sem offset.
            let formato_sem_offset = (l.contains("%y-%m-%dt%h:%m:%s") && !l.contains("%z"))
                || ((l.contains("yyyy-mm-dd hh:mm:ss") || l.contains("yyyy-mm-dd't'hh:mm:ss"))
                    && !l.contains("xxx")
                    && !l.contains("'z'"))
                || ((l.contains("2006-01-02 15:04:05") || l.contains("2006-01-02t15:04:05"))
                    && !l.contains("-07"));
            if formato_sem_offset {
                empurra(
                    "sem-offset",
                    "Formato de data/hora sem offset",
                    Risco::Medio,
                    "O texto sai sem dizer o fuso (sem Z, sem -03:00): quem recebe adivinha — e adivinha diferente em cada máquina.",
                    "Inclua o offset no formato (%z, XXX, -07:00) ou emita UTC com Z.",
                );
            }

            // 8. Log com relógio local.
            let contexto_log = l.contains("log") || l.contains("console.") || l.contains("print");
            if l.contains("time.localtime(")
                || (contexto_log
                    && (l.contains("localtime")
                        || l.contains("asctime")
                        || l.contains("tolocalestring")
                        || l.contains("tolocaledatestring")))
            {
                empurra(
                    "log-local",
                    "Log marcado no relógio local",
                    Risco::Baixo,
                    "Log em hora local não casa com o log do vizinho em outro fuso, e repete uma hora na virada de volta do DST.",
                    "Carimbe logs em UTC (ISO 8601 com Z) e converta só na leitura.",
                );
            }

            // 9. Bissexto / ano de 365 dias na mão.
            if ((l.contains("% 4 ==") || l.contains("%4==") || l.contains("% 4=="))
                && (l.contains("ano") || l.contains("year")))
                || l.contains("365 * 24")
                || l.contains("ofdays(365)")
                || l.contains("timedelta(days=365)")
            {
                empurra(
                    "bissexto-manual",
                    "Ano bissexto ou 365 dias calculados na mão",
                    Risco::Medio,
                    "Divisível por 4 não basta (1900 e 2100 não são bissextos) e ano não tem sempre 365 dias: 29/02 some ou sobra.",
                    "Use o calendário da biblioteca (isLeapYear, calendar.isleap) e some anos de calendário, não dias fixos.",
                );
            }

            // 10. Offset fixo escrito no código.
            let offset_fixo = ["\"-03:00\"", "\"-04:00\"", "\"-05:00\"", "\"+01:00\"", "\"+02:00\""]
                .iter()
                .any(|o| l.contains(o));
            if offset_fixo {
                empurra(
                    "offset-fixo",
                    "Offset fixo escrito no código",
                    Risco::Baixo,
                    "Offset não é fuso: -03:00 fixo ignora horário de verão histórico e qualquer mudança de regra do país.",
                    "Guarde o nome do fuso (America/Sao_Paulo) e deixe a biblioteca resolver o offset de cada data.",
                );
            }
        }
    }

    // Mistura de unidades entre arquivos do mesmo projeto.
    if let (Some(seg), Some(ms)) = (fonte_seg, fonte_ms) {
        rel.achados.push(Achado {
            regra: "segundos-ms",
            titulo: "Segundos e milissegundos misturados no projeto",
            risco: Risco::Alto,
            arquivo: ms.arquivo,
            linha: ms.linha,
            trecho: ms.trecho,
            mensagem: format!(
                "Há fonte em segundos ({}:{}) e fonte em milissegundos neste projeto: sem unidade no nome, um valor atravessa a fronteira 1000× errado.",
                seg.arquivo, seg.linha
            ),
            correcao: "Padronize a unidade na fronteira (recomendado: milissegundos ou ISO 8601) e sufixe os nomes com _ms/_s.",
        });
    }

    rel.achados
        .sort_by(|a, b| a.arquivo.cmp(&b.arquivo).then(a.linha.cmp(&b.linha)).then(a.regra.cmp(b.regra)));
    rel
}

// ---------- Calendário e simulação (simplificada e declarada) ----------

pub fn eh_bissexto(ano: i32) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

pub fn dias_no_ano(ano: i32) -> u32 {
    if eh_bissexto(ano) {
        366
    } else {
        365
    }
}

/// Dias desde 1970-01-01 (algoritmo civil de Howard Hinnant).
pub fn dias_desde_epoch(ano: i32, mes: u32, dia: u32) -> i64 {
    let y = if mes <= 2 { ano - 1 } else { ano } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((mes + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + dia as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// 0 = domingo, ..., 6 = sábado.
pub fn dia_da_semana(ano: i32, mes: u32, dia: u32) -> u32 {
    // 1970-01-01 foi quinta-feira (4).
    (dias_desde_epoch(ano, mes, dia) + 4).rem_euclid(7) as u32
}

pub fn dias_no_mes(ano: i32, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if eh_bissexto(ano) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Dia do mês do n-ésimo `semana` (0=domingo) do mês.
pub fn enesimo_dia_semana(ano: i32, mes: u32, semana: u32, n: u32) -> u32 {
    let primeiro = dia_da_semana(ano, mes, 1);
    let desloc = (semana + 7 - primeiro) % 7;
    1 + desloc + 7 * (n - 1)
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViradaDst {
    pub tipo: &'static str, // "adianta" ou "atrasa"
    pub data: String,       // aaaa-mm-dd
    pub horas_do_dia: u32,  // 23 ou 25
    pub exemplo: String,
}

/// Simulação simplificada da regra atual dos EUA (America/New_York):
/// adianta 1h no 2º domingo de março, atrasa 1h no 1º domingo de
/// novembro. Não é uma base tz completa — é o modelo declarado.
pub fn simular_dst(ano: i32) -> Vec<ViradaDst> {
    let dia_marco = enesimo_dia_semana(ano, 3, 0, 2);
    let dia_novembro = enesimo_dia_semana(ano, 11, 0, 1);
    vec![
        ViradaDst {
            tipo: "adianta",
            data: format!("{:04}-03-{:02}", ano, dia_marco),
            horas_do_dia: 23,
            exemplo: format!(
                "{:04}-03-{:02} 12:00 EST + 24h absolutas = {:04}-03-{:02} 13:00 EDT; +1 dia de calendário = {:04}-03-{:02} 12:00 EDT (só 23h decorridas)",
                ano,
                dia_marco - 1,
                ano,
                dia_marco,
                ano,
                dia_marco
            ),
        },
        ViradaDst {
            tipo: "atrasa",
            data: format!("{:04}-11-{:02}", ano, dia_novembro),
            horas_do_dia: 25,
            exemplo: {
                let (mes_ant, dia_ant) = if dia_novembro == 1 {
                    (10, dias_no_mes(ano, 10))
                } else {
                    (11, dia_novembro - 1)
                };
                format!(
                    "{:04}-{:02}-{:02} 12:00 EDT + 24h absolutas = {:04}-11-{:02} 11:00 EST; +1 dia de calendário = {:04}-11-{:02} 12:00 EST (25h decorridas)",
                    ano, mes_ant, dia_ant, ano, dia_novembro, ano, dia_novembro
                )
            },
        },
    ]
}

pub fn texto_relatorio(rel: &Relatorio) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "Arquivos lidos: {} · linhas: {} · achados: {} (alto {}, médio {}, baixo {})\n",
        rel.arquivos,
        rel.linhas,
        rel.achados.len(),
        rel.contar(Risco::Alto),
        rel.contar(Risco::Medio),
        rel.contar(Risco::Baixo)
    ));
    s.push_str(&format!("Nota do relógio: {}/100\n", rel.nota()));
    for a in &rel.achados {
        s.push_str(&format!(
            "\n[{}] {} — {}:{}\n  {}\n  {}\n  Correção: {}\n",
            a.risco.nome().to_uppercase(),
            a.titulo,
            a.arquivo,
            a.linha,
            a.trecho,
            a.mensagem,
            a.correcao
        ));
    }
    s
}

pub fn texto_simulacao(ano: i32) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "Simulação de viradas (modelo simplificado, regra atual dos EUA) — {}:\n",
        ano
    ));
    for v in simular_dst(ano) {
        s.push_str(&format!(
            "  {} o relógio em {}: o dia tem {}h\n    {}\n",
            v.tipo, v.data, v.horas_do_dia, v.exemplo
        ));
    }
    s.push_str(&format!(
        "Ano {}: {} dias{}; 2000 bissexto, 2100 não — a regra do %4 sozinha erra os séculos.\n",
        ano,
        dias_no_ano(ano),
        if eh_bissexto(ano) { " (bissexto)" } else { "" }
    ));
    s
}

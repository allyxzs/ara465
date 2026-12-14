//! JSON mínimo, sem crates: escape para saída e um parser pequeno
//! para o corpo de POST /api/scan.

use crate::nucleo::{simular_dst, Relatorio};

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn relatorio_json(rel: &Relatorio, ano_simulacao: i32) -> String {
    let mut s = String::new();
    s.push_str("{\"arquivos\":");
    s.push_str(&rel.arquivos.to_string());
    s.push_str(",\"linhas\":");
    s.push_str(&rel.linhas.to_string());
    s.push_str(",\"nota\":");
    s.push_str(&rel.nota().to_string());
    s.push_str(",\"resumo\":{\"alto\":");
    s.push_str(&rel.contar(crate::nucleo::Risco::Alto).to_string());
    s.push_str(",\"medio\":");
    s.push_str(&rel.contar(crate::nucleo::Risco::Medio).to_string());
    s.push_str(",\"baixo\":");
    s.push_str(&rel.contar(crate::nucleo::Risco::Baixo).to_string());
    s.push_str("},\"achados\":[");
    for (i, a) in rel.achados.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"regra\":\"{}\",\"titulo\":\"{}\",\"risco\":\"{}\",\"arquivo\":\"{}\",\"linha\":{},\"trecho\":\"{}\",\"mensagem\":\"{}\",\"correcao\":\"{}\"}}",
            a.regra,
            escapar(a.titulo),
            a.risco.chave(),
            escapar(&a.arquivo),
            a.linha,
            escapar(&a.trecho),
            escapar(&a.mensagem),
            escapar(a.correcao)
        ));
    }
    s.push_str("],\"simulacao_dst\":[");
    for (i, v) in simular_dst(ano_simulacao).iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"tipo\":\"{}\",\"data\":\"{}\",\"horas_do_dia\":{},\"exemplo\":\"{}\"}}",
            v.tipo,
            v.data,
            v.horas_do_dia,
            escapar(&v.exemplo)
        ));
    }
    s.push_str("]}");
    s
}

#[derive(Clone, Debug, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        if let Valor::Objeto(campos) = self {
            campos.iter().find(|(k, _)| k == nome).map(|(_, v)| v)
        } else {
            None
        }
    }
    pub fn texto(&self) -> Option<&str> {
        if let Valor::Texto(t) = self {
            Some(t)
        } else {
            None
        }
    }
}

pub struct Parser<'a> {
    b: &'a [u8],
    pos: usize,
}

pub fn analisar_json(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser {
        b: entrada.as_bytes(),
        pos: 0,
    };
    p.espacos();
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.b.len() {
        return Err("lixo depois do JSON".to_string());
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.b.len() && matches!(self.b[self.pos], b' ' | b'\t' | b'\n' | b'\r') {
            self.pos += 1;
        }
    }
    fn espiar(&self) -> Result<u8, String> {
        self.b.get(self.pos).copied().ok_or_else(|| "fim inesperado".to_string())
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut campos = Vec::new();
                self.espacos();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(campos));
                }
                loop {
                    self.espacos();
                    let chave = match self.valor()? {
                        Valor::Texto(t) => t,
                        _ => return Err("chave de objeto precisa ser texto".to_string()),
                    };
                    self.espacos();
                    if self.espiar()? != b':' {
                        return Err("esperava ':'".to_string());
                    }
                    self.pos += 1;
                    let v = self.valor()?;
                    campos.push((chave, v));
                    self.espacos();
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(campos));
                        }
                        _ => return Err("esperava ',' ou '}'".to_string()),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.espacos();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.espacos();
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err("esperava ',' ou ']'".to_string()),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, palavra: &str, v: Valor) -> Result<Valor, String> {
        if self.b[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(v)
        } else {
            Err(format!("literal inválido, esperava {}", palavra))
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.b.len()
            && matches!(self.b[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        if inicio == self.pos {
            return Err("valor inválido".to_string());
        }
        std::str::from_utf8(&self.b[inicio..self.pos])
            .map_err(|_| "número inválido".to_string())?
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| "número inválido".to_string())
    }
    fn texto(&mut self) -> Result<String, String> {
        // assume aspa inicial
        self.pos += 1;
        let mut out = String::new();
        loop {
            let c = self.espiar()?;
            self.pos += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = self.espiar()?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = |p: &mut Self| -> Result<u32, String> {
                                if p.pos + 4 > p.b.len() {
                                    return Err("\\u incompleto".to_string());
                                }
                                let s = std::str::from_utf8(&p.b[p.pos..p.pos + 4])
                                    .map_err(|_| "\\u inválido".to_string())?;
                                p.pos += 4;
                                u32::from_str_radix(s, 16).map_err(|_| "\\u inválido".to_string())
                            };
                            let mut cp = hex(self)?;
                            if (0xD800..0xDC00).contains(&cp) {
                                // par substituto
                                if self.b[self.pos..].starts_with(b"\\u") {
                                    self.pos += 2;
                                    let baixo = hex(self)?;
                                    cp = 0x10000 + ((cp - 0xD800) << 10) + baixo.saturating_sub(0xDC00);
                                }
                            }
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape inválido".to_string()),
                    }
                }
                _ => {
                    // copia o caractere UTF-8 inteiro
                    let inicio = self.pos - 1;
                    let resto = &self.b[inicio..];
                    let s = std::str::from_utf8(resto).map_err(|_| "UTF-8 inválido".to_string())?;
                    let ch = s.chars().next().ok_or("fim inesperado")?;
                    out.push(ch);
                    self.pos = inicio + ch.len_utf8();
                }
            }
        }
    }
}

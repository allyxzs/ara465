# Changelog — ARA 465 · Fuso

## 0.1.0 — 2026-12-14

- Primeira versão: auditor local de datas, fusos horários e relógios.
- Dez regras textuais com evidência arquivo:linha: datetime ingênuo,
  relógio local sem fuso, parse ambíguo dd/mm × mm/dd, segundos ×
  milissegundos (conversão manual e mistura entre arquivos), dia
  tratado como 24h fixas, comparação de datas como texto, formato
  sem offset, log em relógio local, bissexto/365 dias na mão e
  offset fixo no código.
- Simulação simplificada e declarada das viradas de horário de
  verão (regra atual dos EUA) e de anos bissextos.
- CLI `demo`/`scan`/`serve`/`grafico`/`help`, recepção web em
  127.0.0.1:4650 com relógios de parede vivos, quadro de chaves e
  livro de hóspedes; API JSON com 200/400/404/405.
- Rust com zero crates externas; Cargo.lock versão 3.

<p align="center">
  <img src="assets/demo.gif" alt="ARA 465 Fuso em ação: relógios de parede da recepção girando, chaves pendurando no quadro e o livro de hóspedes registrando 21 achados, nota 17/100" width="820">
</p>

<p align="center">
  <img src="assets/logo.svg" alt="Logo do ARA 465 — Fuso: três relógios de parede de recepção de hotel antigo, com plaquinhas de latão de São Paulo, Nova York e Tóquio" width="440">
</p>

<h1 align="center">ARA 465 · Fuso</h1>

<p align="center"><em>Cada hora, no seu fuso.</em></p>

O **Fuso** é um auditor **local** de **datas, fusos horários e
relógios** no seu código. Ele varre arquivos de texto — Python,
JavaScript/TypeScript, Go, Java e companhia — e aponta os tropeços
clássicos que só aparecem quando o processo muda de máquina, de país
ou de estação do ano: `datetime` ingênuo sem timezone, parse ambíguo
`03/04` (3 de abril ou 4 de março?), dia tratado como 24 horas fixas
na virada do horário de verão, timestamp em segundos misturado com
milissegundos, formato sem offset, log no relógio local e afins.

Ele **só lê texto**: nunca executa o código auditado e nunca acessa
a rede. Roda na sua máquina, em Rust, com **zero crates externas**.
Além das detecções, ele **simula localmente** as viradas de horário
de verão e os anos bissextos para mostrar, com números, onde a
conta quebra.

<p align="center">
  <img src="assets/print.png" alt="Recepção do Fuso: quatro relógios de parede, quadro com 21 chaves e livro de hóspedes com a nota 17/100" width="820">
</p>

## O que ele detecta

| Regra | Risco | O tropeço |
|---|---|---|
| `ingenuo` | alto | `datetime.now()`, `utcnow()`, `today()` ou `fromtimestamp()` sem `tz=` — o valor nasce sem fuso |
| `agora-local` | médio | `new Date()`, `LocalDateTime.now()`, `time.Now()` sem `.UTC()`/`.In(...)` — o "agora" herdado da máquina |
| `parse-ambiguo` | alto | `strptime` com `%d/%m/%Y` ou `%m/%d/%Y`, `Date.parse("03/04/2026")` — a ordem não está dita |
| `segundos-ms` | médio/alto | conversão manual `* 1000` / `/ 1000` e, pior, fonte em segundos e fonte em milissegundos no mesmo projeto |
| `dia-24h` | alto | `timedelta(hours=24)`, `86400000`, `Add(24 * time.Hour)`, `plus(24, ChronoUnit.HOURS)` — na virada, o dia tem 23h ou 25h |
| `compara-string` | médio | comparar `strftime(...)`/`toISOString()` com `<`/`>` em vez de comparar instantes |
| `sem-offset` | médio | formato `"%Y-%m-%dT%H:%M:%S"`, `yyyy-MM-dd HH:mm:ss` ou layout Go sem `-07:00` — quem recebe adivinha o fuso |
| `log-local` | baixo | `console.log(...toLocaleString())`, `time.localtime` — log que não casa com o do vizinho |
| `bissexto-manual` | médio | `ano % 4 == 0` sem a regra dos séculos, ou ano fixo de 365 dias |
| `offset-fixo` | baixo | `"-03:00"` escrito no código — offset não é fuso, ignora DST histórico e mudança de regra |

Cada achado vem com **evidência `arquivo:linha`**, o trecho, por que
quebra e a **correção sugerida**. A **nota do relógio** vai de 0 a
100 (alto −6, médio −3, baixo −1).

## A simulação das viradas

O Fuso simula o ano de **2026** pela regra atual dos EUA
(America/New_York) — modelo simplificado e declarado, não uma base
tz completa:

```
adianta o relógio em 2026-03-08: o dia tem 23h
  2026-03-07 12:00 EST + 24h absolutas = 2026-03-08 13:00 EDT;
  +1 dia de calendário = 2026-03-08 12:00 EDT (só 23h decorridas)
atrasa o relógio em 2026-11-01: o dia tem 25h
  2026-10-31 12:00 EDT + 24h absolutas = 2026-11-01 11:00 EST;
  +1 dia de calendário = 2026-11-01 12:00 EST (25h decorridas)
```

Ou seja: quem soma "24 horas" querendo dizer "amanhã no mesmo
horário" acorda uma hora fora do lugar duas vezes por ano. E o ano
bissexto entra na mesma conta: 2024 e 2000 são bissextos, 2026 e
2100 não — a regra do `% 4` sozinha erra os séculos.

## A demo

```console
$ ./bin/ara465 demo
ARA 465 · Fuso — demo com o exemplo embutido

Arquivos lidos: 4 · linhas: 47 · achados: 21 (alto 8, médio 11, baixo 2)
Nota do relógio: 17/100

[ALTO] Datetime ingênuo, sem fuso — exemplo/pedidos.py:6
  return datetime.now()
  ...

[ALTO] Parse de data ambíguo (dd/mm × mm/dd) — exemplo/pedidos.py:10
  return datetime.strptime(txt, "%d/%m/%Y")
  ...
```

O exemplo embutido (os mesmos arquivos da pasta `exemplo/`, em
Python, JavaScript, Go e Java) concentra os tropeços de propósito:
são **21 achados** — 5 de relógio local, 4 de dia-24h, 3 de
segundos×milissegundos (incluindo a mistura entre `pedidos.py` e
`relatorio.js`), 2 ingênuos, 2 sem offset e 1 de cada outra regra —
e a nota fecha em **17/100**. Esses valores são conferidos pelos
testes, um a um.

## Como rodar

Pré-requisito: Rust/cargo (testado com cargo 1.75; o `Cargo.lock`
está na versão 3 para ele ler). Nenhuma dependência é baixada.

```console
$ ./bin/ara465 demo            # exemplo embutido + simulação de 2026
$ ./bin/ara465 scan exemplo    # audita a pasta exemplo/
$ ./bin/ara465 scan src        # audita o seu código
$ ./bin/ara465 serve           # recepção web em http://127.0.0.1:4650/
$ ./bin/ara465 grafico         # regenera assets/grafico.svg
$ ./bin/ara465 help            # ajuda (também --help)
```

O lançador `bin/ara465` usa o binário de release se ele já existir;
senão compila com o cargo do sistema. Com `make`: `make test`,
`make demo`, `make serve`, `make grafico`, `make check` (testes +
gráfico byte a byte).

O `scan` aceita um arquivo ou um diretório (varre recursivamente
extensões de código/config conhecidas, pulando `.git`, `target` e
`node_modules`, com teto de 2 MB por arquivo).

## A recepção web

`./bin/ara465 serve` abre a recepção em **http://127.0.0.1:4650/**
— só nesta máquina, sem CDN nem fontes externas (100% offline):

- **Fileira de relógios de parede** desenhados em SVG, com
  plaquinhas de latão (São Paulo, Nova York, Londres, Lisboa,
  Tóquio, Sydney) e ponteiros que **andam de verdade**, pela hora
  local de cada cidade via `Intl` do navegador.
- **Quadro de chaves**: cada achado é uma chave pendurada num
  escaninho numerado, com etiqueta pela cor do risco. Clicar numa
  chave abre o escaninho no **livro de hóspedes** ao lado, com a
  evidência e a correção.
- **Ficha de registro**: cole um trecho de código, toque o sino do
  balcão e audite na hora, sem sair da página.

### API JSON

| Rota | O que faz |
|---|---|
| `GET /` | a recepção |
| `GET /api/saude` | `{"ok":true,...}` |
| `GET /api/demo` | relatório da demo + simulação, em JSON |
| `POST /api/scan` | audita `{"nome":"x.py","texto":"..."}` ou `{"arquivos":[{"nome":...,"conteudo":...}]}` |

Respostas com os status corretos: **200** no sucesso, **400** para
JSON inválido/corpo grande demais (limite de 1 MB, 200 arquivos),
**404** para caminho desconhecido e **405** para método errado num
caminho conhecido.

## Gráfico

<p align="center">
  <img src="assets/grafico.svg" alt="Gráfico gerado pelo próprio Fuso: achados da demo por regra, com reloginhos de São Paulo, Nova York, Londres e Tóquio" width="820">
</p>

`assets/grafico.svg` é gerado pelo próprio código
(`./bin/ara465 grafico`) a partir da demo, e os testes conferem o
arquivo **byte a byte** — se a detecção mudar, o gráfico muda junto
ou o teste acusa.

## Testes

```console
$ cargo test
```

São **26 testes** de integração cobrindo: as âncoras da demo
(4 arquivos, 47 linhas, 21 achados, nota 17), cada regra de
detecção (incluindo os quase-erros: `LocalDateTime.now()` não vira
"ingênuo", `datetime.now()` não vira `time.Now()` do Go,
`time.Now().UTC()` não acusa, comentário não acusa), a mistura
segundos×milissegundos entre arquivos, o calendário (bissexto com
regra dos séculos, dia da semana), a simulação DST de 2026 e 2025,
o gráfico byte a byte, o parser JSON próprio e a API inteira
(200/400/404/405, mais um teste de socket de verdade em porta
efêmera).

## Estrutura

```
ara465/
├── bin/ara465            lançador (release ou cargo run)
├── src/
│   ├── main.rs           CLI demo/scan/serve/grafico/help
│   ├── nucleo.rs         regras de detecção, calendário, simulação DST
│   ├── exemplo.rs        exemplo embutido da demo (= pasta exemplo/)
│   ├── web.rs            servidor 127.0.0.1:4650 + página da recepção
│   ├── json.rs           JSON mínimo próprio (parser + saída)
│   └── grafico.rs        gera assets/grafico.svg
├── exemplo/              pedidos.py, relatorio.js, servidor.go, Cobranca.java
├── tests/integracao.rs   26 testes
├── tools/make_assets.py  gera demo.gif e print.png (PIL, 820×460)
├── assets/               logo.svg, grafico.svg, demo.gif, print.png
├── Makefile · Cargo.toml · Cargo.lock (v3) · CHANGELOG.md · LICENSE
└── .github/workflows/ci.yml   CI no ubuntu-24.04
```

## Limitações honestas

- É **heurística textual**, linha a linha: não entende tipos, fluxo
  nem comentários de bloco em todas as linguagens, e pode acusar
  uma string que só *menciona* o padrão (ou deixar passar um
  tropeço montado em várias linhas). Trate como revisão assistida,
  não como prova.
- A simulação de DST é um **modelo simplificado e declarado**
  (regra atual dos EUA, America/New_York): não é uma base tz, não
  cobre regras históricas nem outros países — serve para mostrar o
  mecanismo da quebra, com datas certas para esse modelo.
- `timedelta(days=1)` e `AddDate` **não** são acusados: somar dia de
  calendário é justamente a correção sugerida. O alvo é a soma de
  24 horas absolutas fingindo ser "amanhã".
- O Brasil não tem horário de verão desde 2019; mesmo assim o
  tropeço morde quem integra com sistemas de fora, guarda datas
  históricas ou roda em outro fuso — e offset fixo continua não
  sendo fuso.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).

---

*Família ARA 4xx — ferramentas de dev locais e privadas: cada número
é um agente especialista que roda na sua máquina, sem mandar seu
código pra nuvem.*

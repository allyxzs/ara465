use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ara465::exemplo;
use ara465::grafico;
use ara465::nucleo::{analisar, texto_relatorio, texto_simulacao};
use ara465::web::{servir, ANO_SIMULACAO, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 465 · Fuso — Cada hora, no seu fuso.
Auditor local de datas, fusos horários e relógios no código.
Só lê texto: nunca executa o código auditado, nunca acessa a rede.

Uso:
  ara465 demo              Audita o exemplo embutido e simula as viradas de 2026
  ara465 scan [caminho]    Audita um arquivo ou diretório (padrão: diretório atual)
  ara465 serve [porta]     Recepção web em 127.0.0.1 (padrão: 4650)
  ara465 grafico [saida]   Regenera o gráfico SVG (padrão: assets/grafico.svg)
  ara465 help              Esta ajuda (também --help e -h)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "demo" => {
            let rel = analisar(&exemplo::arquivos());
            println!("ARA 465 · Fuso — demo com o exemplo embutido\n");
            print!("{}", texto_relatorio(&rel));
            println!();
            print!("{}", texto_simulacao(ANO_SIMULACAO));
            ExitCode::SUCCESS
        }
        "scan" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or(".");
            match ler_caminho(Path::new(caminho)) {
                Ok(arquivos) => {
                    if arquivos.is_empty() {
                        eprintln!("Nenhum arquivo de texto legível em {}", caminho);
                        return ExitCode::from(2);
                    }
                    let rel = analisar(&arquivos);
                    println!("ARA 465 · Fuso — auditoria de {}\n", caminho);
                    print!("{}", texto_relatorio(&rel));
                    println!();
                    print!("{}", texto_simulacao(ANO_SIMULACAO));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Erro ao ler {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "serve" => {
            let porta = match args.get(1) {
                Some(texto) => match texto.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("Porta inválida: {}", texto);
                        return ExitCode::from(2);
                    }
                },
                None => PORTA_PADRAO,
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("Não consegui abrir a recepção na porta {}: {}", porta, e);
                    ExitCode::from(2)
                }
            }
        }
        "grafico" => {
            let saida = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            match std::fs::write(saida, grafico::gerar_svg()) {
                Ok(()) => {
                    println!("Gráfico escrito em {}", saida);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Não consegui escrever {}: {}", saida, e);
                    ExitCode::from(2)
                }
            }
        }
        "help" | "--help" | "-h" => {
            print!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("Comando desconhecido: {}\n", outro);
            eprint!("{}", AJUDA);
            ExitCode::from(2)
        }
    }
}

const EXTENSOES: &[&str] = &[
    "py", "js", "mjs", "cjs", "ts", "tsx", "jsx", "go", "java", "rb", "php", "rs", "c", "h",
    "cpp", "cs", "kt", "scala", "swift", "sql", "sh", "txt", "md", "json", "yaml", "yml",
    "toml", "ini", "cfg", "env",
];

fn ler_caminho(caminho: &Path) -> std::io::Result<Vec<(String, String)>> {
    let mut arquivos = Vec::new();
    if caminho.is_file() {
        let conteudo = std::fs::read_to_string(caminho)?;
        arquivos.push((caminho.display().to_string(), conteudo));
        return Ok(arquivos);
    }
    let mut pilha: Vec<PathBuf> = vec![caminho.to_path_buf()];
    while let Some(dir) = pilha.pop() {
        let mut entradas: Vec<PathBuf> = std::fs::read_dir(&dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        entradas.sort();
        for entrada in entradas {
            let nome = entrada
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if entrada.is_dir() {
                if nome != ".git" && nome != "target" && nome != "node_modules" {
                    pilha.push(entrada);
                }
            } else if entrada.is_file() {
                let extensao = entrada
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if EXTENSOES.contains(&extensao.as_str()) {
                    if let Ok(meta) = entrada.metadata() {
                        if meta.len() > 2_000_000 {
                            continue;
                        }
                    }
                    if let Ok(conteudo) = std::fs::read_to_string(&entrada) {
                        arquivos.push((entrada.display().to_string(), conteudo));
                    }
                }
            }
        }
    }
    arquivos.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(arquivos)
}

//! Gráfico SVG gerado pelo próprio código a partir da demo:
//! achados por regra, no clima do quadro de chaves da recepção.

use crate::json::escapar;
use crate::nucleo::{analisar, Risco};
use crate::exemplo;

fn cor(risco: Risco) -> &'static str {
    match risco {
        Risco::Alto => "#8c2f39",
        Risco::Medio => "#b07d2b",
        Risco::Baixo => "#3f6d5a",
    }
}

pub fn gerar_svg() -> String {
    let rel = analisar(&exemplo::arquivos());
    let regras = rel.por_regra();
    let maximo = regras.iter().map(|r| r.3).max().unwrap_or(1) as f64;
    let largura = 820;
    let altura = 150 + regras.len() * 44 + 60;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        largura, altura, largura, altura
    ));
    s.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#f3ead8\"/>\n");
    s.push_str(&format!(
        "<rect x=\"14\" y=\"14\" width=\"792\" height=\"{}\" fill=\"none\" stroke=\"#6b4a2f\" stroke-width=\"3\"/>\n",
        altura - 28
    ));
    // reloginhos decorativos no topo
    for (i, (cidade, hora, minuto)) in [
        ("SÃO PAULO", 10, 8),
        ("NOVA YORK", 8, 8),
        ("LONDRES", 13, 8),
        ("TÓQUIO", 22, 8),
    ]
    .iter()
    .enumerate()
    {
        let cx = 150 + i * 175;
        let cy = 66;
        let ang_h = (*hora as f64 % 12.0 + *minuto as f64 / 60.0) * 30.0;
        let ang_m = *minuto as f64 * 6.0;
        let (hx, hy) = (
            cx as f64 + 17.0 * (ang_h.to_radians()).sin(),
            cy as f64 - 17.0 * (ang_h.to_radians()).cos(),
        );
        let (mx, my) = (
            cx as f64 + 25.0 * (ang_m.to_radians()).sin(),
            cy as f64 - 25.0 * (ang_m.to_radians()).cos(),
        );
        s.push_str(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"34\" fill=\"#fffaf0\" stroke=\"#6b4a2f\" stroke-width=\"4\"/>\n",
            cx, cy
        ));
        s.push_str(&format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#2b2118\" stroke-width=\"4\" stroke-linecap=\"round\"/>\n",
            cx, cy, hx, hy
        ));
        s.push_str(&format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#8c2f39\" stroke-width=\"3\" stroke-linecap=\"round\"/>\n",
            cx, cy, mx, my
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"122\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"13\" letter-spacing=\"2\" fill=\"#6b4a2f\">{}</text>\n",
            cx, cidade
        ));
    }
    s.push_str(&format!(
        "<text x=\"410\" y=\"152\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"21\" fill=\"#2b2118\">ARA 465 · Fuso — achados da demo por regra (nota {}/100)</text>\n",
        rel.nota()
    ));
    let x0 = 330.0;
    let largura_max = 380.0;
    for (i, (_regra, titulo, risco, qtd)) in regras.iter().enumerate() {
        let y = 182 + i * 44;
        let w = largura_max * (*qtd as f64) / maximo;
        s.push_str(&format!(
            "<text x=\"318\" y=\"{}\" text-anchor=\"end\" font-family=\"Georgia, serif\" font-size=\"15\" fill=\"#2b2118\">{}</text>\n",
            y + 17,
            escapar(titulo)
        ));
        s.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{:.1}\" height=\"24\" rx=\"3\" fill=\"{}\"/>\n",
            x0,
            y,
            w,
            cor(*risco)
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"Georgia, serif\" font-size=\"16\" fill=\"#2b2118\">{}</text>\n",
            x0 + w + 10.0,
            y + 18,
            qtd
        ));
    }
    let rodape = altura - 28;
    s.push_str(&format!(
        "<text x=\"410\" y=\"{}\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"13\" font-style=\"italic\" fill=\"#6b4a2f\">Cada hora, no seu fuso — {} achados em {} arquivos de exemplo</text>\n",
        rodape,
        rel.achados.len(),
        rel.arquivos
    ));
    s.push_str("</svg>\n");
    s
}

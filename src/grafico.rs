//! Gráfico SVG determinístico da demo: erro ao longo do tempo sem e
//! com assistência (escala + filtro), sobre o fundo do laboratório.

use crate::precisao::resultado_demo;

pub fn grafico_svg() -> String {
    let r = resultado_demo();
    let (largura, altura) = (820, 460);
    let (x0, x1, y0, y1) = (70.0, 780.0, 80.0, 390.0);
    let max_erro = r
        .serie
        .iter()
        .map(|s| s.1.max(s.2))
        .fold(0.1_f64, f64::max);
    let max_tempo = r.serie.last().map(|s| s.0).unwrap_or(1.0).max(1.0);
    let ponto = |t: f64, erro: f64| {
        format!(
            "{:.1},{:.1}",
            x0 + (t / max_tempo) * (x1 - x0),
            y1 - (erro / max_erro) * (y1 - y0)
        )
    };
    let sem: Vec<String> = r.serie.iter().map(|s| ponto(s.0, s.1)).collect();
    let com: Vec<String> = r.serie.iter().map(|s| ponto(s.0, s.2)).collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" \
         viewBox=\"0 0 {largura} {altura}\">\n\
         <rect width=\"100%\" height=\"100%\" fill=\"#e8f0ee\"/>\n\
         <rect y=\"330\" width=\"100%\" height=\"130\" fill=\"#cfe0dc\"/>\n\
         <text x=\"24\" y=\"36\" font-family=\"Georgia,serif\" font-size=\"21\" fill=\"#123c3a\">\
         ARA 959 · Erro no manequim: sem × com assistência (simulação)</text>\n\
         <text x=\"24\" y=\"58\" font-family=\"monospace\" font-size=\"12\" fill=\"#3d6b66\">\
         RMS {:.3} mm → {:.3} mm ({:.1}% a menos) · escala 3:1 · filtro 8 Hz · latência 10 ms</text>\n\
         <line x1=\"{x0}\" y1=\"{y1}\" x2=\"{x1}\" y2=\"{y1}\" stroke=\"#3d6b66\" stroke-width=\"2\"/>\n\
         <line x1=\"{x0}\" y1=\"{y0}\" x2=\"{x0}\" y2=\"{y1}\" stroke=\"#3d6b66\" stroke-width=\"2\"/>\n\
         <polyline points=\"{}\" fill=\"none\" stroke=\"#c0392b\" stroke-width=\"2.5\"/>\n\
         <polyline points=\"{}\" fill=\"none\" stroke=\"#14707a\" stroke-width=\"3\"/>\n\
         <circle cx=\"520\" cy=\"96\" r=\"6\" fill=\"#c0392b\"/>\n\
         <text x=\"532\" y=\"100\" font-family=\"monospace\" font-size=\"12\" fill=\"#123c3a\">\
         sem assistência (tremor integral)</text>\n\
         <circle cx=\"520\" cy=\"120\" r=\"6\" fill=\"#14707a\"/>\n\
         <text x=\"532\" y=\"124\" font-family=\"monospace\" font-size=\"12\" fill=\"#123c3a\">\
         com escala + filtro de tremor</text>\n\
         <text x=\"{x0}\" y=\"{}\" font-family=\"monospace\" font-size=\"11\" fill=\"#3d6b66\">\
         tempo (s) → · erro (mm) ↑ · pesquisa/treino, não opera ninguém</text>\n\
         </svg>\n",
        r.erro_rms_sem_mm,
        r.erro_rms_com_mm,
        r.reducao_pct,
        sem.join(" "),
        com.join(" "),
        y1 + 24.0
    )
}

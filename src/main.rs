//! CLI do ARA 959 · Cirurgia Robótica: demo, simular, grafico, serve,
//! --version/--help. Simulação de pesquisa/treino — não opera ninguém.

use std::process::ExitCode;

use ara959::grafico::grafico_svg;
use ara959::precisao::{relatorio, resultado_demo, simular, Parametros};
use ara959::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara959 1.0.0";

const AJUDA: &str = "\
ARA 959 · Cirurgia Robótica — braço de laboratório sobre manequim
Pesquisa em precisão cirúrgica assistida por robôs em SIMULAÇÃO
rotulada: escala de movimento, filtro de tremor e latência.
Não opera ninguém, não diagnostica e não prescreve.

Uso:
  ara959 demo                          simulação da demo (escala 3:1)
  ara959 simular [cenario.json]        simula com parâmetros do arquivo
  ara959 grafico [saida.svg]           curvas de erro em SVG
                                       (padrão: assets/grafico.svg)
  ara959 serve [porta]                 laboratório em http://127.0.0.1:9590/
  ara959 --version                     versão
  ara959 --help                        esta ajuda

Formato do cenário (veja exemplo/cenario.json); campos omitidos
usam os valores da demo:
  {\"escala\":3,\"filtro_hz\":8,\"tremor_mm\":0.35,\"tremor_hz\":9,
   \"latencia_ms\":10,\"duracao_s\":20,\"amostragem_hz\":200,
   \"amplitude_mm\":20}

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há
rede, contas nem telemetria. Sem crates externas — só a stdlib.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = if args.is_empty() { &[][..] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" | "ajuda" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio(&resultado_demo()));
            ExitCode::SUCCESS
        }
        "simular" => {
            let parametros = match resto.first() {
                None => Ok(Parametros::default()),
                Some(caminho) => std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não consegui ler '{}': {}", caminho, e))
                    .and_then(|texto| Parametros::de_json(&texto)),
            };
            match parametros.and_then(|p| simular(&p)) {
                Ok(r) => {
                    print!("{}", relatorio(&r));
                    ExitCode::SUCCESS
                }
                Err(msg) => erro(&msg),
            }
        }
        "grafico" => {
            let saida = resto
                .first()
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&saida, grafico_svg()) {
                Ok(()) => {
                    println!("curvas de erro gravadas em {}", saida);
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não consegui gravar '{}': {}", saida, e)),
            }
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        outro => erro(&format!(
            "comando desconhecido: '{}' (tente ara959 --help)",
            outro
        )),
    }
}

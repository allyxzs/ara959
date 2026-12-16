<p align="center">
  <img src="assets/demo.gif" width="820" alt="Laboratório de treino: braço robótico articulado persegue o alvo marcado no manequim, sob a luminária cirúrgica">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Braço robótico sobre manequim de treino com alvo circular, sob luminária">
</p>

<h1 align="center">ARA 959 — Cirurgia Robótica</h1>

<p align="center"><em>A mão anda três milímetros; a ponta, um. O tremor fica pelo caminho.</em></p>

<p align="center">
  <img src="assets/print.png" width="820" alt="Braço robótico de laboratório sobre manequim de treino, monitor com curvas de erro e console com escala, filtro e latência">
</p>

O **Cirurgia Robótica** estuda precisão cirúrgica assistida por robôs
**em simulação rotulada de pesquisa/treino**: uma mão fictícia segue um
círculo com **tremor** senoidal num console, e o braço simulado
replica o gesto dividido pela **escala de movimento**, com **filtro
passa-baixas anti-tremor** e **latência** de comando. O programa mede
o erro RMS e máximo **sem e com assistência** sobre o alvo do
**manequim de treino** — inclusive quando a latência alta faz a
assistência piorar o resultado, o que ele declara sem maquiagem. Tudo
**100% na sua máquina**, em Rust só com a biblioteca padrão.

> **Ressalva de saúde, explícita:** isto é um **modelo de brinquedo
> para pesquisa/treino**. O braço e o manequim são fictícios; nada
> aqui **opera ninguém, diagnostica, prescreve** ou substitui equipe
> cirúrgica, treinamento médico, avaliação clínica ou equipamento
> real. Nenhum número desta página é orientação médica.

É o agente **959** da família ARA (9xx — Inteligência & Pesquisa).

## A demonstração

`./bin/ara959 demo` simula 20 s a 200 Hz (4.000 amostras, data de
referência fixa 2026-12-16) com escala 3:1, filtro de 8 Hz, tremor de
0,35 mm a 9 Hz e latência de 10 ms — sempre os mesmos valores:

- **Erro RMS sem assistência: 0,3021 mm** (o tremor integral da mão).
- **Erro RMS com assistência: 0,1852 mm** — **redução de 38,7%**.
- **Erro máximo:** 0,3500 mm → 0,2505 mm.
- **Tremor residual teórico: 0,0775 mm**; custo da latência sobre o
  alvo em movimento: 0,0628 mm.

Suba a latência para 200 ms no console da página e o veredito inverte:
a assistência **piora** o erro — escala e filtro não compensam um
comando atrasado. É exatamente esse tipo de compromisso que a
simulação existe para mostrar.

<p align="center">
  <img src="assets/grafico.svg" width="820" alt="Gráfico SVG gerado pelo próprio código: curvas de erro ao longo do tempo sem e com assistência">
</p>

## Como rodar

Requer Rust (cargo); zero crates externas.

```sh
./bin/ara959 demo                            # simulação da demo
./bin/ara959 simular exemplo/cenario.json    # os seus parâmetros
./bin/ara959 grafico assets/grafico.svg      # curvas SVG da demo
./bin/ara959 serve                           # laboratório em 127.0.0.1:9590
./bin/ara959 --version
make check                                   # testes + gráfico byte a byte
```

Na página, os controles do console de treino (escala, filtro,
latência e tremor) recalculam a simulação e o braço persegue o alvo
do manequim com o tremor residual correspondente.

## Parâmetros

Veja `exemplo/cenario.json`; campos omitidos usam os da demo:

```json
{"escala": 3, "filtro_hz": 8, "tremor_mm": 0.35, "tremor_hz": 9,
 "latencia_ms": 10, "duracao_s": 20, "amostragem_hz": 200,
 "amplitude_mm": 20}
```

## API local (só 127.0.0.1:9590)

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara959","porta":9590,...}` |
| `GET /api/demo` | resultado completo da demo, com série de erro |
| `POST /api/simular` | simulação com os parâmetros enviados |

## Testes

```sh
cargo test   # 10 testes: núcleo, escala, filtro, latência,
             # gráfico determinístico e rotas da API/página
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1`, sem rede
externa, sem CDN, sem telemetria e sem dependências. Não há paciente,
prontuário nem dado de saúde envolvido — só um manequim fictício.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja `LICENSE`.

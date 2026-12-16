//! Núcleo do ARA 959: SIMULAÇÃO rotulada de precisão cirúrgica
//! assistida por robôs — escala de movimento, filtro de tremor e
//! latência sobre um manequim de treino fictício.
//!
//! Modelo de brinquedo para pesquisa/treino: uma mão fictícia segue um
//! círculo com tremor senoidal; o braço simulado replica o gesto
//! dividido pela escala, com filtro passa-baixas e atraso de latência.
//! Não opera ninguém, não diagnostica, não prescreve e não substitui
//! equipe cirúrgica nem equipamento médico real.

use std::f64::consts::PI;

pub const AVISO: &str = "SIMULAÇÃO rotulada de pesquisa/treino: braço robótico fictício \
sobre manequim de treino. Não opera ninguém, não diagnostica, não prescreve e não \
substitui equipe cirúrgica, treinamento médico nem equipamento real.";
pub const DATA_REFERENCIA: &str = "2026-12-16";
const FREQ_MOVIMENTO_HZ: f64 = 0.15; // volta lenta da mão no console fictício

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parametros {
    pub escala: f64,        // 3.0 = mão anda 3 mm, braço anda 1 mm
    pub filtro_hz: f64,     // corte do passa-baixas anti-tremor
    pub tremor_mm: f64,     // amplitude do tremor da mão fictícia
    pub tremor_hz: f64,     // frequência do tremor
    pub latencia_ms: f64,   // atraso console → braço
    pub duracao_s: f64,
    pub amostragem_hz: f64,
    pub amplitude_mm: f64,  // raio do círculo da mão no console
}

impl Default for Parametros {
    fn default() -> Self {
        Parametros {
            escala: 3.0,
            filtro_hz: 8.0,
            tremor_mm: 0.35,
            tremor_hz: 9.0,
            latencia_ms: 10.0,
            duracao_s: 20.0,
            amostragem_hz: 200.0,
            amplitude_mm: 20.0,
        }
    }
}

impl Parametros {
    pub fn validar(&self) -> Result<(), String> {
        let faixas = [
            ("escala", self.escala, 1.0, 10.0),
            ("filtro_hz", self.filtro_hz, 0.5, 30.0),
            ("tremor_mm", self.tremor_mm, 0.0, 2.0),
            ("tremor_hz", self.tremor_hz, 1.0, 20.0),
            ("latencia_ms", self.latencia_ms, 0.0, 300.0),
            ("duracao_s", self.duracao_s, 1.0, 120.0),
            ("amostragem_hz", self.amostragem_hz, 20.0, 1000.0),
            ("amplitude_mm", self.amplitude_mm, 1.0, 100.0),
        ];
        for (nome, valor, minimo, maximo) in faixas {
            if !valor.is_finite() || valor < minimo || valor > maximo {
                return Err(format!("'{nome}' fora de {minimo}–{maximo}: {valor}"));
            }
        }
        Ok(())
    }

    /// Lê parâmetros parciais de um texto JSON (arquivo ou corpo POST),
    /// sem crates: procura cada chave conhecida e o número após ':'.
    pub fn de_json(texto: &str) -> Result<Parametros, String> {
        let mut p = Parametros::default();
        let campos: [(&str, &mut f64); 8] = [
            ("escala", &mut p.escala),
            ("filtro_hz", &mut p.filtro_hz),
            ("tremor_mm", &mut p.tremor_mm),
            ("tremor_hz", &mut p.tremor_hz),
            ("latencia_ms", &mut p.latencia_ms),
            ("duracao_s", &mut p.duracao_s),
            ("amostragem_hz", &mut p.amostragem_hz),
            ("amplitude_mm", &mut p.amplitude_mm),
        ];
        for (nome, destino) in campos {
            if let Some(valor) = campo_numero(texto, nome) {
                *destino = valor;
            }
        }
        p.validar()?;
        Ok(p)
    }
}

fn campo_numero(texto: &str, chave: &str) -> Option<f64> {
    let padrao = format!("\"{chave}\"");
    let inicio = texto.find(&padrao)? + padrao.len();
    let resto = texto[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(resto.len());
    resto[..fim].parse::<f64>().ok()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub parametros: Parametros,
    pub erro_rms_sem_mm: f64,
    pub erro_rms_com_mm: f64,
    pub erro_max_sem_mm: f64,
    pub erro_max_com_mm: f64,
    pub reducao_pct: f64,
    pub tremor_residual_mm: f64,
    pub deslocamento_latencia_mm: f64,
    pub amostras: usize,
    /// (tempo_s, erro_sem_mm, erro_com_mm) amostrados p/ gráfico/página.
    pub serie: Vec<(f64, f64, f64)>,
    pub veredito: String,
}

/// Posição ideal da mão no console (círculo lento) no instante t.
fn alvo(p: &Parametros, t: f64) -> (f64, f64) {
    let ang = 2.0 * PI * FREQ_MOVIMENTO_HZ * t;
    (p.amplitude_mm * ang.cos(), p.amplitude_mm * ang.sin())
}

/// Mão fictícia = alvo + tremor senoidal (elíptico, 0,7 no eixo y).
fn mao(p: &Parametros, t: f64) -> (f64, f64) {
    let (x, y) = alvo(p, t);
    let fase = 2.0 * PI * p.tremor_hz * t;
    (x + p.tremor_mm * fase.sin(), y + 0.7 * p.tremor_mm * fase.cos())
}

pub fn simular(p: &Parametros) -> Result<Resultado, String> {
    p.validar()?;
    let dt = 1.0 / p.amostragem_hz;
    let amostras = (p.duracao_s * p.amostragem_hz).round() as usize;
    let latencia_s = p.latencia_ms / 1000.0;
    // Passa-baixas de 1ª ordem discretizado (exponencial exata).
    let alfa = 1.0 - (-2.0 * PI * p.filtro_hz * dt).exp();
    let (mut filtro_x, mut filtro_y) = mao(p, -latencia_s);

    let (mut soma_sem, mut soma_com) = (0.0, 0.0);
    let (mut max_sem, mut max_com) = (0.0_f64, 0.0_f64);
    let mut serie = Vec::new();
    let passo_serie = (amostras / 160).max(1);

    for i in 0..amostras {
        let t = i as f64 * dt;
        // Sem assistência: gesto 1:1, sem filtro — o erro é o tremor.
        let (mx, my) = mao(p, t);
        let (ax, ay) = alvo(p, t);
        let erro_sem = ((mx - ax).powi(2) + (my - ay).powi(2)).sqrt();
        // Com assistência: mão atrasada pela latência, filtrada e
        // dividida pela escala; compara com o alvo já escalado.
        let (hx, hy) = mao(p, t - latencia_s);
        filtro_x += alfa * (hx - filtro_x);
        filtro_y += alfa * (hy - filtro_y);
        let erro_com = ((filtro_x / p.escala - ax / p.escala).powi(2)
            + (filtro_y / p.escala - ay / p.escala).powi(2))
        .sqrt();

        soma_sem += erro_sem * erro_sem;
        soma_com += erro_com * erro_com;
        max_sem = max_sem.max(erro_sem);
        max_com = max_com.max(erro_com);
        if i % passo_serie == 0 {
            serie.push((arred(t, 2), arred(erro_sem, 4), arred(erro_com, 4)));
        }
    }

    let n = amostras as f64;
    let rms_sem = (soma_sem / n).sqrt();
    let rms_com = (soma_com / n).sqrt();
    let reducao = if rms_sem > 0.0 {
        100.0 * (1.0 - rms_com / rms_sem)
    } else {
        0.0
    };
    // Tremor residual teórico: atenuação do passa-baixas ÷ escala.
    let atenuacao = 1.0 / (1.0 + (p.tremor_hz / p.filtro_hz).powi(2)).sqrt();
    let tremor_residual = p.tremor_mm * atenuacao / p.escala;
    // Quanto o alvo escalado anda durante a latência.
    let velocidade_alvo = 2.0 * PI * FREQ_MOVIMENTO_HZ * p.amplitude_mm / p.escala;
    let deslocamento_latencia = velocidade_alvo * latencia_s;

    let veredito = if reducao >= 0.0 {
        format!(
            "No manequim simulado, escala {:.0}:1 + filtro de {:.0} Hz cortam o erro RMS \
             de {:.3} mm para {:.3} mm ({:.1}% a menos). Treino/pesquisa — não opera ninguém.",
            p.escala, p.filtro_hz, rms_sem, rms_com, reducao
        )
    } else {
        format!(
            "No manequim simulado, a assistência PIORA o erro RMS ({:.3} mm → {:.3} mm): \
             a latência de {:.0} ms cobra mais do que escala e filtro devolvem. \
             Treino/pesquisa — não opera ninguém.",
            rms_sem, rms_com, p.latencia_ms
        )
    };

    Ok(Resultado {
        parametros: *p,
        erro_rms_sem_mm: arred(rms_sem, 4),
        erro_rms_com_mm: arred(rms_com, 4),
        erro_max_sem_mm: arred(max_sem, 4),
        erro_max_com_mm: arred(max_com, 4),
        reducao_pct: arred(reducao, 1),
        tremor_residual_mm: arred(tremor_residual, 4),
        deslocamento_latencia_mm: arred(deslocamento_latencia, 4),
        amostras,
        serie,
        veredito,
    })
}

pub fn resultado_demo() -> Resultado {
    simular(&Parametros::default()).expect("parâmetros da demo são válidos")
}

pub fn arred(v: f64, casas: u32) -> f64 {
    let f = 10f64.powi(casas as i32);
    (v * f).round() / f
}

pub fn relatorio(r: &Resultado) -> String {
    let p = &r.parametros;
    format!(
        "ARA 959 — Cirurgia Robótica (braço de laboratório sobre manequim)\n\
         {AVISO}\n\
         data_referencia: {DATA_REFERENCIA} (fixa, demo determinística)\n\
         parametros: escala={:.0}:1 filtro={:.0}Hz tremor={:.2}mm@{:.0}Hz \
         latencia={:.0}ms duracao={:.0}s amostragem={:.0}Hz amplitude={:.0}mm\n\
         amostras: {}\n\
         erro_rms_sem_assistencia_mm: {:.4}\n\
         erro_rms_com_assistencia_mm: {:.4}\n\
         erro_max_sem_mm: {:.4}\n\
         erro_max_com_mm: {:.4}\n\
         reducao_pct: {:.1}\n\
         tremor_residual_teorico_mm: {:.4}\n\
         deslocamento_latencia_mm: {:.4}\n\
         veredito: {}\n",
        p.escala, p.filtro_hz, p.tremor_mm, p.tremor_hz, p.latencia_ms,
        p.duracao_s, p.amostragem_hz, p.amplitude_mm, r.amostras,
        r.erro_rms_sem_mm, r.erro_rms_com_mm, r.erro_max_sem_mm,
        r.erro_max_com_mm, r.reducao_pct, r.tremor_residual_mm,
        r.deslocamento_latencia_mm, r.veredito
    )
}

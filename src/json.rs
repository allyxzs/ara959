//! JSON mínimo escrito à mão (sem crates): serialização do resultado
//! da simulação para a API local.

use crate::precisao::{Resultado, AVISO, DATA_REFERENCIA};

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

pub fn resultado_json(r: &Resultado) -> String {
    let p = &r.parametros;
    let serie: Vec<String> = r
        .serie
        .iter()
        .map(|(t, sem, com)| format!("[{t:.2},{sem:.4},{com:.4}]"))
        .collect();
    format!(
        "{{\"simulacao\":true,\"aviso\":\"{}\",\"data_referencia\":\"{}\",\
         \"parametros\":{{\"escala\":{},\"filtro_hz\":{},\"tremor_mm\":{},\"tremor_hz\":{},\
         \"latencia_ms\":{},\"duracao_s\":{},\"amostragem_hz\":{},\"amplitude_mm\":{}}},\
         \"amostras\":{},\"erro_rms_sem_mm\":{:.4},\"erro_rms_com_mm\":{:.4},\
         \"erro_max_sem_mm\":{:.4},\"erro_max_com_mm\":{:.4},\"reducao_pct\":{:.1},\
         \"tremor_residual_mm\":{:.4},\"deslocamento_latencia_mm\":{:.4},\
         \"serie\":[{}],\"veredito\":\"{}\"}}",
        escapar(AVISO),
        DATA_REFERENCIA,
        p.escala,
        p.filtro_hz,
        p.tremor_mm,
        p.tremor_hz,
        p.latencia_ms,
        p.duracao_s,
        p.amostragem_hz,
        p.amplitude_mm,
        r.amostras,
        r.erro_rms_sem_mm,
        r.erro_rms_com_mm,
        r.erro_max_sem_mm,
        r.erro_max_com_mm,
        r.reducao_pct,
        r.tremor_residual_mm,
        r.deslocamento_latencia_mm,
        serie.join(","),
        escapar(&r.veredito)
    )
}

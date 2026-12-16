use ara959::grafico::grafico_svg;
use ara959::precisao::{resultado_demo, simular, Parametros, AVISO};
use ara959::web::rotear;

#[test]
fn demo_valores_fixos_e_ressalva() {
    let r = resultado_demo();
    assert!(AVISO.contains("Não opera ninguém"));
    assert_eq!(r.amostras, 4000);
    assert_eq!(r.erro_rms_sem_mm, 0.3021);
    assert_eq!(r.erro_rms_com_mm, 0.1852);
    assert_eq!(r.reducao_pct, 38.7);
    assert!(r.veredito.contains("não opera ninguém"));
}

#[test]
fn deterministico() {
    assert_eq!(resultado_demo(), resultado_demo());
    assert_eq!(grafico_svg(), grafico_svg());
}

#[test]
fn escala_maior_reduz_tremor_residual() {
    let base = simular(&Parametros::default()).unwrap();
    let mut p = Parametros::default();
    p.escala = 6.0;
    let maior = simular(&p).unwrap();
    assert!(maior.tremor_residual_mm < base.tremor_residual_mm);
    assert!(maior.erro_rms_com_mm < base.erro_rms_com_mm);
}

#[test]
fn filtro_mais_fechado_atenua_mais_tremor() {
    let mut p = Parametros::default();
    p.filtro_hz = 3.0;
    let fechado = simular(&p).unwrap();
    let demo = resultado_demo();
    assert!(fechado.tremor_residual_mm < demo.tremor_residual_mm);
}

#[test]
fn latencia_alta_piora_o_erro() {
    let mut p = Parametros::default();
    p.latencia_ms = 200.0;
    let lenta = simular(&p).unwrap();
    assert!(lenta.erro_rms_com_mm > resultado_demo().erro_rms_com_mm);
    assert!(lenta.deslocamento_latencia_mm > resultado_demo().deslocamento_latencia_mm);
    assert!(lenta.reducao_pct < 0.0);
    assert!(lenta.veredito.contains("PIORA"));
}

#[test]
fn sem_tremor_sem_erro_sem_assistencia() {
    let mut p = Parametros::default();
    p.tremor_mm = 0.0;
    let r = simular(&p).unwrap();
    assert_eq!(r.erro_rms_sem_mm, 0.0);
    assert_eq!(r.tremor_residual_mm, 0.0);
}

#[test]
fn validacao_e_json_parcial() {
    let mut p = Parametros::default();
    p.escala = 50.0;
    assert!(simular(&p).is_err());
    let lido = Parametros::de_json("{\"escala\": 5, \"latencia_ms\": 40}").unwrap();
    assert_eq!(lido.escala, 5.0);
    assert_eq!(lido.latencia_ms, 40.0);
    assert_eq!(lido.filtro_hz, Parametros::default().filtro_hz);
    assert!(Parametros::de_json("{\"escala\": 99}").is_err());
}

#[test]
fn grafico_mostra_curvas_e_ressalva() {
    let svg = grafico_svg();
    assert!(svg.contains("<svg"));
    assert!(svg.contains("38.7% a menos"));
    assert!(svg.contains("não opera ninguém"));
}

#[test]
fn rotas_da_api() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara959\""));
    assert!(corpo.contains("\"porta\":9590"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"simulacao\":true"));
    assert!(corpo.contains("Não opera ninguém"));

    let (status, _, corpo) = rotear("POST", "/api/simular", "{\"latencia_ms\": 200}");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("PIORA"));

    let (status, _, _) = rotear("POST", "/api/simular", "{\"escala\": 99}");
    assert_eq!(status, "400 Bad Request");
    let (status, _, _) = rotear("GET", "/api/nada", "");
    assert_eq!(status, "404 Not Found");
    let (status, _, _) = rotear("POST", "/api/demo", "");
    assert_eq!(status, "405 Method Not Allowed");
}

#[test]
fn pagina_e_laboratorio_com_manequim_e_ressalva() {
    let (status, tipo, html) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("text/html"));
    assert!(html.contains("manequim de treino"));
    assert!(html.contains("Não opera ninguém"));
    assert!(html.contains("127.0.0.1:9590"));
}

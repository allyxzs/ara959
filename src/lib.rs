//! ARA 959 · Cirurgia Robótica — precisão cirúrgica assistida por
//! robôs em SIMULAÇÃO rotulada de pesquisa/treino, 100% local.
//!
//! Escala de movimento, filtro de tremor e latência sobre um manequim
//! fictício. Não opera ninguém. Só stdlib: nenhuma crate externa,
//! nenhuma rede (o servidor escuta apenas em 127.0.0.1).

pub mod grafico;
pub mod json;
pub mod precisao;
pub mod web;

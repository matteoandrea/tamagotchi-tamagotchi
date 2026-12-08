// Ajudas compartilhadas pelos testes. Nenhum teste espera tempo de verdade: cada
// um parte de um instante-base e soma `Duration` a ele.
#![allow(dead_code)] // cada arquivo de teste usa só parte destas ajudas

use std::time::{Duration, Instant};

pub const MIN: u64 = 60; // 1 minuto = 60 segundos
pub const HOUR: u64 = 3600; // 1 hora = 60 min = 3 600 segundos

// Quanto tempo cada status leva para perder pontos (decaimento linear):
//
//   status | perde 20 pontos a cada | em segundos | ou seja, 1 ponto a cada
//   -------+------------------------+-------------+------------------------
//    💗    | 6 h                    | 21 600 s    | 1 080 s  (18 min)
//    ⚡    | 8 h                    | 28 800 s    | 1 440 s  (24 min)
//    🔥    | 2,5 h                  |  9 000 s    |   450 s  (7,5 min)

/// 2,5 horas = 2,5 × 3 600 = 9 000 s: o tempo para o 🔥 perder 20 pontos.
pub const TWO_AND_A_HALF_HOURS: u64 = 9000;
/// 1 080 s = 18 min: o tempo para o 💗 perder 1 ponto (21 600 s ÷ 20).
pub const ONE_LOVE_POINT: u64 = 1080;

/// Instante `secs` segundos depois de `base`.
pub fn at(base: Instant, secs: u64) -> Instant {
    base + Duration::from_secs(secs)
}

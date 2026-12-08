use std::time::{Duration, Instant};

/// Pontos máximos de um status.
pub const MAX_POINTS: u8 = 100;
/// Pontos que um status perde a cada período de decaimento (o antigo "1 nível").
const POINTS_LOST_PER_PERIOD: u64 = 20;
const INITIAL_POINTS: u8 = 50;

/// Um status (⚡, 🔥 ou 💗): pontos de 0 a 100 guardados junto com o instante em
/// que valiam. O valor "de agora" é calculado a partir do tempo decorrido, sem
/// timer rodando.
pub struct Status {
    /// Pontos no instante `latest_update`. Para o valor atual, use `points_at`.
    pub points: u8,
    pub latest_update: Instant,
    /// Segundos que o status leva para perder 20 pontos.
    decay_period_secs: u64,
}

impl Status {
    pub(crate) fn new(now: Instant, decay_period_secs: u64) -> Self {
        Self {
            points: INITIAL_POINTS,
            latest_update: now,
            decay_period_secs,
        }
    }

    /// Pontos inteiros perdidos desde `latest_update` até `now`.
    fn lost_points(&self, now: Instant) -> u64 {
        // `saturating_duration_since`: se o relógio voltar, o tempo decorrido é 0.
        let elapsed = now.saturating_duration_since(self.latest_update).as_secs();
        elapsed.saturating_mul(POINTS_LOST_PER_PERIOD) / self.decay_period_secs
    }

    /// Pontos que o status tem em `now`, já com o decaimento.
    /// Só lê: pode ser chamado em qualquer ordem e quantas vezes quiser.
    pub fn points_at(&self, now: Instant) -> u8 {
        u64::from(self.points).saturating_sub(self.lost_points(now)) as u8
    }

    /// Passa a valer `points` (no máximo 100) a partir de `now`, recomeçando o
    /// decaimento do zero. Use quando o valor é *trocado* (o dono ajusta o status).
    pub(crate) fn set(&mut self, points: u8, now: Instant) {
        self.points = points.min(MAX_POINTS);
        self.latest_update = now;
    }

    /// Soma `extra` pontos ao valor de agora (já decaído), no máximo 100.
    ///
    /// Diferente de `set`, o relógio NÃO volta para `now`: ele só avança o tempo
    /// dos pontos inteiros que acabaram de ser descontados. O que sobrou (a fração
    /// de ponto que ainda não completou) continua contando.
    pub(crate) fn add(&mut self, extra: u8, now: Instant) {
        let lost = self.lost_points(now);
        self.points = self.points_at(now).saturating_add(extra).min(MAX_POINTS);
        let counted_secs = lost * self.decay_period_secs / POINTS_LOST_PER_PERIOD;
        self.latest_update += Duration::from_secs(counted_secs);
    }
}

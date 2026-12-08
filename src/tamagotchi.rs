use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::status::Status;

/// Carinhos aceitos por minuto; acima disso são recusados (anti-spam).
pub const PET_LIMIT_PER_MINUTE: u32 = 10;
const PET_POINTS: u8 = 2;
const PET_WINDOW: Duration = Duration::from_secs(60);

// Tempo para cada status perder 20 pontos.
const ENERGY_DECAY_SECS: u64 = 8 * 3600;
const FIRE_DECAY_SECS: u64 = 9000; // 2,5 h
const LOVE_DECAY_SECS: u64 = 6 * 3600;

/// O estado do bichinho. Ele nunca lê o relógio: quem chama passa `now`
/// (o firmware passa o horário real, os testes passam o horário que quiserem).
pub struct Tamagotchi {
    pub energy: Status,
    pub fire: Status,
    pub love: Status,
    /// Instantes dos carinhos aceitos no último minuto, do mais antigo ao mais novo.
    recent_pets: VecDeque<Instant>,
}

impl Tamagotchi {
    pub fn new(now: Instant) -> Self {
        Self {
            energy: Status::new(now, ENERGY_DECAY_SECS),
            fire: Status::new(now, FIRE_DECAY_SECS),
            love: Status::new(now, LOVE_DECAY_SECS),
            recent_pets: VecDeque::new(),
        }
    }

    pub fn set_energy(&mut self, points: u8, now: Instant) {
        self.energy.set(points, now);
    }

    pub fn set_fire(&mut self, points: u8, now: Instant) {
        self.fire.set(points, now);
    }

    pub fn set_love(&mut self, points: u8, now: Instant) {
        self.love.set(points, now);
    }

    /// Faz carinho: +2 pontos de 💗. Devolve `false` (e não soma nada) se o
    /// limite por minuto já foi atingido.
    pub fn pet(&mut self, now: Instant) -> bool {
        // Esquece os carinhos que já saíram da janela de 1 minuto.
        while let Some(&oldest) = self.recent_pets.front() {
            if now.saturating_duration_since(oldest) >= PET_WINDOW {
                self.recent_pets.pop_front();
            } else {
                break;
            }
        }
        if self.recent_pets.len() >= PET_LIMIT_PER_MINUTE as usize {
            return false;
        }
        self.recent_pets.push_back(now);
        // O carinho soma em cima do valor já decaído, sem zerar o decaimento.
        self.love.add(PET_POINTS, now);
        true
    }
}

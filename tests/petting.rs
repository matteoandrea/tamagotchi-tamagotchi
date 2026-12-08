// Carinho: +2 pontos de 💗, teto de 100, limite por minuto e interação com o
// decaimento. Tabela de tempos em `common/mod.rs`.

mod common;

use std::time::Instant;

use common::{HOUR, MIN, at};
use tamagotchi::{PET_LIMIT_PER_MINUTE, Tamagotchi};

#[test]
fn one_pet_adds_2_points() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    assert!(pet.pet(t0));
    assert_eq!(pet.love.points_at(t0), 52);
}

#[test]
fn petting_does_not_touch_the_other_statuses() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    pet.pet(t0);
    assert_eq!(pet.energy.points_at(t0), 50);
    assert_eq!(pet.fire.points_at(t0), 50);
}

#[test]
fn each_accepted_pet_adds_2_points() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    // todos no mesmo instante, sem tempo para decair: 50 + 2 por carinho
    let n = PET_LIMIT_PER_MINUTE.min(10);
    for _ in 0..n {
        assert!(pet.pet(t0));
    }
    assert_eq!(pet.love.points_at(t0), 50 + 2 * n as u8);
}

#[test]
fn love_never_goes_above_100_points() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    let mut last = t0;
    for i in 0..200 {
        // um carinho a cada 2 min: cada um cai numa janela de minuto diferente,
        // então o limite não atrapalha (200 carinhos = 400 min = 6 h 40 min)
        last = at(t0, i * 2 * MIN);
        pet.pet(last);
    }
    assert_eq!(pet.love.points_at(last), 100);
}

#[test]
fn the_per_minute_limit_makes_sense() {
    // o valor é uma constante, então a checagem acontece na compilação
    const { assert!(PET_LIMIT_PER_MINUTE >= 1) };
}

#[test]
fn accepts_pets_up_to_the_limit_and_refuses_the_excess() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    let now = at(t0, 1000); // 1 000 s = 16 min 40 s depois do nascimento
    for _ in 0..PET_LIMIT_PER_MINUTE {
        assert!(pet.pet(now));
    }
    assert!(!pet.pet(now));
}

#[test]
fn a_refused_pet_adds_no_points() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    let now = at(t0, 1000);
    for _ in 0..PET_LIMIT_PER_MINUTE {
        pet.pet(now);
    }
    let before = pet.love.points_at(now);
    assert!(!pet.pet(now));
    assert_eq!(pet.love.points_at(now), before);
}

#[test]
fn after_two_minutes_the_limit_frees_up_again() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    let now = at(t0, 1000);
    for _ in 0..PET_LIMIT_PER_MINUTE {
        pet.pet(now);
    }
    assert!(!pet.pet(now));
    // 2 min = 120 s depois: os carinhos de `now` já saíram da janela de 60 s
    assert!(pet.pet(at(now, 2 * MIN)));
}

#[test]
fn a_pet_starts_from_the_already_decayed_value() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    let now = at(t0, 6 * HOUR); // 21 600 s depois do nascimento
    // aos 6 h o 💗 já caiu de 50 para 30; o carinho soma 2 em cima disso (e não em 50)
    assert!(pet.pet(now));
    assert_eq!(pet.love.points_at(now), 32);
}

#[test]
fn after_a_pet_decay_continues_from_there() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    pet.pet(at(t0, 6 * HOUR)); // 32 pontos às 6 h
    // mais 6 h (21 600 s) => mais 20 perdidos => 32 - 20 = 12
    assert_eq!(pet.love.points_at(at(t0, 12 * HOUR)), 12);
}

#[test]
fn a_pet_does_not_throw_away_the_decay_that_has_not_become_a_point_yet() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    // aos 600 s (10 min) ainda não caiu nenhum ponto inteiro (1 ponto = 1 080 s)
    pet.pet(at(t0, 10 * MIN)); // 50 + 2 = 52
    // aos 1 080 s (18 min) já se passou 1 ponto desde o NASCIMENTO: 52 - 1 = 51.
    // Se o carinho zerasse a contagem, só teriam passado 480 s e o 💗 seguiria em 52.
    assert_eq!(pet.love.points_at(at(t0, 1080)), 51);
}

#[test]
fn frequent_pets_do_not_stop_the_decay() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    // 9 carinhos, um a cada 10 min, até 90 min = 5 400 s:
    //   ganhou 9 × 2 = 18 pontos
    //   perdeu 5 400 × 20 ÷ 21 600 = 5 pontos (mesmo com os carinhos no meio)
    //   50 + 18 - 5 = 63  (se o decaimento parasse a cada carinho, daria 68)
    let mut last = t0;
    for i in 1..=9 {
        last = at(t0, i * 10 * MIN);
        assert!(pet.pet(last));
    }
    assert_eq!(pet.love.points_at(last), 63);
}

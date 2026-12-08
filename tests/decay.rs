// Decaimento: cada status perde 20 pontos a cada período (💗 6 h, ⚡ 8 h, 🔥 2,5 h),
// de forma linear e em pontos inteiros, calculado a partir do tempo decorrido.
//
// Conta usada nos comentários:  pontos perdidos = segundos decorridos × 20 ÷ período
// (divisão inteira: 11,9 vira 11). A tabela de períodos está em `common/mod.rs`.
// Os valores de `at(t0, ...)` são segundos depois de t0, o instante de nascimento.

mod common;

use std::time::Instant;

use common::{HOUR, ONE_LOVE_POINT, TWO_AND_A_HALF_HOURS, at};
use tamagotchi::Tamagotchi;

#[test]
fn does_not_decay_while_no_time_passes() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    // 0 s decorridos => 0 pontos perdidos
    assert_eq!(pet.love.points_at(t0), 50);
    assert_eq!(pet.energy.points_at(t0), 50);
    assert_eq!(pet.fire.points_at(t0), 50);
}

#[test]
fn love_loses_20_points_every_6_hours() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    // 6 h = 21 600 s  => 21 600 × 20 ÷ 21 600 = 20 perdidos => 50 - 20 = 30
    assert_eq!(pet.love.points_at(at(t0, 6 * HOUR)), 30);
    // 12 h = 43 200 s => 43 200 × 20 ÷ 21 600 = 40 perdidos => 50 - 40 = 10
    assert_eq!(pet.love.points_at(at(t0, 12 * HOUR)), 10);
}

#[test]
fn energy_loses_20_points_every_8_hours() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    // 8 h = 28 800 s => 28 800 × 20 ÷ 28 800 = 20 perdidos => 50 - 20 = 30
    assert_eq!(pet.energy.points_at(at(t0, 8 * HOUR)), 30);
}

#[test]
fn fire_loses_20_points_every_two_and_a_half_hours() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    // 2,5 h = 9 000 s => 9 000 × 20 ÷ 9 000 = 20 perdidos => 50 - 20 = 30
    assert_eq!(pet.fire.points_at(at(t0, TWO_AND_A_HALF_HOURS)), 30);
}

#[test]
fn each_status_decays_at_its_own_pace() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    let now = at(t0, 6 * HOUR); // 6 h = 21 600 s depois do nascimento
    // 💗: 21 600 × 20 ÷ 21 600 = 20 perdidos => 50 - 20 = 30
    assert_eq!(pet.love.points_at(now), 30);
    // ⚡: 21 600 × 20 ÷ 28 800 = 15 perdidos => 50 - 15 = 35
    assert_eq!(pet.energy.points_at(now), 35);
    // 🔥: 21 600 × 20 ÷ 9 000 = 48 perdidos => 50 - 48 = 2
    assert_eq!(pet.fire.points_at(now), 2);
}

#[test]
fn nothing_goes_below_0_points() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    // 1 000 h = 41 dias e 16 h: perderia centenas de pontos, mas o piso é 0
    let much_later = at(t0, 1000 * HOUR);
    for status in [&pet.energy, &pet.fire, &pet.love] {
        assert_eq!(status.points_at(much_later), 0);
    }
}

#[test]
fn half_a_period_of_decay_costs_10_points() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    // 3 h = 10 800 s (metade de 6 h) => 10 800 × 20 ÷ 21 600 = 10 perdidos => 40
    assert_eq!(pet.love.points_at(at(t0, 3 * HOUR)), 40);
}

#[test]
fn decay_is_counted_in_whole_points() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    // 3 h + 1 080 s = 3 h 18 min = 11 880 s
    // => 11 880 × 20 ÷ 21 600 = 11 perdidos => 50 - 11 = 39
    // (1 080 s é exatamente o tempo de 1 ponto de 💗, então não há fração aqui)
    assert_eq!(pet.love.points_at(at(t0, 3 * HOUR + ONE_LOVE_POINT)), 39);
}

#[test]
fn reading_does_not_change_state_nor_depend_on_order() {
    // `pet` não é `mut`: consultar só precisa de `&self`.
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    // consulta primeiro o futuro distante (12 h), depois um instante anterior (6 h):
    assert_eq!(pet.love.points_at(at(t0, 12 * HOUR)), 10);
    assert_eq!(pet.love.points_at(at(t0, 6 * HOUR)), 30);
    assert_eq!(pet.love.points_at(t0), 50);
    assert_eq!(pet.love.points, 50); // o valor guardado não mexeu
}

#[test]
fn setting_restarts_the_decay_of_that_status() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    let set_at = at(t0, 10 * HOUR); // 🔥 ajustado 10 h depois do nascimento
    pet.set_fire(90, set_at);
    assert_eq!(pet.fire.points_at(set_at), 90);
    // 2,5 h depois do ajuste = 9 000 s => 20 perdidos => 90 - 20 = 70
    assert_eq!(pet.fire.points_at(at(set_at, TWO_AND_A_HALF_HOURS)), 70);
}

#[test]
fn setting_one_status_does_not_restart_the_others() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    pet.set_fire(90, at(t0, 10 * HOUR));
    // ⚡ segue decaindo desde o nascimento:
    // 16 h = 57 600 s => 57 600 × 20 ÷ 28 800 = 40 perdidos => 50 - 40 = 10
    assert_eq!(pet.energy.points_at(at(t0, 16 * HOUR)), 10);
    // 💗 também: 12 h = 43 200 s => 43 200 × 20 ÷ 21 600 = 40 perdidos => 10
    assert_eq!(pet.love.points_at(at(t0, 12 * HOUR)), 10);
}

#[test]
fn a_clock_going_backwards_neither_panics_nor_rejuvenates() {
    let t0 = Instant::now();
    // nasce 1 000 s (16 min 40 s) depois de t0; consultar em t0 é "antes de nascer"
    let pet = Tamagotchi::new(at(t0, 1000));
    for status in [&pet.energy, &pet.fire, &pet.love] {
        assert_eq!(status.points_at(t0), 50);
    }
}

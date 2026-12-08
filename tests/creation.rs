// Nascimento e ajuste de pontos pelo dono. Só pontos de 0 a 100: o "nível" 1–5
// é visual e vive fora da lógica.

mod common;

use std::time::Instant;

use common::{HOUR, at};
use tamagotchi::{MAX_POINTS, Tamagotchi};

#[test]
fn is_born_with_50_points_in_every_status() {
    let pet = Tamagotchi::new(Instant::now());
    assert_eq!(pet.energy.points, 50);
    assert_eq!(pet.fire.points, 50);
    assert_eq!(pet.love.points, 50);
}

#[test]
fn the_three_statuses_are_born_at_the_same_instant() {
    let t0 = Instant::now();
    let pet = Tamagotchi::new(t0);
    assert_eq!(pet.energy.latest_update, t0);
    assert_eq!(pet.fire.latest_update, t0);
    assert_eq!(pet.love.latest_update, t0);
}

#[test]
fn set_energy_changes_only_energy() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    pet.set_energy(100, t0);
    assert_eq!(pet.energy.points, 100);
    assert_eq!(pet.fire.points, 50);
    assert_eq!(pet.love.points, 50);
}

#[test]
fn set_fire_changes_only_fire() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    pet.set_fire(10, t0);
    assert_eq!(pet.fire.points, 10);
    assert_eq!(pet.energy.points, 50);
    assert_eq!(pet.love.points, 50);
}

#[test]
fn set_love_changes_only_love() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    pet.set_love(70, t0);
    assert_eq!(pet.love.points, 70);
    assert_eq!(pet.energy.points, 50);
    assert_eq!(pet.fire.points, 50);
}

#[test]
fn setting_above_the_maximum_is_capped_at_100() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    pet.set_energy(MAX_POINTS + 50, t0);
    assert_eq!(pet.energy.points, 100);
}

#[test]
fn setting_a_status_updates_only_its_own_clock() {
    let t0 = Instant::now();
    let mut pet = Tamagotchi::new(t0);
    let later = at(t0, 10 * HOUR); // 10 h depois do nascimento

    pet.set_energy(80, later);
    assert_eq!(pet.energy.latest_update, later);
    assert_eq!(pet.fire.latest_update, t0);
    assert_eq!(pet.love.latest_update, t0);

    pet.set_fire(80, later);
    assert_eq!(pet.fire.latest_update, later);
    assert_eq!(pet.love.latest_update, t0);

    pet.set_love(80, later);
    assert_eq!(pet.love.latest_update, later);
}

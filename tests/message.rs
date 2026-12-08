// Mensagens entre os amuletos: ida e volta, recusa de dados ruins (sempre `Err`,
// nunca `panic`) e a conversão do horário do calendário para `Instant`.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tamagotchi::PET_LIMIT_PER_MINUTE;
use tamagotchi::message::{
    Gesture, MessageError, PROTOCOL_VERSION, PetMessage, StateMessage, StatusReading, instant_of,
};

fn at(secs: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

fn reading(points: u8, secs: u64) -> StatusReading {
    StatusReading {
        points,
        at: at(secs),
    }
}

fn sample_state() -> StateMessage {
    StateMessage::new(
        reading(80, 1_800_000_000),
        reading(30, 1_800_000_100),
        reading(100, 1_800_000_200),
    )
}

// Monta o JSON de um estado "à mão", para poder estragá-lo de propósito.
fn state_json(version: u8, energy: u8, fire: u8, love: u8) -> String {
    let t = r#"{"secs_since_epoch":1800000000,"nanos_since_epoch":0}"#;
    format!(
        r#"{{"version":{version},"energy":{{"points":{energy},"at":{t}}},"fire":{{"points":{fire},"at":{t}}},"love":{{"points":{love},"at":{t}}}}}"#
    )
}

fn pet_json(version: u8, count: &str, gesture: &str) -> String {
    format!(
        r#"{{"version":{version},"count":{count},"gesture":"{gesture}","sent_at":{{"secs_since_epoch":1800000000,"nanos_since_epoch":0}}}}"#
    )
}

// ---------- ida e volta ----------

#[test]
fn a_state_message_survives_the_round_trip() {
    let original = sample_state();
    let text = original.encode().unwrap();
    assert_eq!(StateMessage::decode(&text).unwrap(), original);
}

#[test]
fn a_pet_message_survives_the_round_trip_for_every_gesture() {
    for gesture in [Gesture::Scratch, Gesture::Hug, Gesture::Kiss] {
        let original = PetMessage::new(3, gesture, at(1_800_000_000));
        let text = original.encode().unwrap();
        assert_eq!(PetMessage::decode(&text).unwrap(), original);
    }
}

#[test]
fn the_wire_format_names_the_gesture_in_snake_case() {
    let text = PetMessage::new(1, Gesture::Hug, at(1)).encode().unwrap();
    assert!(text.contains(r#""gesture":"hug""#), "got: {text}");
}

#[test]
fn every_message_carries_the_current_version() {
    assert_eq!(sample_state().version, PROTOCOL_VERSION);
    assert_eq!(
        PetMessage::new(1, Gesture::Kiss, at(1)).version,
        PROTOCOL_VERSION
    );
}

#[test]
fn a_known_good_json_is_accepted() {
    // protege contra mudar o formato sem querer: este texto precisa continuar valendo
    let state = StateMessage::decode(&state_json(PROTOCOL_VERSION, 80, 30, 100)).unwrap();
    assert_eq!(state.energy.points, 80);
    assert_eq!(state.love.points, 100);
}

// ---------- JSON ruim ----------

#[test]
fn broken_json_is_an_error() {
    for text in ["", "{", "null", "[]", "banana", r#"{"version":1"#, "\u{0}"] {
        assert!(
            matches!(StateMessage::decode(text), Err(MessageError::Malformed(_))),
            "state: {text:?}"
        );
        assert!(
            matches!(PetMessage::decode(text), Err(MessageError::Malformed(_))),
            "pet: {text:?}"
        );
    }
}

#[test]
fn an_unknown_version_is_refused() {
    let text = state_json(PROTOCOL_VERSION + 1, 50, 50, 50);
    assert!(matches!(
        StateMessage::decode(&text),
        Err(MessageError::UnsupportedVersion(v)) if v == PROTOCOL_VERSION + 1
    ));
    let text = pet_json(0, "1", "hug");
    assert!(matches!(
        PetMessage::decode(&text),
        Err(MessageError::UnsupportedVersion(0))
    ));
}

#[test]
fn a_future_version_with_different_fields_is_reported_as_a_version_problem() {
    // um firmware novo mudou o formato: o erro certo é "não conheço esta versão",
    // e não "campo faltando"
    let text = r#"{"version":2,"hearts":[1,2,3]}"#;
    assert!(matches!(
        StateMessage::decode(text),
        Err(MessageError::UnsupportedVersion(2))
    ));
    assert!(matches!(
        PetMessage::decode(text),
        Err(MessageError::UnsupportedVersion(2))
    ));
}

#[test]
fn a_missing_field_is_an_error() {
    let no_love = r#"{"version":1,"energy":{"points":1,"at":{"secs_since_epoch":1,"nanos_since_epoch":0}},"fire":{"points":1,"at":{"secs_since_epoch":1,"nanos_since_epoch":0}}}"#;
    assert!(matches!(
        StateMessage::decode(no_love),
        Err(MessageError::Malformed(_))
    ));
    let no_gesture =
        r#"{"version":1,"count":1,"sent_at":{"secs_since_epoch":1,"nanos_since_epoch":0}}"#;
    assert!(matches!(
        PetMessage::decode(no_gesture),
        Err(MessageError::Malformed(_))
    ));
    let no_version = r#"{"count":1,"gesture":"hug"}"#;
    assert!(matches!(
        PetMessage::decode(no_version),
        Err(MessageError::Malformed(_))
    ));
}

#[test]
fn an_unknown_gesture_is_an_error() {
    let text = pet_json(PROTOCOL_VERSION, "1", "high_five");
    assert!(matches!(
        PetMessage::decode(&text),
        Err(MessageError::Malformed(_))
    ));
}

#[test]
fn a_field_with_the_wrong_type_is_an_error() {
    let text =
        state_json(PROTOCOL_VERSION, 50, 50, 50).replace(r#""points":50"#, r#""points":"muito""#);
    assert!(matches!(
        StateMessage::decode(&text),
        Err(MessageError::Malformed(_))
    ));
}

// ---------- valores fora do limite ----------

#[test]
fn points_above_100_are_refused_in_each_status() {
    for (e, f, l) in [(101, 0, 0), (0, 101, 0), (0, 0, 101), (255, 255, 255)] {
        let text = state_json(PROTOCOL_VERSION, e, f, l);
        assert!(
            matches!(
                StateMessage::decode(&text),
                Err(MessageError::PointsOutOfRange(_))
            ),
            "{e}/{f}/{l}"
        );
    }
}

#[test]
fn points_that_do_not_even_fit_a_u8_are_refused_by_the_parser() {
    let text = state_json(PROTOCOL_VERSION, 50, 50, 50)
        .replace(r#""points":50"#, r#""points":4000000000"#);
    assert!(matches!(
        StateMessage::decode(&text),
        Err(MessageError::Malformed(_))
    ));
}

#[test]
fn exactly_100_points_is_fine() {
    assert!(StateMessage::decode(&state_json(PROTOCOL_VERSION, 100, 100, 100)).is_ok());
}

#[test]
fn a_pet_count_of_zero_is_refused() {
    let text = pet_json(PROTOCOL_VERSION, "0", "hug");
    assert!(matches!(
        PetMessage::decode(&text),
        Err(MessageError::InvalidPetCount(0))
    ));
}

#[test]
fn a_pet_count_above_the_per_minute_limit_is_refused() {
    let over = (PET_LIMIT_PER_MINUTE + 1).to_string();
    let text = pet_json(PROTOCOL_VERSION, &over, "kiss");
    assert!(matches!(
        PetMessage::decode(&text),
        Err(MessageError::InvalidPetCount(_))
    ));
}

#[test]
fn the_pet_limit_itself_is_accepted() {
    let limit = PET_LIMIT_PER_MINUTE.to_string();
    assert!(PetMessage::decode(&pet_json(PROTOCOL_VERSION, &limit, "kiss")).is_ok());
}

#[test]
fn a_gigantic_or_negative_pet_count_is_an_error_not_a_panic() {
    for count in ["4000000000", "-1", "1.5", "1e9", "null"] {
        let text = pet_json(PROTOCOL_VERSION, count, "hug");
        assert!(PetMessage::decode(&text).is_err(), "count {count}");
    }
}

// ---------- não enviar lixo ----------

#[test]
fn encoding_refuses_invalid_messages_too() {
    let mut bad = sample_state();
    bad.love.points = 101;
    assert!(matches!(
        bad.encode(),
        Err(MessageError::PointsOutOfRange(101))
    ));

    assert!(matches!(
        PetMessage::new(0, Gesture::Hug, at(1)).encode(),
        Err(MessageError::InvalidPetCount(0))
    ));

    let mut old = PetMessage::new(1, Gesture::Hug, at(1));
    old.version = 9;
    assert!(matches!(
        old.encode(),
        Err(MessageError::UnsupportedVersion(9))
    ));
}

#[test]
fn a_time_before_the_epoch_cannot_be_encoded_and_is_an_error_not_a_panic() {
    let before_epoch = UNIX_EPOCH - Duration::from_secs(1);
    let msg = PetMessage::new(1, Gesture::Hug, before_epoch);
    assert!(matches!(msg.encode(), Err(MessageError::Malformed(_))));
}

// ---------- horário do calendário -> Instant ----------

#[test]
fn a_message_sent_5_minutes_ago_becomes_an_instant_5_minutes_ago() {
    let base = Instant::now();
    let now = base + Duration::from_secs(3600);
    let converted = instant_of(at(1_000), at(1_000 + 5 * 60), now).unwrap();
    assert_eq!(now.duration_since(converted), Duration::from_secs(5 * 60));
}

#[test]
fn a_message_sent_right_now_becomes_now() {
    let now = Instant::now();
    assert_eq!(instant_of(at(1_000), at(1_000), now), Some(now));
}

#[test]
fn a_message_from_the_future_is_treated_as_sent_now() {
    // o relógio do outro está 5 min adiantado em relação ao meu
    let now = Instant::now();
    assert_eq!(instant_of(at(1_000 + 5 * 60), at(1_000), now), Some(now));
}

#[test]
fn the_converted_instant_feeds_the_core_correctly() {
    // 💗 a 80 pontos há 36 min: perdeu 2 pontos (1 a cada 18 min) -> 78 agora
    use tamagotchi::Tamagotchi;
    let t0 = Instant::now();
    let now = t0 + Duration::from_secs(10 * 3600);
    let mut remote = Tamagotchi::new(t0);
    let sent_at_instant = instant_of(at(1_000), at(1_000 + 36 * 60), now).unwrap();
    // `Status::set` é pub(crate): aqui usamos a API pública `set_love` com o instante convertido
    remote.set_love(80, sent_at_instant);
    assert_eq!(remote.love.points_at(now), 78);
}

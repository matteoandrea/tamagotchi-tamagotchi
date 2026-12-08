//! Mensagens que viajam entre os amuletos (JSON), e a leitura segura delas.
//!
//! Decisões deste módulo (registradas também no `IDEIAS.md`):
//!
//! * **Horário = `SystemTime`, nunca `Instant`.** O `Instant` conta a partir de um
//!   ponto interno do aparelho (a doc não especifica qual) e só mede intervalos
//!   dentro do mesmo processo. Já o `SystemTime` é medido a partir do Unix epoch
//!   (1970-01-01 00:00:00 UTC), um zero que os dois amuletos compartilham.
//! * **O núcleo (`Status`, `Tamagotchi`) continua só com `Instant`.** A conversão
//!   "horário do calendário -> Instant" mora aqui, na borda: veja `instant_of`.
//!   Custo: o núcleo e os testes da seção 1 ficam intocados, mas esta função
//!   precisa de um relógio de calendário razoável nos dois aparelhos.
//! * **Um horário por status** no `StateMessage`, porque cada status tem o seu
//!   próprio `latest_update` no núcleo (o carinho avança só o relógio do 💗).
//! * **Versão em toda mensagem**, lida *antes* do resto (veja `check_version`).
//! * **Nada que vem de fora é confiável**: tudo passa por `decode`, que devolve
//!   `Err` e nunca dá `panic`. Nenhum `unwrap`/`expect` neste arquivo.
//!
//! Pergunta em aberto (fica para a seção 6): com QoS 1 o broker pode entregar o
//! *mesmo* carinho duas vezes, e somar duas vezes inflaria o 💗. Ideia: cada
//! `PetMessage` ganharia um identificador único (por exemplo, um contador do
//! emissor) e o receptor guardaria os últimos identificadores vistos para ignorar
//! repetidos. Não implementado agora.

use std::error::Error;
use std::fmt;
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};

use crate::{MAX_POINTS, PET_LIMIT_PER_MINUTE};

/// Versão do formato. Sobe sempre que o formato mudar de um jeito que um
/// firmware antigo não entenderia.
pub const PROTOCOL_VERSION: u8 = 1;

/// Tudo que pode dar errado ao ler (ou montar) uma mensagem.
#[derive(Debug)]
pub enum MessageError {
    /// JSON quebrado, campo faltando, gesto desconhecido, número que não cabe no tipo...
    Malformed(serde_json::Error),
    /// A mensagem diz uma versão que este firmware não conhece.
    UnsupportedVersion(u8),
    /// Pontos acima de 100.
    PointsOutOfRange(u8),
    /// Quantidade de carinhos zero ou acima do limite por minuto.
    InvalidPetCount(u8),
}

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(e) => write!(f, "malformed message: {e}"),
            Self::UnsupportedVersion(v) => {
                write!(
                    f,
                    "unsupported version {v} (this firmware speaks {PROTOCOL_VERSION})"
                )
            }
            Self::PointsOutOfRange(p) => write!(f, "points out of range: {p} (max {MAX_POINTS})"),
            Self::InvalidPetCount(n) => {
                write!(f, "invalid pet count: {n} (1..={PET_LIMIT_PER_MINUTE})")
            }
        }
    }
}

impl Error for MessageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Malformed(e) => Some(e),
            _ => None,
        }
    }
}

// É isto que faz o `?` converter um `serde_json::Error` em `MessageError`.
impl From<serde_json::Error> for MessageError {
    fn from(e: serde_json::Error) -> Self {
        Self::Malformed(e)
    }
}

/// Os três jeitos de fazer carinho (IDEIAS.md: "tipo do gesto").
/// É um `enum`: um texto fora desta lista nem chega a virar valor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gesture {
    /// cafuné
    Scratch,
    /// abraço
    Hug,
    /// beijinho
    Kiss,
}

/// Valor de um status e o instante (calendário) em que ele valia.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StatusReading {
    pub points: u8,
    pub at: SystemTime,
}

impl StatusReading {
    fn validate(&self) -> Result<(), MessageError> {
        if self.points > MAX_POINTS {
            return Err(MessageError::PointsOutOfRange(self.points));
        }
        Ok(())
    }
}

/// O que um amuleto publica sobre si: ⚡ 🔥 💗, cada um com o seu horário.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StateMessage {
    pub version: u8,
    pub energy: StatusReading,
    pub fire: StatusReading,
    pub love: StatusReading,
}

impl StateMessage {
    pub fn new(energy: StatusReading, fire: StatusReading, love: StatusReading) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            energy,
            fire,
            love,
        }
    }

    fn validate(&self) -> Result<(), MessageError> {
        if self.version != PROTOCOL_VERSION {
            return Err(MessageError::UnsupportedVersion(self.version));
        }
        self.energy.validate()?;
        self.fire.validate()?;
        self.love.validate()
    }

    /// Valida e transforma em JSON. Pode falhar: por exemplo, o `serde` recusa
    /// um `SystemTime` anterior ao epoch.
    pub fn encode(&self) -> Result<String, MessageError> {
        self.validate()?;
        Ok(serde_json::to_string(self)?)
    }

    /// Lê JSON vindo de fora. Nunca dá `panic`: qualquer problema vira `Err`.
    pub fn decode(text: &str) -> Result<Self, MessageError> {
        check_version(text)?;
        let message: Self = serde_json::from_str(text)?;
        message.validate()?;
        Ok(message)
    }
}

/// Um evento de carinho: "+N carinhos, deste gesto, neste horário".
/// É um *evento*, não um estado: quem soma no 💗 é o dono do bichinho.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PetMessage {
    pub version: u8,
    pub count: u8,
    pub gesture: Gesture,
    pub sent_at: SystemTime,
}

impl PetMessage {
    pub fn new(count: u8, gesture: Gesture, sent_at: SystemTime) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            count,
            gesture,
            sent_at,
        }
    }

    fn validate(&self) -> Result<(), MessageError> {
        if self.version != PROTOCOL_VERSION {
            return Err(MessageError::UnsupportedVersion(self.version));
        }
        // Mais carinhos que o limite por minuto não poderiam ter sido aceitos
        // pelo emissor; zero carinhos não é um evento.
        if self.count == 0 || u32::from(self.count) > PET_LIMIT_PER_MINUTE {
            return Err(MessageError::InvalidPetCount(self.count));
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<String, MessageError> {
        self.validate()?;
        Ok(serde_json::to_string(self)?)
    }

    pub fn decode(text: &str) -> Result<Self, MessageError> {
        check_version(text)?;
        let message: Self = serde_json::from_str(text)?;
        message.validate()?;
        Ok(message)
    }
}

/// Lê só o campo `version`, ignorando o resto, e recusa versões desconhecidas.
///
/// Isso vem *antes* de ler a mensagem inteira de propósito: uma versão futura pode
/// ter campos diferentes, e o erro certo é "não conheço esta versão", não "campo X
/// faltando". O `serde` ignora campos extras por padrão, então isto funciona.
fn check_version(text: &str) -> Result<(), MessageError> {
    #[derive(Deserialize)]
    struct Envelope {
        version: u8,
    }
    let Envelope { version } = serde_json::from_str(text)?;
    if version != PROTOCOL_VERSION {
        return Err(MessageError::UnsupportedVersion(version));
    }
    Ok(())
}

/// A conversão da borda: "horário de calendário em que o dado valia" -> `Instant`
/// que o núcleo entende.
///
/// * `sent`: horário da mensagem (relógio do outro aparelho);
/// * `now_system`: horário de agora no *meu* relógio de calendário;
/// * `now`: o `Instant` de agora.
///
/// Idade do dado = `now_system - sent`; o `Instant` devolvido é `now - idade`.
///
/// * Se a mensagem vem do futuro (o relógio do outro está adiantado, ou o meu
///   atrasado), a idade é 0: tratamos o dado como "de agora". Recusar jogaria fora
///   o estado inteiro por causa de um erro de relógio; aceitar com idade 0 só
///   atrasa o decaimento um pouco.
/// * Devolve `None` se o `Instant` não puder voltar tanto no tempo (o chamador
///   decide o que fazer). Não verifiquei em que plataformas isso acontece; confira
///   no ESP32 na seção 3.
pub fn instant_of(sent: SystemTime, now_system: SystemTime, now: Instant) -> Option<Instant> {
    let age = now_system.duration_since(sent).unwrap_or(Duration::ZERO);
    now.checked_sub(age)
}

/// Words of power, each learned from something great that was beaten. Like
/// items they are known for good, and only a few can be kept ready.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spell {
    /// Throws a candle's whole flame at once.
    Fireball,
    /// Lights a candle from the caster's own heart.
    Heartfire,
    /// While it is kept ready, every cut of a sword ripens lost hearts.
    Ripening,
}

impl Spell {
    pub const ALL: [Spell; 3] = [Spell::Fireball, Spell::Heartfire, Spell::Ripening];

    pub fn name(self) -> &'static str {
        match self {
            Spell::Fireball => "fireball",
            Spell::Heartfire => "heartfire",
            Spell::Ripening => "ripening",
        }
    }

    pub fn from_name(s: &str) -> Option<Spell> {
        Self::ALL.into_iter().find(|p| p.name() == s)
    }
}

/// A set of incantations.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Spells([bool; Spell::ALL.len()]);

impl Spells {
    pub fn has(self, s: Spell) -> bool {
        self.0[s as usize]
    }

    pub fn give(&mut self, s: Spell) {
        self.0[s as usize] = true;
    }

    pub fn iter(self) -> impl Iterator<Item = Spell> {
        Spell::ALL.into_iter().filter(move |&s| self.has(s))
    }
}

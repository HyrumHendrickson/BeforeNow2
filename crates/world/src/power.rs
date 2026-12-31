/// What a ghost can leave behind in whoever takes it in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Power {
    Dash,
    /// A second jump, off nothing but air.
    Leap,
    /// Holding to walls, and springing from them.
    Cling,
    /// Moving freely under water, which drowns anyone else.
    Swim,
    /// A second hand to hold things with.
    Carry,
    /// Room in the mind for a second incantation.
    Chant,
}

impl Power {
    pub const ALL: [Power; 6] = [Power::Dash, Power::Leap, Power::Cling, Power::Swim, Power::Carry, Power::Chant];

    pub fn name(self) -> &'static str {
        match self {
            Power::Dash => "dash",
            Power::Leap => "leap",
            Power::Cling => "cling",
            Power::Swim => "swim",
            Power::Carry => "carry",
            Power::Chant => "chant",
        }
    }

    /// Whether it changes where the hero can get to.
    pub fn moves(self) -> bool {
        !matches!(self, Power::Carry | Power::Chant)
    }

    pub fn from_name(s: &str) -> Option<Power> {
        Self::ALL.into_iter().find(|p| p.name() == s)
    }
}

/// A set of powers.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Powers([bool; Power::ALL.len()]);

impl Powers {
    pub const EVERY: Powers = Powers([true; Power::ALL.len()]);

    pub fn has(self, p: Power) -> bool {
        self.0[p as usize]
    }

    pub fn give(&mut self, p: Power) {
        self.0[p as usize] = true;
    }
}

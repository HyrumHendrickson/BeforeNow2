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
}

impl Power {
    pub const ALL: [Power; 5] = [Power::Dash, Power::Leap, Power::Cling, Power::Swim, Power::Carry];

    pub fn name(self) -> &'static str {
        match self {
            Power::Dash => "dash",
            Power::Leap => "leap",
            Power::Cling => "cling",
            Power::Swim => "swim",
            Power::Carry => "carry",
        }
    }

    pub fn from_name(s: &str) -> Option<Power> {
        Self::ALL.into_iter().find(|p| p.name() == s)
    }
}

/// A set of powers.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Powers([bool; 5]);

impl Powers {
    pub const EVERY: Powers = Powers([true; 5]);

    pub fn has(self, p: Power) -> bool {
        self.0[p as usize]
    }

    pub fn give(&mut self, p: Power) {
        self.0[p as usize] = true;
    }
}

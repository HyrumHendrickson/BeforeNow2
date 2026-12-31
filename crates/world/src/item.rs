/// Something that can be found, kept in the pack, and held.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    /// Played by a grave, they wake whoever lies there.
    Pipes,
    /// Carries fire, and shows the way in the dark.
    Candle,
    Sword,
    /// Held up, it stops all harm from ahead.
    Shield,
    /// Thrown, it comes back, with whatever it met on the way.
    Boomerang,
}

impl Item {
    pub const ALL: [Item; 5] = [Item::Pipes, Item::Candle, Item::Sword, Item::Shield, Item::Boomerang];

    pub fn name(self) -> &'static str {
        match self {
            Item::Pipes => "pipes",
            Item::Candle => "candle",
            Item::Sword => "sword",
            Item::Shield => "shield",
            Item::Boomerang => "boomerang",
        }
    }

    pub fn from_name(s: &str) -> Option<Item> {
        Self::ALL.into_iter().find(|i| i.name() == s)
    }
}

/// A set of items.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Items([bool; 5]);

impl Items {
    pub fn has(self, i: Item) -> bool {
        self.0[i as usize]
    }

    pub fn give(&mut self, i: Item) {
        self.0[i as usize] = true;
    }

    pub fn iter(self) -> impl Iterator<Item = Item> {
        Item::ALL.into_iter().filter(move |&i| self.has(i))
    }
}

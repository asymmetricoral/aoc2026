use strum_macros::EnumIter;

#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Hash, EnumIter)]
pub enum Colour {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl TryFrom<char> for Colour {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Colour::Red),
            'o' => Ok(Colour::Orange),
            'y' => Ok(Colour::Yellow),
            'g' => Ok(Colour::Green),
            'b' => Ok(Colour::Blue),
            'v' => Ok(Colour::Violet),
            _ => Err(c),
        }
    }
}
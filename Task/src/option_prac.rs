#[derive(Debug)]
pub enum CharacterType{
    Mage,
    Warrior,
    Archer,
}
pub fn teste_option_enum()->Option<CharacterType>{
    let a = CharacterType::Mage;
    return Some(a);
}
impl CharacterType {
    pub fn describe(&self) -> String {
        match self {
            CharacterType::Mage => "A powerful spellcaster with high intelligence.".to_string(),
            CharacterType::Warrior => "A strong and resilient fighter with high strength.".to_string(),
            CharacterType::Archer => "A skilled marksman with high dexterity.".to_string(),
        }
    }
    pub fn is_magic_user(&self) -> bool {
        matches!(self, CharacterType::Mage)
    }
    pub fn is_melee_fighter(&self) -> bool {
        matches!(self, CharacterType::Warrior)
    }
    pub fn is_ranged_fighter(&self) -> bool {
        matches!(self, CharacterType::Archer) 
    }
}
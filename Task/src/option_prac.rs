#[derive(Debug)]
pub enum charaters_type{
    Mage,
    Warrior,
    Archer,
}
pub fn teste_option_enum()->Option<charaters_type>{
    let a = charaters_type::Mage;
    return Some(a);
}
impl charaters_type {
    pub fn describe(&self) -> String {
        match self {
            charaters_type::Mage => "A powerful spellcaster with high intelligence.".to_string(),
            charaters_type::Warrior => "A strong and resilient fighter with high strength.".to_string(),
            charaters_type::Archer => "A skilled marksman with high dexterity.".to_string(),
        }
    }
    pub fn is_magic_user(&self) -> bool {
        matches!(self, charaters_type::Mage)
    }
    pub fn is_melee_fighter(&self) -> bool {
        matches!(self, charaters_type::Warrior)
    }
    pub fn is_ranged_fighter(&self) -> bool {
        matches!(self, charaters_type::Archer) 
    }
}
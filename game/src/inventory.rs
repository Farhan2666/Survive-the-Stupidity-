//! Fixed-capacity, authoritative bag and equipment. No platform dependencies.
pub const BAG_SLOTS: usize = 12;
pub const MAX_GEAR: u8 = 5;
pub const MAX_TALENT: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item { Medkit, Scrap, EnergyDrink }
impl Item {
    pub const fn name(self) -> &'static str {
        match self { Self::Medkit=>"Medkit",Self::Scrap=>"Scrap",Self::EnergyDrink=>"Energy drink" }
    }
    pub const fn stack_limit(self) -> u16 {
        match self { Self::Medkit=>5,Self::Scrap=>20,Self::EnergyDrink=>5 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stack { pub item: Item, pub count: u16 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bag { slots: [Option<Stack>; BAG_SLOTS] }
impl Default for Bag { fn default()->Self { Self {slots:[None;BAG_SLOTS]} } }
impl Bag {
    pub fn slots(&self)->&[Option<Stack>;BAG_SLOTS] { &self.slots }
    pub fn count(&self,item:Item)->u16 {
        self.slots.iter().flatten().filter(|s|s.item==item).map(|s|s.count).sum()
    }
    /// Returns number actually accepted. Fill existing stacks before allocating empty slots.
    pub fn add(&mut self,item:Item,quantity:u16)->u16 {
        let mut remaining=quantity;
        for s in self.slots.iter_mut().flatten().filter(|s|s.item==item) {
            let n=remaining.min(item.stack_limit()-s.count);
            s.count+=n;remaining-=n;
            if remaining==0 { return quantity; }
        }
        for slot in &mut self.slots {
            if remaining==0 {break;}
            if slot.is_none() {
                let n=remaining.min(item.stack_limit());
                *slot=Some(Stack{item,count:n});remaining-=n;
            }
        }
        quantity-remaining
    }
    /// Atomic removal: an unsuccessful purchase never consumes resources.
    pub fn remove(&mut self,item:Item,quantity:u16)->bool {
        if self.count(item)<quantity {return false;}
        let mut remaining=quantity;
        for slot in &mut self.slots {
            if remaining==0 {break;}
            if let Some(s)=slot {
                if s.item!=item {continue;}
                let n=remaining.min(s.count);s.count-=n;remaining-=n;
                if s.count==0 {*slot=None;}
            }
        }
        true
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gear { pub weapon:u8, pub armor:u8 }
impl Gear {
    pub fn weapon_cost(self)->Option<u16> { (self.weapon<MAX_GEAR).then(|| 4+u16::from(self.weapon)*3) }
    pub fn armor_cost(self)->Option<u16> { (self.armor<MAX_GEAR).then(|| 4+u16::from(self.armor)*3) }
    pub fn attack_bonus(self)->f32 {f32::from(self.weapon)*5.}
    pub fn damage_multiplier(self)->f32 {1.-f32::from(self.armor)*0.08}
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Talents {pub power:u8,pub vitality:u8,pub agility:u8,pub points:u32}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { UseMedkit, UseEnergy, UpgradeWeapon, UpgradeArmor, Power, Vitality, Agility }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError { RunEnded, NoItem, NotNeeded, Cooldown, NotEnoughScrap, MaxLevel, NoPoints }
impl ActionError {
    pub fn message(self)->&'static str {
        match self {Self::RunEnded=>"Run ended",Self::NoItem=>"Item unavailable",
            Self::NotNeeded=>"Already full",Self::Cooldown=>"Item cooling down",
            Self::NotEnoughScrap=>"Not enough scrap",Self::MaxLevel=>"Maximum rank",
            Self::NoPoints=>"No talent points"}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn stack_limits_and_fill_order(){
        let mut b=Bag::default();assert_eq!(b.add(Item::Medkit,7),7);
        assert_eq!(b.slots()[0].unwrap().count,5);assert_eq!(b.slots()[1].unwrap().count,2);
        assert!(b.remove(Item::Medkit,3));assert_eq!(b.add(Item::Medkit,2),2);
        assert_eq!(b.slots()[0].unwrap().count,4);assert_eq!(b.count(Item::Medkit),6);
    }
    #[test] fn full_bag_returns_unaccepted_amount(){
        let mut b=Bag::default();assert_eq!(b.add(Item::Scrap,999),240);
        assert_eq!(b.add(Item::Medkit,1),0);assert!(b.remove(Item::Scrap,20));
        assert_eq!(b.add(Item::Medkit,8),5);
    }
    #[test] fn failed_removal_is_atomic(){
        let mut b=Bag::default();b.add(Item::Scrap,24);let old=b.clone();
        assert!(!b.remove(Item::Scrap,25));assert_eq!(b,old);
        assert!(b.remove(Item::Scrap,24));assert!(b.slots().iter().all(Option::is_none));
    }
}

use std::any::Any;


pub enum ItemType {
    Weapon,
    Armor,
    PassiveEquipable,
    Consumable,
}


pub trait Item: Any {
    fn get_id(&self) -> u32;

    // fn as_any(&self) -> &dyn Any;

}

#[derive(Debug, Clone)]
pub struct Weapon {
    id: u32,
    // Define weapon properties
}

impl Item for Weapon {
    fn get_id(&self) -> u32 {
        self.id
    }
    // Implement other methods
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Debug, Clone)]
pub struct Armor {
    id: u32,
    // Define armor properties
}

impl Item for Armor {
    fn get_id(&self) -> u32 {
        self.id
    }
    // Implement other methods
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Debug, Clone)]
pub struct PassiveEquipable {
    id: u32,
    // Define passive equipable properties
}

impl Item for PassiveEquipable {
    fn get_id(&self) -> u32 {
        self.id
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    // Implement other methods
}

#[derive(Debug, Clone)]
pub struct Consumable {
    id: u32,
    // Define consumable properties
}

impl Item for Consumable {
    fn get_id(&self) -> u32 {
        self.id
    }
    // Implement other methods
    fn as_any(&self) -> &dyn Any {
        self
    }
}
pub trait Item {
    fn get_id(&self) -> u32;
    // Define other methods based on item properties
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
}
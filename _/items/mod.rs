// pub enum ItemType {
//     Weapon,
//     Armor,
//     PassiveEquipable,
//     Consumable,
// }

// pub trait Item: Clone {
//     fn get_id(&self) -> u32;
//     fn get_type(&self) -> ItemType;
// }

#[derive(Debug, Clone)]
pub enum Item {
    Weapon(Weapon),
    Armor(Armor),
    PassiveEquipable(PassiveEquipable),
    Consumable(Consumable),
}

#[derive(Debug, Clone)]
pub struct Weapon {
    id: u32,
    // Define weapon properties
}

// impl Item for Weapon {
//     fn get_id(&self) -> u32 {
//         self.id
//     }

//     fn get_type(&self) -> ItemType {
//         ItemType::Weapon
//     }
// }

#[derive(Debug, Clone)]
pub struct Armor {
    id: u32,
    // Define armor properties
}

// impl Item for Armor {
//     fn get_id(&self) -> u32 {
//         self.id
//     }

//     fn get_type(&self) -> ItemType {
//         ItemType::Armor
//     }
// }

#[derive(Debug, Clone)]
pub struct PassiveEquipable {
    id: u32,
    // Define passive equipable properties
}

// impl Item for PassiveEquipable {
//     fn get_id(&self) -> u32 {
//         self.id
//     }

//     fn get_type(&self) -> ItemType {
//         ItemType::PassiveEquipable
//     }
// }

#[derive(Debug, Clone)]
pub struct Consumable {
    id: u32,
    // Define consumable properties
}

// impl Item for Consumable {
//     fn get_id(&self) -> u32 {
//         self.id
//     }

//     fn get_type(&self) -> ItemType {
//         ItemType::Consumable
//     }
// }

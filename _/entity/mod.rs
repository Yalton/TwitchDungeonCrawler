use euclid::Vector2D;
use hecs::World;

use crate::layout::TileUnit;

pub struct Entity {}

#[derive(Debug, Clone)]
pub struct Attribute {}

#[derive(Debug, Default)]
pub struct Location {
    pos: Vector2D<i32, TileUnit>,
    mov: Option<i32>,
}

#[derive(Debug, Clone, Copy)]
pub struct Tag(&'static str);

impl Tag {
    const UNDEAD: Tag = Tag::new("undead");

    pub const fn new(tag: &'static str) -> Self {
        Self(tag)
    }

    pub fn is_full(&self, tag: &'static str) -> bool {
        self.0.eq(tag)
    }

    pub fn is_part(&self, tag: &'static str) -> bool {
        self.0.starts_with(tag)
    }
}

#[derive(Debug, Default)]
pub struct Tags {
    tag: Vec<Tag>,
}

impl Tags {
    pub fn with(mut self, tag: Tag) -> Self {
        self.tag.push(tag);
        self
    }
}

pub struct Registry {}

fn foo() {
    let mut world = World::default();
    // let mut schedule = hecs::Schedule::default();

    let enemy = (Location::default(), Tags::default().with(Tag::UNDEAD));

    let handle = world.spawn((Location::default(), Location::default()));
}

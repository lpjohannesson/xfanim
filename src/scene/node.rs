use hecs::{Entity, World};
use uuid::Uuid;

pub struct Node {
    pub id: Uuid,
    pub name: String,
    pub entity: Entity,
    pub children: Vec<Node>,
}

impl Node {
    pub fn create(world: &mut World, name: String) -> Node {
        Node {
            id: Uuid::new_v4(),
            name,
            entity: world.spawn(()),
            children: vec![],
        }
    }
}

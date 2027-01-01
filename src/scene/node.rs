use hecs::{Entity, World};
use uuid::Uuid;

pub struct Node<'a> {
    pub id: Uuid,
    pub name: String,
    pub entity: Entity,
    pub children: Vec<&'a Node<'a>>,
}

impl Node<'_> {
    pub fn create(world: &mut World, name: String) -> Node {
        Node {
            id: Uuid::new_v4(),
            name,
            entity: world.spawn(()),
            children: vec![],
        }
    }
}

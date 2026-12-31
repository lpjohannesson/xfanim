use hecs::{Entity, World};

pub struct Node {
    pub name: String,
    pub entity: Entity,
    pub children: Vec<Node>,
}

impl Node {
    pub fn create(world: &mut World, name: String) -> Node {
        Node {
            name,
            entity: world.spawn(()),
            children: vec![],
        }
    }
}

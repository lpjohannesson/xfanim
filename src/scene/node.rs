use hecs::{Entity, World};

pub struct Node {
    pub entity: Entity,
}

impl Node {
    pub fn create(world: &mut World) -> Node {
        Node {
            entity: world.spawn(()),
        }
    }
}

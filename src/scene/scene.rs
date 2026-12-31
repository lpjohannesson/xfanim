use hecs::World;
use kurbo::BezPath;

use crate::scene::node::Node;

pub struct FilledShape {
    pub shape: BezPath,
    pub color: [f32; 4],
}

impl FilledShape {
    pub fn create() -> FilledShape {
        FilledShape {
            shape: BezPath::new(),
            color: [0.0, 0.0, 0.0, 1.0],
        }
    }
}

pub struct Scene {
    pub world: World,
    pub root_node: Node,
    pub shapes: Vec<FilledShape>,
}

impl Scene {
    pub fn create() -> Scene {
        let mut world = World::new();
        let mut root_node = Node::create(&mut world, String::from("SceneRoot"));
        root_node
            .children
            .push(Node::create(&mut world, String::from("Node1")));
        root_node
            .children
            .push(Node::create(&mut world, String::from("Node2")));
        Scene {
            world,
            root_node,
            shapes: vec![FilledShape::create()],
        }
    }
}

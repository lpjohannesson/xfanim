use std::collections::{HashMap, btree_map::Entry::Occupied, hash_map::Entry::Vacant};

use hecs::World;
use kurbo::BezPath;
use uuid::Uuid;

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

pub struct Scene<'a> {
    pub world: World,
    pub root_node: Option<&'a Node<'a>>,
    pub id_map: HashMap<Uuid, Node<'a>>,
    pub shapes: Vec<FilledShape>,
}

impl<'a> Scene<'a> {
    pub fn create_node(&'a mut self, parent: Option<Uuid>, name: String) -> Uuid {
        let id = Uuid::new_v4();
        let node = Node {
            id,
            name,
            entity: self.world.spawn(()),
            children: vec![],
        };
        self.id_map.insert(node.id, node);
        id
    }

    pub fn create() -> Scene<'a> {
        let mut scene = Scene {
            world: World::new(),
            root_node: None,
            id_map: HashMap::new(),
            shapes: vec![FilledShape::create()],
        };

        let root_node = scene.create_node(None, String::from("RootNode"));
        scene.create_node(Some(root_node), String::from("Node1"));
        scene.create_node(Some(root_node), String::from("Node2"));
        scene
    }
}

use glam::Vec3;
use wgpu::Device;
use std::time::Instant;

use crate::{actions::{ActionSetBundle, XRHands}, models::Model, physics_manager::{PhysicsManager, PhysicsObject}, player::Player, rendering::Light};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Body { Dynamic, Static }

pub struct GameObject {
    pub model: Model,
    pub physics_object: PhysicsObject,
}

impl GameObject {
    pub fn new(model: Model, physics_manager: &mut PhysicsManager, kinematic: bool) -> GameObject {
        let physics_object = physics_manager.create_new_object(model.position, model.rotation.xyz(), kinematic, model.clone());

        let go = GameObject {
            model,
            physics_object,
        };

        go
    }
}

// The current scene basically
pub struct World {
    pub physics_manager: PhysicsManager,
    pub models: Vec<Model>, // All this vec is used for is giving the renderer models when rendering
    pub hands: XRHands,
    pub headset_on: bool,
    pub headset_on_last: bool,
    pub player: Player,
    pub actions: ActionSetBundle,
    pub lighting: Vec<(u32, Light)>,
    pub time: f32,
    pub world_objects: Vec<GameObject>,
    pub last_tick: Instant,
}

impl World {
    pub fn new(device: &Device, actions: ActionSetBundle) -> World {
        // Create the world
        let mut physics_manager = PhysicsManager::new();

        let mut left_hand_model = Model::load(&device, "sphere.glb").expect("Couldn't load left hand model");
        let mut right_hand_model = Model::load(&device, "sphere.glb").expect("Couldn't load right hand model");

        left_hand_model.scale = Vec3::new(0.05, 0.05, 0.05);
        right_hand_model.scale = Vec3::new(0.05, 0.05, 0.05);

        let left_hand = GameObject::new(left_hand_model, &mut physics_manager, true);
        let right_hand = GameObject::new(right_hand_model, &mut physics_manager, true);

        let world = World {
            physics_manager,
            models: Vec::new(),
            hands: XRHands::new(),
            headset_on: true,
            headset_on_last: true,
            player: Player::new(left_hand, right_hand),
            actions,
            lighting: Vec::new(),
            world_objects: Vec::new(),
            time: 0.0,
            last_tick: Instant::now(),
        };

        world
    }

    pub fn tick(&mut self) {
        // Deltatime
        let now = Instant::now();
        let delta = (now - self.last_tick).as_secs_f32();
        self.last_tick = now;

        self.time += delta;

        self.player.update(&mut self.physics_manager, &self.hands, delta);

        self.physics_manager.physics_tick();

        for object in self.world_objects.iter_mut() {
            let rb = &self.physics_manager.rigid_body_set[object.physics_object.rigidbody];

            let rb_pos3 = *rb.position();

            object.model.rotation = rb_pos3.rotation;
            object.model.position = rb_pos3.translation;
        }

        if self.headset_on != self.headset_on_last {
            println!("Headset is {}", if self.headset_on {"on"} else {"off"});
        }
        self.headset_on_last = self.headset_on;
    }

    pub fn spawn(&mut self, model: Model, body: Body) -> usize {
        let kinematic = matches!(body, Body::Static);
        let go = GameObject::new(model, &mut self.physics_manager, kinematic);
        self.world_objects.push(go);
        self.world_objects.len() - 1   // simple handle for now
    }

    pub fn add_light(&mut self, position: [f32; 3], colour: [f32; 3], radius: f32, brightness: f32) {
        let id = self.lighting.len() as u32;
        self.lighting.push((id, Light { position, colour, radius, brightness }));
    }

    pub fn get_world(&self) -> Vec<&Model> {
        let mut world = self.models.iter().collect::<Vec<_>>();
        world.push(&self.player.left_hand.model);
        world.push(&self.player.right_hand.model);

        for model in self.world_objects.iter().collect::<Vec<_>>() {
            world.push(&model.model);
        }

        world
    }
}

use fontdue::Font;
use glam::{Quat, Vec3};
use wgpu::Device;

use crate::{RenderContext, Sound, SoundManager, actions::{ActionSetBundle, XRHands}, models::Model, physics_manager::{PhysicsManager, PhysicsObject}, player::{self, Player}, rendering::Light};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Body { Dynamic, Static }

pub struct GameObject {
    pub model: Model,
    pub physics_object: PhysicsObject,
}

impl GameObject {
    pub fn new(model: Model, physics_manager: &mut PhysicsManager, layer: usize, ignored_layers: Vec<usize>, kinematic: bool) -> GameObject {
        let physics_object = physics_manager.create_new_object(
            model.position,
            model.rotation.to_scaled_axis(),
            layer, ignored_layers, kinematic, model.clone(),
        );

        let go = GameObject {
            model,
            physics_object,
        };

        go
    }
}

// The current scene basically
pub struct World {
    // Everything physical
    pub physics_manager: PhysicsManager,
    pub sound_manager: SoundManager,
    pub models: Vec<Model>, // All this vec is used for is giving the renderer models when rendering
    pub lighting: Vec<(u32, Light)>,
    pub world_objects: Vec<GameObject>,

    // Player
    pub hands: XRHands,
    pub headset_on: bool,
    pub headset_on_last: bool,
    pub player: Player,
    pub actions: ActionSetBundle,

    // Timing
    pub time: f32,
    pub delta: f32,

    // Settings
    pub world_volume: f32,
}

impl World {
    pub fn new(device: &Device, actions: ActionSetBundle, player_spawn: Vec3, player_height_and_rad: (f32, f32)) -> World {
        // Create the world
        let mut physics_manager = PhysicsManager::new();

        let mut left_hand_model = Model::load(device, "sphere.glb").expect("Couldn't load left hand model");
        let mut right_hand_model = Model::load(device, "sphere.glb").expect("Couldn't load right hand model");

        left_hand_model.scale = Vec3::new(0.05, 0.05, 0.05);
        right_hand_model.scale = Vec3::new(0.05, 0.05, 0.05);

        let mut player_layer_ignorance = Vec::new();
        player_layer_ignorance.push(1);

        let left_hand = GameObject::new(left_hand_model, &mut physics_manager, 1, player_layer_ignorance.clone(), true);
        let right_hand = GameObject::new(right_hand_model, &mut physics_manager, 1, player_layer_ignorance.clone(), true);

        let body = physics_manager.create_new_generic_capsule(player_spawn, Vec3::ZERO, player_height_and_rad, 1, player_layer_ignorance);

        let world = World {
            physics_manager,
            sound_manager: SoundManager::new(),
            models: Vec::new(),
            hands: XRHands::new(),
            headset_on: true,
            headset_on_last: true,
            player: Player::new(left_hand, right_hand, body, player_height_and_rad, player_spawn),
            actions,
            lighting: Vec::new(),
            world_objects: Vec::new(),
            time: 0.0,
            delta: 0.0,
            world_volume: 1.0,
        };

        world
    }

    pub fn tick(&mut self) {
        self.time += self.delta;

        self.physics_manager.physics_tick();

        self.player.update_visuals(&self.physics_manager, &self.hands);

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

        self.sound_manager.update_sounds(self.player.head_world(), self.player.look(), self.world_volume);
    }

    pub fn spawn(&mut self, model: Model, body: Body, layer: usize, ignored_layers: Vec<usize>) -> usize {
        let kinematic = matches!(body, Body::Static);
        let go = GameObject::new(model, &mut self.physics_manager, layer, ignored_layers, kinematic);
        self.world_objects.push(go);
        self.world_objects.len() - 1   // simple handle for now
    }

    pub fn create_text(&mut self, render_context: &RenderContext, text: &str, position: Vec3, rotation: Quat, size: Vec3, colour: Vec3, font: Option<&Font>, px_size: f32, layer: usize) {
        let mut text_model = Model::load(&render_context.device, "plane.glb").expect("Couldn't load plane");
    
        text_model.position = position;
        text_model.rotation = rotation;
        text_model.scale = Vec3::new(1.0, 1.0, 0.5) * size; // Remove stretching of text
    
        text_model.set_mat(render_context.create_text_mat(text, colour, font, px_size));
    
        self.spawn(text_model, Body::Static, layer, Vec::new());
    }

    pub fn add_light(&mut self, position: [f32; 3], colour: [f32; 3], radius: f32, brightness: f32) {
        let id = self.lighting.len() as u32;
        self.lighting.push((id, Light { position, colour, radius, brightness }));
    }

    pub fn play_sound(&mut self, sound: &Sound, volume: f32, position: Vec3, loop_sound: bool) -> Option<u64> {
        self.sound_manager.play_sound(self.world_volume, volume, sound, position, loop_sound)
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

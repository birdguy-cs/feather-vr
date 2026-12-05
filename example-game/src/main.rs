mod player;
use std::f32::consts::PI;

use crate::player::*;

use feather_vr::{prelude::*};

struct MyGame {
    radio_object: usize,
    radio_sound: Option<u64>,
}

impl Game for MyGame {
    // Player origin, height, radius
    fn player_stats(&self) -> (Vec3, f32, f32) {
        (Vec3::new(0.0, 3.0, 0.0), 0.5, 0.1)
    }

    fn name(&self) -> &str {
        "Example Game"
    }

    fn boot_logo(&self) -> BootLogo {
        BootLogo::default()
    }

    fn init(&mut self, world: &mut World, render_context: &mut RenderContext) {
        println!("Init, world has {} objects!", world.get_world().len());

        let ground_material = render_context.load_material_bytes(include_bytes!("../assets/grass-3937-in-architextures.jpg"));

        // Sphere and cube built in, gun and other stuff is not
        let mut sphere = Model::load(&render_context.device, "sphere.glb").expect("Couldn't load sphere");
        let mut cube   = Model::load(&render_context.device, "cube.glb").expect("Couldn't load cube");
        let mut gun    = Model::load_bytes(&render_context.device, include_bytes!("../assets/gun.glb")).expect("Couldn't load gun");

        // Thank you Minty
        let mut table  = Model::load_bytes(&render_context.device, include_bytes!("../assets/Example-game Bad table.glb")).expect("Couldn't load table");
        let mut radio  = Model::load_bytes(&render_context.device, include_bytes!("../assets/Example-game bad radio.glb")).expect("Couldn't load radio");
        let mut bottle = Model::load_bytes(&render_context.device, include_bytes!("../assets/Example-game bad bottle.glb")).expect("Couldn't load bottle");

        // borb
        let mut birb = Model::load_bytes(&render_context.device, include_bytes!("../assets/birb.glb")).expect("Couldn't load bottle");

        // Test sphere and test model loading
        sphere.scale = Vec3::new(0.5, 0.5, 0.5);
        sphere.position = Vec3::new(0.0, 20.0, 0.0);

        gun.scale = Vec3::new(0.05, 0.025, 0.05);
        gun.position = Vec3::new(0.0, 2.0, 5.0);

        let mut sphere_ignorance = Vec::new();

        sphere_ignorance.push(3);

        world.spawn(sphere.clone(), Body::Dynamic, 3, sphere_ignorance.clone());
        world.spawn(sphere, Body::Dynamic, 3, sphere_ignorance.clone());
        world.spawn(gun, Body::Static, 0, Vec::new());

        // Thank you Minty
        table.position = Vec3::new(0.0, 5.0, 10.0);
        table.scale = Vec3::new(0.25, 0.5, 0.25);

        let radio_position = Vec3::new(0.0, 5.5, 10.0);

        radio.position = radio_position;
        radio.scale = Vec3::new(0.25, 0.25, 0.25);

        bottle.position = Vec3::new(0.0, 6.0, 10.0);
        bottle.scale = Vec3::new(0.05, 0.05, 0.05);

        world.spawn(table, Body::Dynamic, 0, Vec::new());
        self.radio_object = world.spawn(radio, Body::Dynamic, 0, Vec::new());
        world.spawn(bottle, Body::Dynamic, 0, Vec::new());

        // Borb
        birb.position = Vec3::new(10.0, 4.0, 2.5);
        birb.scale = Vec3::new(0.5, 0.5, 0.5);

        let boib = render_context.load_material_bytes(include_bytes!("../assets/COLOR_PALLET_.png"));
        birb.set_mat(boib);

        world.spawn(birb, Body::Dynamic, 0, Vec::new());

        // Movement test pillars
        cube.scale = Vec3::new(1.0, 2.0, 1.0);
        cube.position = Vec3::new(10.0, 2.0, 2.5);

        for i in 1..4 {
            let mut step = cube.clone();
            let h = 2.0 - i as f32 * 0.5;
            step.scale = Vec3::new(1.0, h, 1.0);
            step.position = Vec3::new(10.0, h, 2.5 - 1.5 * i as f32);
            world.spawn(step, Body::Static, 0, Vec::new());
        }

        world.spawn(cube.clone(), Body::Static, 0, Vec::new());

        // Ground
        let mut ground = cube;
        ground.scale = Vec3::new(100.0, 0.1, 100.0);
        ground.position = Vec3::ZERO;
        ground.set_mat(ground_material);
        ground.uv_scale = Vec2::new(100.0, 100.0);
        world.spawn(ground, Body::Static, 0, Vec::new());

        // Id = 0
        world.add_light([0.0, 5.0, 0.0], [0.0, 0.0, 1.0], 10.0, 100.0);

        // Id = 1
        world.add_light([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], 10.0, 100.0);

        // Guys its almost Christmas
        let sound = Sound::from_static(include_bytes!("../assets/Vince Guaraldi Trio - Christmas Time Is Here (Vocal) [4PzetPqepXA].mp3"));

        self.radio_sound = world.play_sound(&sound, 1.0, radio_position, true);

        // Text rendering
        world.create_text(
            render_context,
            "TEST test 123 !@#",
            Vec3::new(10.0, 5.0, 10.0),
            Quat::from_rotation_x(PI),
            Vec3::ONE,
            Vec3::ONE,
            None,
            35.0,
            0,
        );
    }

    fn update(&mut self, world: &mut World, session: &Session<Vulkan>) {
        // The light is gay
        if let Some((_, light)) = world.lighting.iter_mut().find(|(id, _)| *id == 0) {
            light.colour = rainbow(world.time);
        }

        if world.hands.left_controls.touchpad { world.actions.rumble(session, true,  40.0,  40); }
        if world.hands.right_controls.touchpad { world.actions.rumble(session, false, 40.0, 40); }

        if let Some((_, light)) = world.lighting.iter_mut().find(|(id, _)| *id == 1) {
            let mut colour = [0.0, 0.0, 0.0];
            if world.hands.right_controls.grip >= 0.5 {
                light.position = world.player.right_hand.model.position.into();
                let trigger = world.hands.right_controls.trigger.clamp(0.5, 1.0);
                colour = [trigger, trigger, trigger];
            }

            light.colour = colour;
        }

        control_player(&mut world.player, &mut world.physics_manager, &world.hands, world.delta);

        // Its so fucking dirty but works, engine should handle this through some sorta system or wtv
        if let Some(song_id) = self.radio_sound {
            if let Some(christmas_song) = world.sound_manager.playing_sounds.iter_mut().find(|s| s.id == song_id) {
                if let Some(radio) = world.world_objects.get(self.radio_object) {
                    if let Some(position) = world.physics_manager.get_rigid_pos_rot(radio.physics_object.rigidbody) {
                        christmas_song.world_position = position.0;
                    }
                }
            }
        }
    }
}

fn rainbow(t: f32) -> [f32; 3] {
    use std::f32::consts::TAU;

    [
        0.5 + 0.5 * t.sin(),
        0.5 + 0.5 * (t + TAU / 3.0).sin(),        // 120°
        0.5 + 0.5 * (t + 2.0 * TAU / 3.0).sin(),  // 240°
    ]
}


#[cfg(not(target_os = "android"))]
fn main() { // Dont use AppHandle from the game engine, Rust will complain
    run((), MyGame { radio_object: 0, radio_sound: None }).unwrap();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: feather_vr::AppHandle) {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1"); }
    if let Err(e) = run(app, MyGame { radio_object: 0, radio_sound: None }) {
        eprintln!("Game crashed: {e:?}");
    }
}

use vr_rust_game_engine::prelude::*;

struct MyGame;

impl Game for MyGame {
    fn name(&self) -> &str {
        "Example Game"
    }

    fn init(&mut self, world: &mut World, render_context: &mut RenderContext) {
        println!("Init, world has {} objects!", world.get_world().len());

        let ground_material = render_context.load_material_bytes(include_bytes!("../assets/grass-3937-in-architextures.jpg"));

        // Sphere and cube built in, gun is not
        let mut sphere = Model::load(&render_context.device, "sphere.glb").expect("Couldn't load sphere");
        let mut cube   = Model::load(&render_context.device, "cube.glb").expect("Couldn't load cube");
        let mut gun    = Model::load_bytes(&render_context.device, include_bytes!("../assets/gun.glb")).expect("Couldn't load gun");

        sphere.scale = Vec3::new(0.5, 0.5, 0.5);
        sphere.position = Vec3::new(0.0, 20.0, 0.0);
        cube.scale = Vec3::new(100.0, 0.1, 100.0);
        gun.scale = Vec3::new(0.05, 0.05, 0.05);
        gun.position = Vec3::new(0.0, 2.0, 5.0);

        world.spawn(sphere.clone(), Body::Dynamic);
        world.spawn(sphere, Body::Dynamic);
        world.spawn(gun, Body::Static);

        let mut ground = cube;
        ground.set_mat(ground_material);
        ground.uv_scale = Vec2::new(100.0, 100.0);
        world.spawn(ground, Body::Static);

        world.add_light([0.0, 5.0, 0.0], [0.0, 0.0, 1.0], 10.0, 100.0);
    }

    fn update(&mut self, world: &mut World, session: &Session<Vulkan>) {
        // The light is gay
        if let Some((_, light)) = world.lighting.iter_mut().find(|(id, _)| *id == 0) {
            light.colour = rainbow(world.time);
        }

        if world.hands.left_controls.touchpad { world.actions.rumble(session, true,  40.0,  40); }
        if world.hands.right_controls.touchpad { world.actions.rumble(session, false, 40.0, 40); }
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
    run((), MyGame).unwrap();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: vr_rust_game_engine::AppHandle) {
    unsafe { std::env::set_var("RUST_BACKTRACE", "1"); }
    if let Err(e) = run(app, MyGame) {
        eprintln!("Game crashed: {e:?}");
    }
}

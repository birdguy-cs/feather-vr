mod actions;
mod math;
mod rendering;
mod session;
mod world;
mod models;
#[cfg(not(target_os = "android"))]
mod window;
mod logging;
mod physics_manager;
mod player;
mod sound;

#[cfg(target_os = "android")]
pub type AppHandle = android_activity::AndroidApp;
#[cfg(not(target_os = "android"))]
pub type AppHandle = ();

use glam::Vec4;
use openxr::PlatformInfo;

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
    borrow::Cow,
};

use anyhow::Error;

use crate::rendering::create_depth_buffer;

// What is provided to games
pub use world::{World, GameObject, Body};
pub use player::Player;
pub use physics_manager::PhysicsManager;
pub use rendering::{RenderContext, Light};
pub use models::Model;
pub use glam::{Vec3, Vec2, Quat, EulerRot};
pub use openxr::{Session, Vulkan};
pub use actions::*;
pub use sound::*;

#[derive(Debug, Clone)]
pub enum BootLogo {
    Engine {
        time: f32,
    },
    Custom {
        time: f32,
        svg: Cow<'static, [u8]>,
        scale: f32,
    },
    Disabled,
}

impl Default for BootLogo {
    fn default() -> Self {
        BootLogo::Engine { time: 5.0 }
    }
}

impl BootLogo {
    pub fn time(&self) -> Option<f32> {
        match self {
            BootLogo::Engine { time } | BootLogo::Custom { time, .. } => Some(*time),
            BootLogo::Disabled => None,
        }
    }
}

// Game implements this and the engine owns everything and gives it to u
pub trait Game {
    fn player_stats(&self) -> (Vec3, f32, f32) { (Vec3::new(0.0, 3.0, 0.0), 0.5, 0.1) }    // Player origin, height, radius
    fn name(&self) -> &str { "Example Game" }
    fn init(&mut self, _world: &mut World, _render_context: &mut RenderContext) {}
    fn update(&mut self, _world: &mut World, _session: &Session<Vulkan>) {}
    fn boot_logo(&self) -> BootLogo { BootLogo::default() }
}

pub mod prelude {
    pub use crate::{
        run,
        Game,
        World,
        RenderContext,
        Model,
        Vec3,
        Vec2,
        Quat,
        Player,
        Light,
        GameObject,
        Session,
        Vulkan,
        Body,
        AppHandle,
        PhysicsManager,
        XRHands,
        EulerRot,
        BootLogo,
        Sound,
    };
}

const VIEW_TYPE: openxr::ViewConfigurationType = openxr::ViewConfigurationType::PRIMARY_STEREO;

const VIEW_COUNT: u32 = 2;

#[allow(unused_variables)]
pub fn run(app: AppHandle, mut game: impl Game) -> Result<(), Error> {
    #[cfg(target_os = "android")]
    let mut android_state = AndroidState::default();
    #[cfg(target_os = "android")]
    while !(android_state.resumed && android_state.has_window) {
        pump_android(&app, Duration::from_millis(100), &mut android_state);
        if android_state.destroy { return Ok(()); }
    }

    #[cfg(not(target_os = "android"))]
    let ctrlc_request_exit = create_ctrlc_handler();
    #[cfg(target_os = "android")]
    let ctrlc_request_exit = Arc::new(AtomicBool::new(false));

    // Platform info shii
    #[cfg(target_os = "android")]
    let platform_info = unsafe {
        openxr::AndroidPlatformInfo::new(app.vm_as_ptr(), app.activity_as_ptr())
    };
    #[cfg(not(target_os = "android"))]
    let platform_info = ();

    #[cfg(not(target_os = "android"))]
    let xr_entry = openxr::Entry::linked(&platform_info).unwrap();
    #[cfg(target_os = "android")]
    let xr_entry = unsafe { openxr::Entry::load(&platform_info) }
        .expect("Couldn't load libopenxr_loader.so");

    let xr_instance = create_openxr_instance(&xr_entry, &platform_info, game.name())?;
    let _debug_utils = indite::DebugUtils::new(&xr_entry, &xr_instance);

    // Request a form factor from the device (HMD, Handheld, etc.)
    let xr_system = xr_instance
        .system(openxr::FormFactor::HEAD_MOUNTED_DISPLAY)
        .unwrap();

    // Check what blend mode is valid for this device (opaque vs transparent displays). We'll just
    // take the first one available!
    let environment_blend_mode = xr_instance
        .enumerate_environment_blend_modes(xr_system, VIEW_TYPE)
        .unwrap()[0];

    let mut render_context = RenderContext::new(&xr_instance, xr_system);
    let mut session_bundle = session::create_session(&xr_instance, xr_system, &render_context);

    let views = xr_instance
        .enumerate_view_configuration_views(
            xr_system,
            openxr::ViewConfigurationType::PRIMARY_STEREO,
        )
        .unwrap();

    let width = views[0].recommended_image_rect_width;
    let height = views[0].recommended_image_rect_height;

    render_context.depth_buffer = Some(create_depth_buffer(&render_context.device, width, height));

    // Main loop
    let mut event_storage = openxr::EventDataBuffer::new();
    let mut session_running = false;

    // Create the game world and the window
    let pstats = game.player_stats();
    let mut game_world = World::new(&render_context.device, actions::create_action_set(&xr_instance, &session_bundle.session), pstats.0, (pstats.1, pstats.2));
    #[cfg(not(target_os = "android"))]
    let window: Option<window::Window> = Some(window::create_window(game.name().to_string()));
    #[cfg(target_os = "android")]
    let window: Option<String> = None;

    let mut initialized = false;

    // Bootlogo shit
    let boot_logo = render_context.create_boot_logo(&game.boot_logo());
    let mut boot_logo_index: Option<usize> = None;
    let mut boot_logo_time = game.boot_logo().time().unwrap_or(0.0);
    let mut last_tick = Instant::now();
    
    if let Some(boot_logo) = boot_logo {
        let mut logo = Model::load(&render_context.device, "plane.glb").expect("Couldn't load plane model");
        logo.set_mat(boot_logo);
    
        boot_logo_index = Some(game_world.models.len());
        game_world.models.push(logo);
    }

    loop {
        if !handle_ctrlc(&ctrlc_request_exit, &session_bundle.session) {
            break;
        }
    
        #[cfg(target_os = "android")]
        {
            let timeout = if session_running { Duration::ZERO } else { Duration::from_millis(100) };
            pump_android(&app, timeout, &mut android_state);
            if android_state.destroy { break; }
        }
    
        if !handle_instance_events(
            &xr_instance,
            &session_bundle.session,
            &mut event_storage,
            &mut session_running,
        ) {
            break;
        }
    
        #[cfg(not(target_os = "android"))]
        if let Some(window) = &window {
            if window.exit.load(Ordering::Relaxed) {
                break;
            }
        }
    
        if !session_running {
            #[cfg(not(target_os = "android"))]
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }

        // Handle deltatime
        let now = Instant::now();
        game_world.delta = (now - last_tick).as_secs_f32();
        last_tick = now;

        if !initialized && boot_logo_time <= 0.0 {
            game.init(&mut game_world, &mut render_context);
            initialized = true;
        }

        if boot_logo_time <= 0.0 {
            if initialized {
                game.update(&mut game_world, &session_bundle.session);
                game_world.tick();
            }
        } else {
            boot_logo_time -= game_world.delta;

            if let Some(bl_index) = boot_logo_index {
                if boot_logo_time <= 0.0 {
                    game_world.models.remove(bl_index);
                    boot_logo_index = None;
                } else {
                    let look = game_world.player.look();
                    let forward = look * Vec3::NEG_Z;
        
                    let logo = &mut game_world.models[bl_index];

                    // We subtract 1 from the boot logo time cause it looks really strange otherwise and I dont know why but it works and looks nice
                    let logo_colour = ((boot_logo_time - 1.0) / 4.0).clamp(0.0, 1.0);

                    // Shift the colour of the logo to fade to black (if i decide to fix oppacity use that too!)
                    logo.colour_shift = Vec4::new(logo_colour, logo_colour, logo_colour, 1.0);

                    logo.position = game_world.player.head_world() + forward * 2.0;
                    logo.rotation = look * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
                }
            }
        }

        rendering::render_frame(
            environment_blend_mode,
            &render_context,
            &mut session_bundle,
            &mut game_world,
            #[cfg(not(target_os = "android"))]
            &window,
        );
    }

    #[cfg(not(target_os = "android"))]
    if let Some(window) = window {
        window.close();
    }
    println!("exiting cleanly");
    Ok(())
}

fn create_openxr_instance(xr_entry: &openxr::Entry, platform_info: &dyn openxr::PlatformInfo, game_name: &str) -> Result<openxr::Instance, Error> {
    // OpenXR will fail to initialize if we ask for an extension that OpenXR can't provide! So we
    // need to check all our extensions before initializing OpenXR with them. Note that even if the
    // extension is present, it's still possible you may not be able to use it. For example: the
    // hand tracking extension may be present, but the hand sensor might not be plugged in or turned
    // on. There are often additional checks that should be made before using certain features!
    let available_extensions = match xr_entry.enumerate_extensions() {
        Ok(exts) => exts,
        Err(openxr::sys::Result::ERROR_RUNTIME_UNAVAILABLE) => {
            popup_bail!("No active OpenXR runtime found.");
        }
        Err(e) => {
            popup_bail!("Failed to enumerate extensions due to an unexpected error: {:?}", e);
        }
    };

    // If a required extension isn't present, you want to ditch out here! It's possible something
    // like your rendering API might not be provided by the active runtime. APIs like OpenGL don't
    // have universal support.
    if !available_extensions.khr_vulkan_enable2 {
        popup_bail!("Vulkan OpenXR extension not available");
    }

    let mut enabled_extensions = openxr::ExtensionSet::default();
    enabled_extensions.khr_vulkan_enable2 = true;

    #[cfg(target_os = "android")]
    {
        if !available_extensions.khr_android_create_instance {
            popup_bail!("XR_KHR_android_create_instance not available");
        }
        enabled_extensions.khr_android_create_instance = true;
    }

    enabled_extensions.ext_debug_utils = true;

    // TODO: Only enable debugging when given debugging flags
    // let core_validation_layer_name = "XR_APILAYER_LUNARG_core_validation";

    let xr_instance = xr_entry
        .create_instance(
            &openxr::ApplicationInfo {
                application_name: game_name,
                application_version: 0,
                engine_name: "FVR engine",
                engine_version: 0,
                api_version: openxr::Version::new(1, 0, 0),
            },
            &enabled_extensions,
            &[],
            platform_info,
        )
        .unwrap();
    let instance_props = xr_instance.properties().unwrap();
    println!(
        "loaded openxr runtime: {} {}",
        instance_props.runtime_name, instance_props.runtime_version
    );

    Ok(xr_instance)
}

fn create_ctrlc_handler() -> Arc<AtomicBool> {
    let ctrlc_request_exit = Arc::new(AtomicBool::new(false));
    let r = ctrlc_request_exit.clone();

    let handler = move || r.store(true, Ordering::Relaxed);
    ctrlc::set_handler(handler).unwrap();

    ctrlc_request_exit
}

fn handle_ctrlc(
    ctrlc_request_exit: &Arc<AtomicBool>,
    xr_session: &openxr::Session<openxr::Vulkan>,
) -> bool {
    // Check for ctrl-c
    if ctrlc_request_exit.load(Ordering::Relaxed) {
        println!("ctrl-c requesting exit");

        // The OpenXR runtime may want to perform a smooth transition between scenes, so we
        // can't necessarily exit instantly. Instead, we must notify the runtime of our
        // intent and wait for it to tell us when we're actually done.
        match xr_session.request_exit() {
            Ok(()) => {}
            Err(openxr::sys::Result::ERROR_SESSION_NOT_RUNNING) => return false,
            Err(e) => popup_panic!("{}", e),
        }
    }

    true
}

fn handle_instance_events(
    xr_instance: &openxr::Instance,
    xr_session: &openxr::Session<openxr::Vulkan>,
    event_storage: &mut openxr::EventDataBuffer,
    session_running: &mut bool,
) -> bool {
    while let Some(event) = xr_instance.poll_event(event_storage).unwrap() {
        match event {
            openxr::Event::SessionStateChanged(e) => {
                // Session state change is where we can begin and end sessions, as well as
                // find quit messages!
                // println!("entered state {:?}", e.state());
                match e.state() {
                    openxr::SessionState::READY => {
                        xr_session.begin(VIEW_TYPE).unwrap();
                        *session_running = true;
                    }
                    openxr::SessionState::STOPPING => {
                        xr_session.end().unwrap();
                        *session_running = false;
                    }
                    openxr::SessionState::EXITING | openxr::SessionState::LOSS_PENDING => {
                        return false;
                    }
                    _ => {}
                }
            }
            openxr::Event::InstanceLossPending(_) => {
                return false;
            }
            openxr::Event::EventsLost(e) => {
                println!("lost {} events", e.lost_event_count());
            }
            _ => {}
        }
    }

    true
}

// Oculus / OpenXR support
#[cfg(target_os = "android")]
fn pump_android(app: &android_activity::AndroidApp, timeout: Duration, state: &mut AndroidState) {
    use android_activity::{InputStatus, MainEvent, PollEvent};

    app.poll_events(Some(timeout), |ev| {
        if let PollEvent::Main(main_ev) = ev {
            match main_ev {
                MainEvent::Resume { .. } => state.resumed = true,
                MainEvent::Pause => state.resumed = false,
                MainEvent::InitWindow { .. } => state.has_window = true,
                MainEvent::TerminateWindow { .. } => state.has_window = false,
                MainEvent::Destroy => state.destroy = true,
                _ => {}
            }
        }
    });

    // Drain input so the system doesn't think you're hung.
    // android-activity 0.6+ (iterator API):
    if let Ok(mut iter) = app.input_events_iter() {
        while iter.next(|_event| InputStatus::Unhandled) {}
    }
    // android-activity <= 0.5 instead:
    // app.input_events(|_e| InputStatus::Unhandled);
}

#[cfg(target_os = "android")]
#[derive(Default)]
struct AndroidState { resumed: bool, has_window: bool, destroy: bool }

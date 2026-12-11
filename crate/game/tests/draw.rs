//! A test that draws on the GPU: a red square on black, rendered offscreen and
//! read back. It needs a GPU adapter: Metal on macOS, or Mesa's lavapipe on
//! Linux through the dev shell's window run environment.

use {
    bevy::{
        app::PluginsState,
        asset::RenderAssetUsages,
        audio::AudioPlugin,
        camera::{ClearColorConfig, RenderTarget},
        gilrs::GilrsPlugin,
        image::Image,
        prelude::{
            App, Assets, Camera, Camera2d, Color, DefaultPlugins, On, PluginGroup, Sprite, Vec2,
            WindowPlugin, default,
        },
        render::{
            RenderPlugin,
            pipelined_rendering::PipelinedRenderingPlugin,
            render_resource::TextureFormat,
            view::screenshot::{Screenshot, ScreenshotCaptured},
        },
        tasks::tick_global_task_pools_on_main_thread,
        window::ExitCondition,
        winit::WinitPlugin,
    },
    std::sync::{Arc, Mutex, PoisonError},
};

const SIZE: u32 = 64;

/// Updates run before the capture, so the square's pipeline is ready.
const WARM_FRAMES: u32 = 10;

/// Updates allowed for the capture to arrive.
const CAPTURE_FRAMES: u32 = 120;

/// The app without a window, drawing into a `SIZE` x `SIZE` image.
fn offscreen() -> App {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .build()
            .disable::<WinitPlugin>()
            .disable::<AudioPlugin>()
            .disable::<GilrsPlugin>()
            .disable::<PipelinedRenderingPlugin>()
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                close_when_requested: false,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            }),
    );

    // What `App::run` does before its runner: wait for the GPU adapter.
    while app.plugins_state() == PluginsState::Adding {
        tick_global_task_pools_on_main_thread();
    }

    app.finish();
    app.cleanup();

    app
}

#[test]
fn draw_a_red_square_on_black() {
    let mut app = offscreen();
    let mut target = Image::new_target_texture(SIZE, SIZE, TextureFormat::Rgba8UnormSrgb, None);

    target.asset_usage = RenderAssetUsages::RENDER_WORLD;

    let target = app.world_mut().resource_mut::<Assets<Image>>().add(target);
    let side = f32::from(u16::try_from(SIZE / 2).expect("the side fits"));

    app.world_mut().spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        RenderTarget::from(target.clone()),
    ));
    app.world_mut().spawn(Sprite::from_color(
        Color::srgb(1.0, 0.0, 0.0),
        Vec2::splat(side),
    ));

    for _ in 0..WARM_FRAMES {
        app.update();
    }

    let captured = Arc::new(Mutex::new(None));
    let slot = captured.clone();

    app.world_mut().spawn(Screenshot::image(target)).observe(
        move |screenshot: On<ScreenshotCaptured>| {
            *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(screenshot.image.clone());
        },
    );

    let mut image = None;

    for _ in 0..CAPTURE_FRAMES {
        app.update();
        image = captured
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();

        if image.is_some() {
            break;
        }
    }

    let image = image.expect("the capture arrives");
    let centre = image
        .get_color_at(SIZE / 2, SIZE / 2)
        .expect("the centre is in the image")
        .to_srgba();
    let corner = image
        .get_color_at(0, 0)
        .expect("the corner is in the image")
        .to_srgba();

    assert_eq!((image.width(), image.height()), (SIZE, SIZE), "the capture is the target's size");
    assert!(
        centre.red > 0.9 && centre.green < 0.1 && centre.blue < 0.1,
        "the centre is red, not {centre:?}"
    );
    assert!(
        corner.red < 0.1 && corner.green < 0.1 && corner.blue < 0.1,
        "the corner is black, not {corner:?}"
    );
}

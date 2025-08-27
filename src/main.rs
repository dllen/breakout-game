use bevy::{
    core_pipeline::{bloom::BloomSettings, tonemapping::Tonemapping},
    pbr::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
    render::render_resource::Face,
    window::PrimaryWindow,
};
use rand::seq::SliceRandom;
use rand::thread_rng;

// Constants
const PADDLE_SIZE: Vec3 = Vec3::new(140.0, 18.0, 35.0); // 更大更厚的击球板
const PADDLE_SPEED: f32 = 500.0;
const PADDLE_PADDING: f32 = 60.0;

const BALL_SIZE: Vec3 = Vec3::new(20.0, 20.0, 20.0);
const BALL_SPEED: f32 = 250.0;
const BALL_STARTING_POSITION: Vec3 = Vec3::new(0.0, -100.0, 0.0);

const BRICK_HEIGHT: f32 = 35.0; // Increased height for better 3D effect
const BRICK_DEPTH: f32 = 25.0; // Deeper bricks for more 3D appearance
const BRICK_ROWS: usize = 6;
const BRICK_COLUMNS: usize = 18;
const BRICK_SPACING: f32 = 3.0; // Tighter spacing for better visual density
const BRICK_OFFSET_TOP: f32 = 150.0; // Start bricks lower from top

const WALL_THICKNESS: f32 = 10.0;
// Wall color will be randomly selected

// Components
#[derive(Component)]
struct Paddle {
    speed: f32,
}

#[derive(Component)]
struct Ball {
    velocity: Vec3,
}

#[derive(Component, Clone, Copy)]
enum PowerUpType {
    SpeedBoost,
    ExtraLife,
}

#[derive(Component)]
struct PowerUpBall {
    velocity: Vec3,
    power_type: PowerUpType,
}

#[derive(Component)]
struct Collider;

#[derive(Component)]
struct Size(Vec3);

#[derive(Component)]
struct Brick {
    points: u32,
    material_type: u32,
    creation_time: f32,
}

#[derive(Component)]
struct ScoreText;

#[derive(Resource)]
pub struct Score(pub u32);

#[derive(Resource)]
struct GameState {
    score: u32,
    level: u32,
    lives: u32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "打砖块".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::rgb(0.02, 0.02, 0.05)))
        .insert_resource(DirectionalLightShadowMap { size: 4096 })
        .insert_resource(Score(0))
        .insert_resource(GameState {
            score: 0,
            level: 1,
            lives: 3,
        })
        .add_systems(Startup, (setup, setup_score, setup_environment))
        .add_systems(
            Update,
            (
                move_paddle,
                move_ball,
                move_power_up_balls,
                check_for_collisions,
                collect_power_ups,
                check_win_condition,
                update_score_display,
                handle_ball_lost,
                cleanup_power_ups,
                animate_ball_color,
                animate_power_ups,
                animate_materials,
                animate_paddle_transform,
                animate_brick_materials,
                close_on_esc,
            ),
        )
        .run();
}

fn setup_score(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::FlexEnd,
                ..default()
            },
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                TextBundle::from_sections([
                    TextSection {
                        value: "Score: ".to_string(),
                        style: TextStyle {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            color: Color::WHITE,
                        },
                    },
                    TextSection {
                        value: "0".to_string(),
                        style: TextStyle {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            color: Color::WHITE,
                        },
                    },
                    TextSection {
                        value: " Level: ".to_string(),
                        style: TextStyle {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            color: Color::WHITE,
                        },
                    },
                    TextSection {
                        value: "1".to_string(),
                        style: TextStyle {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            color: Color::WHITE,
                        },
                    },
                    TextSection {
                        value: " Lives: ".to_string(),
                        style: TextStyle {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            color: Color::WHITE,
                        },
                    },
                    TextSection {
                        value: "3".to_string(),
                        style: TextStyle {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            color: Color::rgb(1.0, 0.3, 0.3), // 红色显示生命
                        },
                    },
                ])
                .with_style(Style {
                    margin: UiRect::all(Val::Px(15.0)),
                    ..default()
                }),
                ScoreText, // 将 ScoreText 组件添加到实际的 Text 实体上
            ));
        });
}

fn generate_level(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    window_height: f32,
    window_width: f32,
) {
    // Calculate brick width to fit the window with proper margins
    let usable_width = window_width * 0.8; // Use 80% of window width
    let total_spacing_width = (BRICK_COLUMNS - 1) as f32 * BRICK_SPACING;
    let brick_width = (usable_width - total_spacing_width) / BRICK_COLUMNS as f32;
    let brick_size = Vec3::new(brick_width, BRICK_HEIGHT, BRICK_DEPTH);

    let left_edge = -usable_width / 2.0;
    let top_edge = window_height / 2.0 - BRICK_OFFSET_TOP;

    println!(
        "Generating bricks: window {}x{}, brick size {:?}",
        window_width, window_height, brick_size
    );

    for row in 0..BRICK_ROWS {
        let y_position = top_edge - (row as f32 * (brick_size.y + BRICK_SPACING));

        for column in 0..BRICK_COLUMNS {
            let brick_position = Vec3::new(
                left_edge + column as f32 * (brick_size.x + BRICK_SPACING) + brick_size.x / 2.0,
                y_position,
                0.0,
            );

            println!("Brick at position: {:?}", brick_position);

            // Different point values based on row
            let points = ((BRICK_ROWS - row) * 10) as u32;

            // Create a brick mesh
            let brick_mesh = meshes.add(shape::Box::new(1.0, 1.0, 1.0).try_into().unwrap());

            // Create advanced PBR brick material with sophisticated properties
            let base_color = get_random_rainbow_color();
            let row_factor = row as f32 / (BRICK_ROWS - 1) as f32;
            let column_factor = column as f32 / (BRICK_COLUMNS - 1) as f32;

            // Create different material types based on position
            let material_type = (row + column) % 4;

            let brick_material = match material_type {
                0 => {
                    // Neon Metallic bricks - Strong glow with metallic reflection
                    materials.add(StandardMaterial {
                        base_color: Color::rgb(
                            base_color.r() * 0.7 + 0.3,
                            base_color.g() * 0.7 + 0.3,
                            base_color.b() * 0.7 + 0.3,
                        ),
                        emissive: base_color * (0.4 + row_factor * 0.6), // Strong initial glow
                        metallic: 0.9 + row_factor * 0.1,                // Very metallic
                        perceptual_roughness: 0.05 + column_factor * 0.1, // Very smooth
                        reflectance: 0.95,
                        alpha_mode: AlphaMode::Opaque,
                        double_sided: false,
                        cull_mode: Some(Face::Back),
                        unlit: false,
                        fog_enabled: true,
                        ..default()
                    })
                }
                1 => {
                    // Glowing Ceramic bricks - Soft breathing glow
                    materials.add(StandardMaterial {
                        base_color: Color::rgb(
                            (base_color.r() * 1.1).min(1.0),
                            (base_color.g() * 1.1).min(1.0),
                            (base_color.b() * 1.1).min(1.0),
                        ),
                        emissive: base_color * (0.3 + row_factor * 0.4), // Medium glow
                        metallic: 0.1,                                   // Slightly metallic
                        perceptual_roughness: 0.15 + column_factor * 0.2, // Smooth ceramic
                        reflectance: 0.6,
                        alpha_mode: AlphaMode::Opaque,
                        double_sided: false,
                        cull_mode: Some(Face::Back),
                        unlit: false,
                        fog_enabled: true,
                        ..default()
                    })
                }
                2 => {
                    // Crystal/Gem bricks - Intense pulsing glow
                    materials.add(StandardMaterial {
                        base_color: Color::rgb(
                            (base_color.r() * 1.3).min(1.0),
                            (base_color.g() * 1.3).min(1.0),
                            (base_color.b() * 1.3).min(1.0),
                        ),
                        emissive: base_color * (0.6 + row_factor * 0.8), // Very strong glow
                        metallic: 0.2,
                        perceptual_roughness: 0.02, // Mirror-like surface
                        reflectance: 0.98,          // Maximum reflectance
                        alpha_mode: AlphaMode::Opaque,
                        double_sided: false,
                        cull_mode: Some(Face::Back),
                        unlit: false,
                        fog_enabled: true,
                        ..default()
                    })
                }
                _ => {
                    // Plasma/Energy bricks - Pulsing energy effect
                    materials.add(StandardMaterial {
                        base_color: Color::rgb(
                            base_color.r() * 0.8 + 0.2,
                            base_color.g() * 0.8 + 0.2,
                            base_color.b() * 0.8 + 0.2,
                        ),
                        emissive: base_color * (0.5 + row_factor * 0.5), // Strong glow
                        metallic: 0.3,                                   // Slightly metallic
                        perceptual_roughness: 0.3 + column_factor * 0.2, // Medium roughness
                        reflectance: 0.7,
                        alpha_mode: AlphaMode::Opaque,
                        double_sided: false,
                        cull_mode: Some(Face::Back),
                        unlit: false,
                        fog_enabled: true,
                        ..default()
                    })
                }
            };

            // Add slight random rotation for more organic feel
            let random_rotation = Quat::from_rotation_z((rand::random::<f32>() - 0.5) * 0.1)
                * Quat::from_rotation_y((rand::random::<f32>() - 0.5) * 0.05);

            // Spawn the brick with enhanced 3D properties
            commands.spawn((
                PbrBundle {
                    mesh: brick_mesh,
                    material: brick_material,
                    transform: Transform {
                        translation: brick_position,
                        rotation: random_rotation,
                        scale: brick_size,
                    },
                    ..default()
                },
                Brick {
                    points,
                    material_type: material_type as u32,
                    creation_time: 0.0, // Will be set by animation system
                },
                Collider,
                Size(brick_size),
            ));
        }
    }
}

fn spawn_power_up_ball(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    position: Vec3,
) {
    // Power-up balls fall downward with random angle (15-60 degrees from vertical)
    let angle_degrees = 15.0 + rand::random::<f32>() * 45.0; // 15-60 degrees
    let angle_radians = angle_degrees.to_radians();

    // Randomly choose left or right direction
    let direction = if rand::random::<bool>() { 1.0 } else { -1.0 };

    let speed = 120.0;
    let velocity = Vec3::new(
        direction * angle_radians.sin() * speed, // Horizontal component
        -angle_radians.cos() * speed,            // Vertical component (downward)
        0.0,
    );

    // Create a random rotation for visual interest
    let rotation = Quat::from_rotation_x(rand::random::<f32>() * std::f32::consts::PI)
        * Quat::from_rotation_y(rand::random::<f32>() * std::f32::consts::PI);

    // Randomly choose power-up type (70% speed boost, 30% extra life)
    let power_type = if rand::random::<f32>() < 0.3 {
        PowerUpType::ExtraLife
    } else {
        PowerUpType::SpeedBoost
    };

    // Create different shapes and colors based on type
    let (power_up_mesh, power_up_color, scale) = match power_type {
        PowerUpType::SpeedBoost => {
            // Blue diamond for speed boost
            let mesh = meshes.add(
                shape::UVSphere {
                    radius: 1.0,
                    sectors: 6,
                    stacks: 6,
                }
                .try_into()
                .unwrap(),
            );
            (mesh, Color::rgb(0.2, 0.6, 1.0), Vec3::splat(10.0))
        }
        PowerUpType::ExtraLife => {
            // Red heart-like shape for extra life
            let mesh = meshes.add(
                shape::UVSphere {
                    radius: 1.0,
                    sectors: 8,
                    stacks: 8,
                }
                .try_into()
                .unwrap(),
            );
            (mesh, Color::rgb(1.0, 0.2, 0.3), Vec3::splat(12.0))
        }
    };

    commands.spawn((
        PbrBundle {
            mesh: power_up_mesh,
            material: materials.add(StandardMaterial {
                base_color: power_up_color,
                emissive: power_up_color * 1.5, // Very bright glow
                metallic: 0.95,
                perceptual_roughness: 0.05,
                reflectance: 0.9,
                alpha_mode: AlphaMode::Opaque,
                double_sided: true,
                cull_mode: None,
                unlit: false,
                fog_enabled: true,
                ..default()
            }),
            transform: Transform {
                translation: position,
                rotation,
                scale,
            },
            ..default()
        },
        PowerUpBall {
            velocity,
            power_type,
        },
        Collider,
        Size(Vec3::splat(20.0)),
    ));
}

fn move_power_up_balls(mut query: Query<(&mut Transform, &mut PowerUpBall)>, time: Res<Time>) {
    for (mut transform, power_up) in &mut query {
        transform.translation += power_up.velocity * time.delta_seconds();
    }
}

fn collect_power_ups(
    mut commands: Commands,
    mut ball_query: Query<&mut Ball>,
    power_up_query: Query<(Entity, &Transform, &Size, &PowerUpBall), With<PowerUpBall>>,
    paddle_query: Query<(&Transform, &Size), (With<Paddle>, Without<PowerUpBall>)>,
    mut game_state: ResMut<GameState>,
) {
    let (paddle_transform, paddle_size) = paddle_query.single();

    for (power_up_entity, power_up_transform, power_up_size, power_up_ball) in &power_up_query {
        let collision = collide_sphere_aabb(
            power_up_transform.translation,
            power_up_size.0.x / 2.0,
            paddle_transform.translation,
            paddle_size.0 / 2.0,
        );

        if collision.is_some() {
            // Apply power-up effect based on type
            match power_up_ball.power_type {
                PowerUpType::SpeedBoost => {
                    // Increase ball speed
                    for mut ball in &mut ball_query {
                        ball.velocity *= 1.2;
                    }
                    println!("Speed boost collected! Ball speed increased.");
                }
                PowerUpType::ExtraLife => {
                    // Add extra life
                    game_state.lives += 1;
                    println!("Extra life collected! Lives: {}", game_state.lives);
                }
            }
            commands.entity(power_up_entity).despawn();
        }
    }
}

fn get_random_rainbow_color() -> Color {
    let colors = [
        Color::rgb(1.0, 0.2, 0.2), // Bright Red
        Color::rgb(1.0, 0.6, 0.0), // Orange
        Color::rgb(1.0, 0.9, 0.1), // Yellow
        Color::rgb(0.2, 1.0, 0.2), // Bright Green
        Color::rgb(0.2, 0.6, 1.0), // Sky Blue
        Color::rgb(0.4, 0.2, 0.8), // Purple
        Color::rgb(1.0, 0.2, 0.8), // Magenta
        Color::rgb(0.0, 0.8, 0.8), // Cyan
        Color::rgb(1.0, 0.4, 0.0), // Deep Orange
        Color::rgb(0.6, 1.0, 0.2), // Lime Green
    ];
    *colors.choose(&mut thread_rng()).unwrap()
}

fn get_random_bright_color() -> Color {
    Color::rgb(
        0.5 + rand::random::<f32>() * 0.5, // 0.5-1.0
        0.5 + rand::random::<f32>() * 0.5, // 0.5-1.0
        0.5 + rand::random::<f32>() * 0.5, // 0.5-1.0
    )
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    // Advanced camera with HDR and tone mapping
    commands.spawn((
        Camera3dBundle {
            camera: Camera {
                hdr: true, // Enable HDR for better PBR rendering
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, 500.0).looking_at(Vec3::ZERO, Vec3::Y),
            projection: OrthographicProjection {
                scale: 1.0,
                near: -1000.0,
                far: 1000.0,
                ..default()
            }
            .into(),
            tonemapping: Tonemapping::AcesFitted, // Better tone mapping for HDR
            ..default()
        },
        BloomSettings {
            intensity: 0.4,
            low_frequency_boost: 0.8,
            low_frequency_boost_curvature: 0.95,
            high_pass_frequency: 1.0,
            prefilter_settings: bevy::core_pipeline::bloom::BloomPrefilterSettings {
                threshold: 0.4,
                threshold_softness: 0.3,
            },
            composite_mode: bevy::core_pipeline::bloom::BloomCompositeMode::EnergyConserving,
        },
    ));

    // Main directional light with shadows
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            color: Color::rgb(1.0, 0.95, 0.8),
            illuminance: 8000.0,
            shadows_enabled: true,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 0.6,
        },
        transform: Transform::from_xyz(200.0, 300.0, 200.0).looking_at(Vec3::ZERO, Vec3::Y),
        cascade_shadow_config: CascadeShadowConfigBuilder {
            first_cascade_far_bound: 200.0,
            maximum_distance: 1000.0,
            ..default()
        }
        .into(),
        ..default()
    });

    // Secondary fill light for softer shadows
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            color: Color::rgb(0.7, 0.8, 1.0),
            illuminance: 2000.0,
            shadows_enabled: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 0.6,
        },
        transform: Transform::from_xyz(-100.0, 200.0, 150.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    // Ambient light for global illumination
    commands.insert_resource(AmbientLight {
        color: Color::rgb(0.4, 0.5, 0.7),
        brightness: 0.3,
    });

    let window = window_query.single();
    let window_width = window.width();
    let window_height = window.height();

    // Spawn ultra-premium 3D paddle with brilliant materials
    let paddle_color = Color::rgb(1.0, 0.98, 0.05); // Ultra bright electric gold
    let paddle_position = Vec3::new(0.0, -window_height / 2.0 + PADDLE_PADDING, 0.0);
    println!(
        "Creating paddle at position: {:?} with size: {:?}",
        paddle_position, PADDLE_SIZE
    );

    // Create enhanced 3D mesh with beveled appearance
    let paddle_mesh = meshes.add(shape::Box::new(1.0, 1.0, 1.0).try_into().unwrap());

    commands.spawn((
        Paddle {
            speed: PADDLE_SPEED,
        },
        Collider,
        Size(PADDLE_SIZE),
        PbrBundle {
            mesh: paddle_mesh,
            material: materials.add(StandardMaterial {
                base_color: paddle_color,
                emissive: paddle_color * 0.9, // Intense brilliant glow
                metallic: 0.99,               // Near-perfect metallic for liquid chrome look
                perceptual_roughness: 0.01,   // Ultra-smooth mirror finish
                reflectance: 0.99,            // Maximum reflectance for brilliant shine
                alpha_mode: AlphaMode::Opaque,
                double_sided: false,
                cull_mode: Some(Face::Back),
                unlit: false,
                fog_enabled: true,
                ..default()
            }),
            transform: Transform::from_xyz(paddle_position.x, paddle_position.y, paddle_position.z)
                .with_scale(PADDLE_SIZE), // Keep paddle horizontal, no rotation
            ..default()
        },
    ));

    // Spawn ball with glowing effect
    let ball_color = get_random_bright_color();
    println!(
        "Creating ball at position: {:?} with size: {:?}",
        BALL_STARTING_POSITION, BALL_SIZE
    );

    commands.spawn((
        PbrBundle {
            mesh: meshes.add(
                shape::UVSphere {
                    radius: 1.0,
                    sectors: 32,
                    stacks: 16,
                }
                .try_into()
                .unwrap(),
            ),
            material: materials.add(StandardMaterial {
                base_color: ball_color,
                emissive: ball_color * 0.8, // Strong glow
                metallic: 0.3,              // Slightly metallic
                perceptual_roughness: 0.05, // Very smooth for reflections
                reflectance: 0.95,
                alpha_mode: AlphaMode::Opaque,
                double_sided: false,
                cull_mode: Some(Face::Back),
                unlit: false,
                fog_enabled: true,
                ..default()
            }),
            transform: Transform::from_translation(BALL_STARTING_POSITION).with_scale(BALL_SIZE),
            ..default()
        },
        Ball {
            velocity: {
                let angle = (rand::random::<f32>() - 0.5) * 0.8; // Random angle between -0.4 and 0.4 radians
                Vec3::new(angle.sin(), angle.cos().abs(), 0.0).normalize() * BALL_SPEED
            },
        },
        Size(BALL_SIZE),
    ));

    // Generate initial level
    generate_level(
        &mut commands,
        &mut meshes,
        &mut materials,
        window.height(),
        window.width(),
    );

    // Advanced wall material with realistic PBR properties
    let wall_color = Color::rgb(0.4, 0.5, 0.7);
    let wall_material = materials.add(StandardMaterial {
        base_color: wall_color,
        emissive: wall_color * 0.2,
        metallic: 0.7,              // Metallic walls for reflections
        perceptual_roughness: 0.25, // Smooth but not mirror-like
        reflectance: 0.8,
        alpha_mode: AlphaMode::Opaque,
        double_sided: false,
        cull_mode: Some(Face::Back),
        unlit: false,
        fog_enabled: true,
        ..default()
    });

    println!(
        "Creating walls for window: {}x{}",
        window_width, window_height
    );

    // Left wall
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(shape::Box::new(1.0, 1.0, 1.0).try_into().unwrap()),
            material: wall_material.clone(),
            transform: Transform::from_xyz(-window_width / 2.0 + WALL_THICKNESS / 2.0, 0.0, 0.0)
                .with_scale(Vec3::new(
                    WALL_THICKNESS,
                    window_height + WALL_THICKNESS,
                    30.0,
                )),
            ..default()
        },
        Collider,
        Size(Vec3::new(
            WALL_THICKNESS,
            window_height + WALL_THICKNESS,
            30.0,
        )),
    ));

    // Right wall
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(shape::Box::new(1.0, 1.0, 1.0).try_into().unwrap()),
            material: wall_material.clone(),
            transform: Transform::from_xyz(window_width / 2.0 - WALL_THICKNESS / 2.0, 0.0, 0.0)
                .with_scale(Vec3::new(
                    WALL_THICKNESS,
                    window_height + WALL_THICKNESS,
                    30.0,
                )),
            ..default()
        },
        Collider,
        Size(Vec3::new(
            WALL_THICKNESS,
            window_height + WALL_THICKNESS,
            30.0,
        )),
    ));

    // Top wall
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(shape::Box::new(1.0, 1.0, 1.0).try_into().unwrap()),
            material: wall_material,
            transform: Transform::from_xyz(0.0, window_height / 2.0 - WALL_THICKNESS / 2.0, 0.0)
                .with_scale(Vec3::new(
                    window_width + WALL_THICKNESS,
                    WALL_THICKNESS,
                    30.0,
                )),
            ..default()
        },
        Collider,
        Size(Vec3::new(
            window_width + WALL_THICKNESS,
            WALL_THICKNESS,
            30.0,
        )),
    ));
}

fn move_paddle(
    keyboard_input: Res<Input<KeyCode>>,
    mut query: Query<(&mut Transform, &Paddle)>,
    time: Res<Time>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    let window = window_query.single();
    let window_width = window.width();
    let half_paddle_width = PADDLE_SIZE.x / 2.0;
    let min_x = -window_width / 2.0 + half_paddle_width;
    let max_x = window_width / 2.0 - half_paddle_width;

    for (mut transform, paddle) in &mut query {
        let mut direction = 0.0;

        if keyboard_input.pressed(KeyCode::Left) || keyboard_input.pressed(KeyCode::A) {
            direction -= 1.0;
        }

        if keyboard_input.pressed(KeyCode::Right) || keyboard_input.pressed(KeyCode::D) {
            direction += 1.0;
        }

        let new_x = (transform.translation.x + direction * paddle.speed * time.delta_seconds())
            .clamp(min_x, max_x);

        transform.translation.x = new_x;
    }
}

fn move_ball(
    _commands: Commands,
    mut ball_query: Query<(&mut Transform, &mut Ball, &Size)>,
    time: Res<Time>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    let window = window_query.single();
    let window_width = window.width();
    let window_height = window.height();

    for (mut transform, mut ball, ball_size) in &mut ball_query {
        // Move ball
        transform.translation += ball.velocity * time.delta_seconds();

        let ball_radius = ball_size.0.x / 2.0;
        let half_width = window_width / 2.0;
        let half_height = window_height / 2.0;

        // Left and right wall bouncing
        if transform.translation.x - ball_radius <= -half_width + WALL_THICKNESS {
            transform.translation.x = -half_width + WALL_THICKNESS + ball_radius;
            ball.velocity.x = -ball.velocity.x * 0.95; // Slight energy loss
        } else if transform.translation.x + ball_radius >= half_width - WALL_THICKNESS {
            transform.translation.x = half_width - WALL_THICKNESS - ball_radius;
            ball.velocity.x = -ball.velocity.x * 0.95;
        }

        // Top wall bouncing
        if transform.translation.y + ball_radius >= half_height - WALL_THICKNESS {
            transform.translation.y = half_height - WALL_THICKNESS - ball_radius;
            ball.velocity.y = -ball.velocity.y * 0.95;
        }

        // Bottom wall - Lose a life
        if transform.translation.y < -half_height - PADDLE_PADDING {
            // This will be handled by the new life system
            // Mark ball for reset (we'll handle this in a separate system)
            transform.translation.y = -half_height - PADDLE_PADDING - 100.0; // Move ball off screen
        }

        // Maintain minimum speed to prevent ball from getting stuck
        let current_speed = ball.velocity.length();
        if current_speed < BALL_SPEED * 0.5 {
            ball.velocity = ball.velocity.normalize() * BALL_SPEED * 0.7;
        } else if current_speed > BALL_SPEED * 1.5 {
            ball.velocity = ball.velocity.normalize() * BALL_SPEED * 1.3;
        }
    }
}

fn collide_sphere_aabb(
    sphere_center: Vec3,
    sphere_radius: f32,
    aabb_center: Vec3,
    aabb_half_extents: Vec3,
) -> Option<Vec3> {
    // Calculate the closest point on the AABB to the sphere center
    let closest_point = Vec3::new(
        sphere_center.x.clamp(
            aabb_center.x - aabb_half_extents.x,
            aabb_center.x + aabb_half_extents.x,
        ),
        sphere_center.y.clamp(
            aabb_center.y - aabb_half_extents.y,
            aabb_center.y + aabb_half_extents.y,
        ),
        sphere_center.z.clamp(
            aabb_center.z - aabb_half_extents.z,
            aabb_center.z + aabb_half_extents.z,
        ),
    );

    // Calculate the distance between the sphere center and the closest point on the AABB
    let distance_sq = sphere_center.distance_squared(closest_point);

    // If the distance squared is less than the sphere's radius squared, we have a collision
    if distance_sq < sphere_radius * sphere_radius {
        // Calculate the collision normal (pointing from the closest point to the sphere center)
        let normal = if distance_sq > 0.0 {
            (sphere_center - closest_point).normalize_or_zero()
        } else {
            // If the sphere is exactly at the closest point, use the direction from AABB center to sphere
            (sphere_center - aabb_center).normalize_or_zero()
        };

        if normal != Vec3::ZERO {
            return Some(normal);
        }
    }

    None
}

fn check_for_collisions(
    mut commands: Commands,
    mut ball_query: Query<(&mut Ball, &mut Transform, &Size), Without<Collider>>,
    collider_query: Query<
        (Entity, &Transform, &Size, Option<&Brick>, Option<&Paddle>),
        With<Collider>,
    >,
    mut score: ResMut<Score>,
    mut game_state: ResMut<GameState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Get the ball's transform and size
    let (mut ball, mut ball_transform, ball_size) = match ball_query.get_single_mut() {
        Ok(ball) => ball,
        Err(_) => return, // No ball found, nothing to do
    };

    let ball_radius = ball_size.0.x.max(ball_size.0.y) * 0.5; // Use largest dimension for radius
    let ball_center = ball_transform.translation;

    // Check collisions with all colliders
    for (entity, transform, size, brick_opt, paddle_opt) in collider_query.iter() {
        let collider_half_extents = size.0 * 0.5; // Half extents for AABB
        let collider_center = transform.translation;

        // Check for collision between ball and AABB
        if let Some(collision_normal) = collide_sphere_aabb(
            ball_center,
            ball_radius,
            collider_center,
            collider_half_extents,
        ) {
            // Handle collision with walls (entities without Brick or Paddle components)
            if brick_opt.is_none() && paddle_opt.is_none() {
                // Wall collision - simple reflection
                ball.velocity =
                    ball.velocity - 2.0 * ball.velocity.dot(collision_normal) * collision_normal;

                // Apply slight energy loss for realism
                ball.velocity *= 0.98;

                // Move ball out of collision
                let separation_distance = ball_radius + 2.0;
                ball_transform.translation = collider_center
                    + collision_normal * (collider_half_extents.length() + separation_distance);

                return; // Only handle one collision per frame
            }
            // Handle collision with brick
            if let Some(brick) = brick_opt {
                // Update score
                let points_earned = brick.points;
                game_state.score += points_earned;
                score.0 = game_state.score; // Keep both in sync

                println!(
                    "Brick hit! Points earned: {}, Total score: {}",
                    points_earned, game_state.score
                );

                // Remove the brick
                commands.entity(entity).despawn();

                // Spawn a power-up ball occasionally (15% chance)
                if rand::random::<f32>() < 0.15 {
                    spawn_power_up_ball(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        transform.translation,
                    );
                }

                // More realistic brick collision - determine which face was hit
                let ball_to_brick = ball_center - collider_center;
                let abs_diff = ball_to_brick.abs();

                // Determine collision face based on which axis has the smallest penetration
                let collision_face = if abs_diff.x / collider_half_extents.x
                    > abs_diff.y / collider_half_extents.y
                {
                    // Hit on left or right side
                    Vec3::new(ball_to_brick.x.signum(), 0.0, 0.0)
                } else {
                    // Hit on top or bottom
                    Vec3::new(0.0, ball_to_brick.y.signum(), 0.0)
                };

                // Reflect velocity based on collision face
                if collision_face.x != 0.0 {
                    ball.velocity.x = -ball.velocity.x;
                } else {
                    ball.velocity.y = -ball.velocity.y;
                }

                // Add slight randomness to prevent predictable patterns
                let randomness = (rand::random::<f32>() - 0.5) * 0.1;
                ball.velocity.x += randomness;
                ball.velocity = ball.velocity.normalize() * ball.velocity.length();

                // Move ball out of collision
                ball_transform.translation = ball_center
                    + collision_face * (collider_half_extents + Vec3::splat(ball_radius + 2.0));

                // Only handle one collision per frame
                return;
            }

            // Handle collision with paddle
            if paddle_opt.is_some() {
                // Calculate hit position on paddle (-1.0 to 1.0)
                let paddle_width = collider_half_extents.x * 2.0;
                let hit_pos = (ball_center.x - collider_center.x) / (paddle_width / 2.0);
                let hit_pos = hit_pos.clamp(-1.0, 1.0);

                // Calculate bounce angle based on hit position
                let max_bounce_angle = std::f32::consts::PI / 3.0; // 60 degrees max
                let bounce_angle = hit_pos * max_bounce_angle;

                // Calculate new velocity direction
                let speed = ball.velocity.length();
                let new_direction = Vec3::new(
                    bounce_angle.sin(),
                    bounce_angle.cos().abs(), // Always bounce upward
                    0.0,
                )
                .normalize();

                // Apply slight speed increase on paddle hit
                ball.velocity = new_direction * (speed * 1.05).min(BALL_SPEED * 1.4);

                // Move ball out of collision
                ball_transform.translation.y =
                    collider_center.y + collider_half_extents.y + ball_radius + 1.0;

                return; // Only handle one collision per frame
            }
        }
    }
}

fn update_score_display(game_state: Res<GameState>, mut query: Query<&mut Text, With<ScoreText>>) {
    for mut text in &mut query {
        text.sections[1].value = game_state.score.to_string();
        text.sections[3].value = game_state.level.to_string();
        text.sections[5].value = game_state.lives.to_string();
    }
}

fn handle_ball_lost(
    mut ball_query: Query<(&mut Ball, &mut Transform), With<Ball>>,
    mut game_state: ResMut<GameState>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    let window = window_query.get_single().unwrap();
    let half_height = window.height() / 2.0;

    for (mut ball, mut transform) in &mut ball_query {
        // Check if ball is off screen (lost)
        if transform.translation.y < -half_height - PADDLE_PADDING - 50.0 {
            // Lose a life
            if game_state.lives > 0 {
                game_state.lives -= 1;
                println!("Life lost! Lives remaining: {}", game_state.lives);

                if game_state.lives > 0 {
                    // Reset ball for next attempt
                    transform.translation = BALL_STARTING_POSITION;
                    let angle = (rand::random::<f32>() - 0.5) * 0.5;
                    ball.velocity =
                        Vec3::new(angle.sin(), angle.cos(), 0.0).normalize() * BALL_SPEED;
                } else {
                    // Game Over - reset level
                    println!("Game Over! Restarting level...");
                    game_state.lives = 3; // Reset lives for new attempt
                    transform.translation = BALL_STARTING_POSITION;
                    let angle = (rand::random::<f32>() - 0.5) * 0.5;
                    ball.velocity =
                        Vec3::new(angle.sin(), angle.cos(), 0.0).normalize() * BALL_SPEED;
                }
            }
        }
    }
}

fn cleanup_power_ups(
    mut commands: Commands,
    power_up_query: Query<(Entity, &Transform), With<PowerUpBall>>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    let window = window_query.get_single().unwrap();
    let half_height = window.height() / 2.0;

    for (entity, transform) in &power_up_query {
        // Remove power-ups that have fallen off the bottom of the screen
        if transform.translation.y < -half_height - 100.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn check_win_condition(
    mut commands: Commands,
    brick_query: Query<Entity, With<Brick>>,
    mut ball_query: Query<(&mut Ball, &mut Transform)>,
    mut game_state: ResMut<GameState>,
    _meshes: ResMut<Assets<Mesh>>,
    _materials: ResMut<Assets<StandardMaterial>>,
) {
    if brick_query.iter().next().is_none() {
        // Level completed!
        game_state.level += 1;
        game_state.lives = 3; // Reset lives for new level
        println!("Level {} completed! Lives reset to 3.", game_state.level);

        // Despawn all bricks
        for brick_entity in brick_query.iter() {
            commands.entity(brick_entity).despawn();
        }

        // Reset ball position and velocity
        for (mut ball, mut transform) in &mut ball_query {
            ball.velocity =
                Vec3::new(rand::random::<f32>() * 2.0 - 1.0, -1.0, 0.0).normalize() * BALL_SPEED;
            transform.translation = BALL_STARTING_POSITION;
        }

        // For now, just print a message
        println!(
            "Level {} completed! Would generate next level here.",
            game_state.level
        );
    }
}

fn animate_ball_color(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    ball_query: Query<&Handle<StandardMaterial>, With<Ball>>,
) {
    for material_handle in &ball_query {
        if let Some(material) = materials.get_mut(material_handle) {
            let time_factor = time.elapsed_seconds() * 2.0;
            let base_color = Color::rgb(
                0.5 + (time_factor.sin() * 0.5 + 0.5) * 0.5,
                0.5 + ((time_factor + 2.0).sin() * 0.5 + 0.5) * 0.5,
                0.5 + ((time_factor + 4.0).sin() * 0.5 + 0.5) * 0.5,
            );
            material.base_color = base_color;
            material.emissive = base_color * 0.5;
        }
    }
}

fn animate_power_ups(time: Res<Time>, mut query: Query<&mut Transform, With<PowerUpBall>>) {
    for mut transform in &mut query {
        // Rotate power-ups for visual appeal
        transform.rotation *= Quat::from_rotation_y(time.delta_seconds() * 3.0);
        transform.rotation *= Quat::from_rotation_x(time.delta_seconds() * 2.0);

        // Slight pulsing scale effect
        let pulse = 1.0 + (time.elapsed_seconds() * 4.0).sin() * 0.1;
        transform.scale = Vec3::splat(10.0 * pulse);
    }
}

fn setup_environment(mut commands: Commands) {
    // Add some point lights for dynamic lighting
    commands.spawn(PointLightBundle {
        point_light: PointLight {
            color: Color::rgb(1.0, 0.8, 0.6),
            intensity: 2000.0,
            range: 800.0,
            radius: 10.0,
            shadows_enabled: true,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 0.6,
        },
        transform: Transform::from_xyz(0.0, 200.0, 100.0),
        ..default()
    });

    // Add colored accent lights
    commands.spawn(PointLightBundle {
        point_light: PointLight {
            color: Color::rgb(0.6, 0.8, 1.0),
            intensity: 1000.0,
            range: 400.0,
            radius: 5.0,
            shadows_enabled: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 0.6,
        },
        transform: Transform::from_xyz(-300.0, 100.0, 50.0),
        ..default()
    });

    commands.spawn(PointLightBundle {
        point_light: PointLight {
            color: Color::rgb(1.0, 0.6, 0.8),
            intensity: 1000.0,
            range: 400.0,
            radius: 5.0,
            shadows_enabled: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 0.6,
        },
        transform: Transform::from_xyz(300.0, 100.0, 50.0),
        ..default()
    });
}

fn animate_materials(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    paddle_query: Query<&Handle<StandardMaterial>, With<Paddle>>,
    power_up_query: Query<&Handle<StandardMaterial>, With<PowerUpBall>>,
) {
    let time_factor = time.elapsed_seconds();

    // Animate paddle material with ultra-premium effects
    for material_handle in &paddle_query {
        if let Some(material) = materials.get_mut(material_handle) {
            // Intense pulsing glow effect
            let glow_intensity = 0.9 + (time_factor * 1.5).sin() * 0.4; // Strong breathing glow
            material.emissive = Color::rgb(1.0, 0.98, 0.05) * glow_intensity;

            // Dynamic metallic shimmer with high values
            material.metallic = 0.97 + (time_factor * 1.0).sin() * 0.03;
            material.perceptual_roughness = 0.005 + (time_factor * 0.6).cos().abs() * 0.015;

            // Brilliant color temperature variation
            let temp_shift = (time_factor * 0.4).sin() * 0.08;
            let brightness_boost = 1.0 + (time_factor * 2.0).sin() * 0.1; // Brightness pulsing
            material.base_color = Color::rgb(
                (1.0 + temp_shift * 0.5).clamp(0.95, 1.0) * brightness_boost,
                (0.98 + temp_shift * 0.3).clamp(0.9, 1.0) * brightness_boost,
                (0.05 + temp_shift * 0.2).clamp(0.02, 0.15) * brightness_boost,
            );

            // Dynamic reflectance for extra shine
            material.reflectance = 0.98 + (time_factor * 0.7).cos() * 0.02;
        }
    }

    // Animate power-up materials
    for material_handle in &power_up_query {
        if let Some(material) = materials.get_mut(material_handle) {
            // Pulsing emissive effect
            let pulse = 1.0 + (time_factor * 4.0).sin() * 0.3;
            material.emissive = material.base_color * pulse;

            // Varying metallic properties
            material.metallic = 0.9 + (time_factor * 2.0).cos() * 0.1;
            material.perceptual_roughness = 0.02 + (time_factor * 1.5).sin().abs() * 0.03;
        }
    }
}

fn animate_paddle_transform(
    _time: Res<Time>,
    mut paddle_query: Query<&mut Transform, With<Paddle>>,
    _keyboard_input: Res<Input<KeyCode>>,
) {
    // Keep paddle completely horizontal and stable
    for mut transform in &mut paddle_query {
        // No rotation - keep paddle horizontal
        transform.rotation = Quat::IDENTITY;

        // Keep original scale - no size changes
        transform.scale = PADDLE_SIZE;
    }
}

fn animate_brick_materials(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut brick_query: Query<(&mut Brick, &Handle<StandardMaterial>, &Transform)>,
) {
    let time_factor = time.elapsed_seconds();

    for (mut brick, material_handle, transform) in &mut brick_query {
        if brick.creation_time == 0.0 {
            brick.creation_time = time_factor;
        }

        if let Some(material) = materials.get_mut(material_handle) {
            let brick_age = time_factor - brick.creation_time;
            let position_factor =
                (transform.translation.x * 0.005 + transform.translation.y * 0.008).sin();
            let breathing_factor = (brick_age * 1.5 + position_factor * 0.5).sin();

            // Store original base color for calculations
            let base_color = material.base_color;

            match brick.material_type {
                0 => {
                    // Neon Metallic bricks - Intense breathing glow
                    let glow_intensity = 0.6 + breathing_factor * 0.4; // 0.2 to 1.0
                    material.emissive = base_color * glow_intensity;

                    // Subtle metallic variation for depth
                    material.metallic = 0.9 + (brick_age * 0.2 + position_factor).sin() * 0.05;
                    material.perceptual_roughness = 0.05 + (brick_age * 0.1).cos().abs() * 0.03;
                }
                1 => {
                    // Glowing Ceramic bricks - Soft breathing effect
                    let glow_intensity = 0.4 + breathing_factor * 0.3; // 0.1 to 0.7
                    material.emissive = base_color * glow_intensity;

                    // Gentle surface variation
                    material.perceptual_roughness =
                        0.2 + (brick_age * 0.3 + position_factor).sin() * 0.05;
                }
                2 => {
                    // Crystal bricks - Dramatic pulsing with color shifts
                    let pulse_intensity = 0.8 + breathing_factor * 0.6; // 0.2 to 1.4
                    material.emissive = base_color * pulse_intensity;

                    // Add color temperature variation
                    let temp_shift = (brick_age * 0.8 + position_factor * 2.0).sin() * 0.1;
                    material.base_color = Color::rgb(
                        (base_color.r() + temp_shift * 0.2).clamp(0.0, 1.0),
                        (base_color.g() + temp_shift * 0.1).clamp(0.0, 1.0),
                        (base_color.b() - temp_shift * 0.1).clamp(0.0, 1.0),
                    );

                    // Dynamic reflectance for extra sparkle
                    material.reflectance = 0.95 + (brick_age * 2.0).cos() * 0.05;
                }
                _ => {
                    // Plasma/Energy bricks - Chaotic energy pulsing
                    let energy_pulse = 0.5 + breathing_factor * 0.4 + (brick_age * 3.0).sin() * 0.2;
                    material.emissive = base_color * energy_pulse.clamp(0.1, 1.2);

                    // Chaotic surface properties
                    material.metallic = 0.3 + (brick_age * 0.7 + position_factor * 1.5).sin() * 0.2;
                    material.perceptual_roughness = 0.4 + (brick_age * 0.5).cos().abs() * 0.3;

                    // Subtle color shifting for energy effect
                    let energy_shift = (brick_age * 1.2 + position_factor).sin() * 0.05;
                    material.base_color = Color::rgb(
                        (base_color.r() + energy_shift).clamp(0.0, 1.0),
                        (base_color.g() - energy_shift * 0.5).clamp(0.0, 1.0),
                        (base_color.b() + energy_shift * 1.5).clamp(0.0, 1.0),
                    );
                }
            }
        }
    }
}

fn close_on_esc(mut exit: EventWriter<bevy::app::AppExit>, keyboard_input: Res<Input<KeyCode>>) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        exit.send(bevy::app::AppExit);
    }
}

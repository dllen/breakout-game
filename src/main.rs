use bevy::{
    prelude::*,
    sprite::collide_aabb::{collide, Collision},
    sprite::MaterialMesh2dBundle,
    window::PrimaryWindow,
};
use rand::Rng;

// Constants
const PADDLE_SIZE: Vec2 = Vec2::new(150.0, 20.0);
const PADDLE_COLOR: Color = Color::rgb(0.3, 0.3, 0.7);
const PADDLE_SPEED: f32 = 700.0;
const PADDLE_PADDING: f32 = 60.0;

const BALL_SIZE: Vec2 = Vec2::new(30.0, 30.0);
const BALL_COLOR: Color = Color::rgb(1.0, 0.5, 0.5);
const BALL_SPEED: f32 = 300.0;
const BALL_STARTING_POSITION: Vec3 = Vec3::new(0.0, -50.0, 0.0);

const BRICK_HEIGHT: f32 = 15.0;
// Removed unused constant
const BRICK_ROWS: usize = 14;
const BRICK_COLUMNS: usize = 24;
const BRICK_SPACING: f32 = 5.0;  // Less spacing between bricks
const BRICK_OFFSET_TOP: f32 = 50.0;  // Start bricks lower

const WALL_THICKNESS: f32 = 10.0;
const WALL_COLOR: Color = Color::rgb(0.8, 0.8, 0.8);

// Components
#[derive(Component)]
struct Paddle {
    speed: f32,
}

#[derive(Component)]
struct Ball {
    velocity: Vec3,
}

#[derive(Component)]
struct PowerUpBall {
    velocity: Vec3,
}

#[derive(Component)]
struct Collider;

#[derive(Component)]
struct Brick {
    points: u32,
}

#[derive(Resource)]
struct Score(u32);

#[derive(Component)]
struct ScoreText;

#[derive(Resource)]
struct GameState {
    score: u32,
    level: u32,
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
        .insert_resource(Score(0))
        .insert_resource(GameState { score: 0, level: 1 })
        .add_systems(Startup, (setup, setup_score))
        .add_systems(
            Update,
            (
                move_paddle,
                move_ball,
                move_power_up_balls,
                check_for_collisions,
                collect_power_ups,
                cleanup_power_ups,
                check_win_condition,
                update_score_display,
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
                justify_content: JustifyContent::FlexEnd, // Align children to the right
                align_items: AlignItems::FlexEnd,      // Align children to the bottom
                ..default()
            },
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                TextBundle::from_section(
                    "Score: 0\nLevel: 1",
                    TextStyle {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 40.0,
                        color: Color::WHITE,
                    },
                )
                .with_style(Style {
                    margin: UiRect::all(Val::Px(15.0)),
                    ..default()
                }),
                ScoreText,
            ));
        });
}

fn generate_level(
    commands: &mut Commands,
    _materials: &mut ResMut<Assets<ColorMaterial>>,
    window_height: f32,
    window_width: f32,
) {
    let brick_colors = [
        Color::rgb(0.8, 0.2, 0.2), // Red
        Color::rgb(0.2, 0.8, 0.2), // Green
        Color::rgb(0.2, 0.2, 0.8), // Blue
        Color::rgb(0.8, 0.8, 0.2), // Yellow
        Color::rgb(0.8, 0.2, 0.8), // Purple
    ];
    
    // Calculate brick width to fit the window
    let total_spacing_width = (BRICK_COLUMNS - 1) as f32 * BRICK_SPACING;
    let brick_width = (window_width - total_spacing_width - WALL_THICKNESS * 2.0) / BRICK_COLUMNS as f32;
    let brick_size = Vec2::new(brick_width, BRICK_HEIGHT);

    let total_width = window_width - WALL_THICKNESS * 2.0;
    let left_edge = -total_width / 2.0;
    let top_edge = window_height / 2.0 - BRICK_OFFSET_TOP;
    
    for row in 0..BRICK_ROWS {
        let y_position = top_edge - (row as f32 * (BRICK_HEIGHT + BRICK_SPACING));
        
        for column in 0..BRICK_COLUMNS {
            // Always generate bricks to fill the space
            let brick_position = Vec3::new(
                left_edge + column as f32 * (brick_size.x + BRICK_SPACING) + brick_size.x / 2.0,
                y_position,
                0.0,
            );
            
            // Select color based on row for better visual distinction
            let color_index = row % brick_colors.len();
            let brick_color = brick_colors[color_index];
            
            // Different point values based on row
            let points = ((BRICK_ROWS - row) * 10) as u32;

            commands.spawn((
                SpriteBundle {
                    sprite: Sprite {
                        color: brick_color,
                        ..default()
                    },
                    transform: Transform {
                        translation: brick_position,
                        scale: brick_size.extend(1.0),
                        ..default()
                    },
                    ..default()
                },
                Brick { points },
                Collider,
            ));
        }
    }
}

fn spawn_power_up_ball(commands: &mut Commands, position: Vec3) {
    // Random angle for the power-up ball
    let angle = rand::random::<f32>() * std::f32::consts::PI * 2.0;
    let velocity = Vec3::new(angle.cos(), angle.sin(), 0.0).normalize() * 150.0;
    
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(1.0, 1.0, 0.0), // Yellow color for power-up
                ..default()
            },
            transform: Transform {
                translation: position,
                scale: Vec3::new(20.0, 20.0, 1.0), // Smaller than regular ball
                ..default()
            },
            ..default()
        },
        PowerUpBall { velocity },
        Collider,
    ));
}

fn move_power_up_balls(
    mut query: Query<(&mut Transform, &mut PowerUpBall)>,
    time: Res<Time>,
) {
    for (mut transform, power_up) in &mut query {
        transform.translation += power_up.velocity * time.delta_seconds();
    }
}

fn cleanup_power_ups(
    mut commands: Commands,
    query: Query<(Entity, &Transform), With<PowerUpBall>>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    let window = window_query.single();
    let half_height = window.height() / 2.0;
    
    for (entity, transform) in &query {
        // Remove power-ups that go below the screen
        if transform.translation.y < -half_height - 50.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn collect_power_ups(
    mut commands: Commands,
    mut ball_query: Query<&mut Ball>,
    power_up_query: Query<(Entity, &Transform), With<PowerUpBall>>,
    paddle_query: Query<&Transform, (With<Paddle>, Without<PowerUpBall>)>,
) {
    let paddle_transform = paddle_query.single();
    let paddle_size = PADDLE_SIZE;
    
    for (entity, power_up_transform) in &power_up_query {
        // Check collision with paddle
        let collision = collide(
            power_up_transform.translation,
            Vec2::new(20.0, 20.0), // Power-up size
            paddle_transform.translation,
            paddle_size,
        );
        
        if collision.is_some() {
            // Apply power-up effect (e.g., increase ball speed)
            for mut ball in &mut ball_query {
                ball.velocity = ball.velocity.normalize() * (ball.velocity.length() * 1.2);
            }
            commands.entity(entity).despawn();
        }
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    _game_state: ResMut<GameState>,
) {
    // Camera
    commands.spawn(Camera2dBundle::default());

    let window = window_query.single();
    let window_width = window.width();
    let window_height = window.height();

    // Spawn paddle
    commands.spawn((
        SpriteBundle {
            transform: Transform {
                translation: Vec3::new(0.0, -window_height / 2.0 + PADDLE_PADDING, 0.0),
                scale: PADDLE_SIZE.extend(1.0),
                ..default()
            },
            sprite: Sprite {
                color: PADDLE_COLOR,
                ..default()
            },
            ..default()
        },
        Paddle {
            speed: PADDLE_SPEED,
        },
        Collider,
    ));

    // Spawn ball
    commands.spawn((
        MaterialMesh2dBundle {
            mesh: meshes.add(shape::Circle::default().into()).into(),
            material: materials.add(ColorMaterial::from(BALL_COLOR)),
            transform: Transform {
                translation: BALL_STARTING_POSITION,
                scale: Vec3::splat(BALL_SIZE.x / 2.0),
                ..default()
            },
            ..default()
        },
        Ball {
            velocity: Vec3::new(0.0, -1.0, 0.0).normalize() * BALL_SPEED,
        },
        Collider,
    ));

    // Generate initial level
    generate_level(
        &mut commands,
        &mut materials,
        window.height(),
        window.width(),
    );

    // Spawn walls
    // Left wall
    commands.spawn((
        SpriteBundle {
            transform: Transform {
                translation: Vec3::new(-window_width / 2.0, 0.0, 0.0),
                scale: Vec3::new(WALL_THICKNESS, window_height, 1.0),
                ..default()
            },
            sprite: Sprite {
                color: WALL_COLOR,
                ..default()
            },
            ..default()
        },
        Collider,
    ));

    // Right wall
    commands.spawn((
        SpriteBundle {
            transform: Transform {
                translation: Vec3::new(window_width / 2.0, 0.0, 0.0),
                scale: Vec3::new(WALL_THICKNESS, window_height, 1.0),
                ..default()
            },
            sprite: Sprite {
                color: WALL_COLOR,
                ..default()
            },
            ..default()
        },
        Collider,
    ));

    // Top wall
    commands.spawn((
        SpriteBundle {
            transform: Transform {
                translation: Vec3::new(0.0, window_height / 2.0, 0.0),
                scale: Vec3::new(window_width, WALL_THICKNESS, 1.0),
                ..default()
            },
            sprite: Sprite {
                color: WALL_COLOR,
                ..default()
            },
            ..default()
        },
        Collider,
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
    mut ball_query: Query<(&mut Transform, &mut Ball)>,
    time: Res<Time>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    let window = window_query.single();
    let window_height = window.height();
    let window_width = window.width();
    
    for (mut transform, mut ball) in &mut ball_query {
        // Move ball
        transform.translation += ball.velocity * time.delta_seconds();
        
        // Bounce off walls and paddle
        let ball_radius = BALL_SIZE.x / 2.0;
        let half_width = window_width / 2.0 - ball_radius;
        let half_height = window_height / 2.0 - ball_radius;
        
        // Left and right walls
        if transform.translation.x.abs() > half_width {
            ball.velocity.x = -ball.velocity.x;
            transform.translation.x = transform.translation.x.signum() * half_width;
        }
        
        // Top wall
        if transform.translation.y > half_height {
            ball.velocity.y = -ball.velocity.y.abs();
            transform.translation.y = half_height;
        }
        
        // Bottom wall - Game over
        if transform.translation.y < -half_height - PADDLE_PADDING {
            // Reset ball position and velocity
            transform.translation = BALL_STARTING_POSITION;
            ball.velocity = Vec3::new(0.0, -1.0, 0.0).normalize() * BALL_SPEED;
        }
    }
}

fn check_for_collisions(
    mut commands: Commands,
    mut q: ParamSet<(
        Query<(&mut Ball, &mut Transform)>,
        Query<(Entity, &Transform, Option<&Brick>, Option<&Paddle>), With<Collider>>,
    )>,
    mut score: ResMut<Score>,
    mut game_state: ResMut<GameState>,
) {
    // We need to use a `ParamSet` to query the ball's position and velocity simultaneously with other colliders.
    // This is because the ball itself has a `Collider` component, and Rust's borrowing rules prevent querying the same
    // component mutably and immutably in the same scope.
    // By using a `ParamSet`, we can temporarily release the borrow on the ball's query to iterate through all colliders,
    // and then re-acquire it to apply changes.

    let ball_query = q.p0();
    if ball_query.is_empty() {
        return;
    }
    let ball_transform = ball_query.single().1.clone();
    let ball_velocity = ball_query.single().0.velocity;
    let ball_size = ball_transform.scale.truncate();

    for (collider_entity, transform, maybe_brick, maybe_paddle) in q.p1().iter() {
        // Skip self-collision check
        if ball_transform.translation == transform.translation {
            continue;
        }

        let collision = collide(
            ball_transform.translation,
            ball_size,
            transform.translation,
            transform.scale.truncate(),
        );

        if let Some(collision) = collision {
            let mut new_velocity = ball_velocity;

            // Handle brick destruction and scoring
            if let Some(brick) = maybe_brick {
                score.0 += brick.points;
                game_state.score = score.0;
                commands.entity(collider_entity).despawn();
                if rand::thread_rng().gen::<f32>() < 0.3 {
                    spawn_power_up_ball(&mut commands, transform.translation);
                }
            }

            // Ball reflection logic
            if maybe_paddle.is_some() {
                // Paddle collision: Calculate reflection based on impact point
                let paddle_center = transform.translation.x;
                let ball_center = ball_transform.translation.x;
                let offset = (ball_center - paddle_center) / (PADDLE_SIZE.x / 2.0);
                let max_angle = std::f32::consts::FRAC_PI_2 * 0.8; // 72 degrees
                let angle = offset * max_angle;

                let mut new_vel_2d = Vec2::new(angle.sin(), angle.cos()).normalize();
                
                // Ensure the ball always moves upwards after hitting the paddle
                new_vel_2d.y = new_vel_2d.y.abs();

                new_velocity = new_vel_2d.extend(0.0) * ball_velocity.length();
            } else {
                // Wall or brick collision: Simple reflection
                match collision {
                    Collision::Left | Collision::Right => new_velocity.x *= -1.0,
                    Collision::Top | Collision::Bottom => new_velocity.y *= -1.0,
                    Collision::Inside => { /* Do nothing */ }
                }
            }

            // Re-acquire mutable access to the ball to apply changes
            let mut ball_query = q.p0();
            let (mut ball, mut transform) = ball_query.single_mut();

            ball.velocity = new_velocity;

            // Prevent sticking by moving ball slightly away from the collider
            let mut direction = (ball_transform.translation - transform.translation).normalize_or_zero();
            if direction.length_squared() < 0.001 {
                direction = Vec3::Y; // Default to moving up if perfectly overlapped
            }
            transform.translation += direction * 0.1;

            break; // Only handle one collision per frame to avoid complex interactions
        }
    }

}

fn update_score_display(
    game_state: Res<GameState>,
    mut query: Query<&mut Text, With<ScoreText>>,
) {
    for mut text in &mut query {
        text.sections[0].value = format!("Score: {}\nLevel: {}", game_state.score, game_state.level);
    }
}

fn check_win_condition(
    mut commands: Commands,
    brick_query: Query<Entity, With<Brick>>,
    mut ball_query: Query<(&mut Ball, &mut Transform)>,    
    mut game_state: ResMut<GameState>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    if brick_query.iter().next().is_none() {
        // Level completed!
        game_state.level += 1;
        println!("Level {} completed!", game_state.level);
        
        // Despawn existing bricks before generating a new level
        for entity in brick_query.iter() {
            commands.entity(entity).despawn();
        }

        // Reset ball position and velocity
        for (mut ball, mut transform) in &mut ball_query {
            ball.velocity = Vec3::new(
                rand::random::<f32>() * 2.0 - 1.0,
                -1.0,
                0.0,
            ).normalize() * BALL_SPEED;
            transform.translation = BALL_STARTING_POSITION;
        }
        
        // Generate new level with more bricks
        let window = window_query.single();
        generate_level(&mut commands, &mut materials, window.height(), window.width());
    }
}

fn close_on_esc(
    mut exit: EventWriter<bevy::app::AppExit>,
    keyboard_input: Res<Input<KeyCode>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        exit.send(bevy::app::AppExit);
    }
}

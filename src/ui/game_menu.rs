//! Splash, menu principal e telas de configuração.
//!
//! Cada tela é um estado próprio em [`MenuState`] e registra suas entidades
//! com `DespawnOnExit`, então trocar de tela já limpa a anterior — não existe
//! nenhum sistema manual de limpeza aqui.

use bevy::app::AppExit;
use bevy::ecs::component::Mutable;
use bevy::ecs::spawn::SpawnWith;
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::{Activate, Button};

use crate::core::settings::{
    DisplayQuality, LapCount, OpponentCount, PlayerColor, PlayerModel, Records, Scenery, ShowFps,
    SteerSensitivity, Volume,
};
use crate::core::state::{GameState, MenuCamera};
use crate::race::records::format_lap_time;
use crate::world::track::TrackLayout;

use super::theme;

/// Tela ativa dentro do menu.
#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum MenuState {
    Main,
    Settings,
    SettingsDisplay,
    SettingsAudio,
    SettingsRace,
    SettingsSteering,
    Controls,
    Credits,
    /// Escolha do modelo e da cor do carro, antes da corrida.
    SelectCar,
    /// Escolha do cenário (circuito ou deserto), antes da corrida.
    SelectScenery,
    /// Nenhuma tela de menu no ar (durante a corrida).
    #[default]
    Disabled,
}

/// Marca o botão que representa o valor atualmente escolhido de uma opção.
#[derive(Component)]
struct SelectedOption;

/// Associa um botão ao valor de configuração que ele aplica.
#[derive(Component)]
struct Setting<T>(T);

#[derive(Component, Clone, Copy)]
enum MenuAction {
    Race,
    /// Avança da escolha do carro para a escolha do cenário.
    ToScenery,
    /// Volta da escolha do cenário para a escolha do carro.
    BackToCar,
    /// Começa a corrida com as escolhas feitas.
    StartRace,
    Settings,
    Display,
    Audio,
    RaceRules,
    Steering,
    Controls,
    Credits,
    BackToMain,
    BackToSettings,
    Quit,
}

pub struct GameMenuPlugin;

impl Plugin for GameMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<MenuState>()
            .add_systems(OnEnter(GameState::Splash), splash_setup)
            .add_systems(OnEnter(GameState::Menu), (menu_camera, open_main_menu))
            .add_systems(OnExit(GameState::Menu), close_menu)
            .add_systems(OnEnter(MenuState::Main), main_menu)
            .add_systems(OnEnter(MenuState::Settings), settings_menu)
            .add_systems(OnEnter(MenuState::SettingsDisplay), display_menu)
            .add_systems(OnEnter(MenuState::SettingsAudio), audio_menu)
            .add_systems(OnEnter(MenuState::SettingsRace), race_menu)
            .add_systems(OnEnter(MenuState::SettingsSteering), steering_menu)
            .add_systems(OnEnter(MenuState::Controls), controls_menu)
            .add_systems(OnEnter(MenuState::Credits), credits_menu)
            .add_systems(OnEnter(MenuState::SelectCar), select_car_menu)
            .add_systems(OnEnter(MenuState::SelectScenery), select_scenery_menu)
            .add_systems(Update, splash_countdown.run_if(in_state(GameState::Splash)))
            .add_systems(Update, (button_feedback, keyboard_navigation, ensure_focus))
            // Os botões emitem `Activate` tanto com o clique do mouse quanto com
            // Enter/Espaço no botão focado, então as ações ficam em observers.
            .add_observer(on_menu_action)
            .add_observer(on_setting_activate::<DisplayQuality>)
            .add_observer(on_setting_activate::<ShowFps>)
            .add_observer(on_setting_activate::<Volume>)
            .add_observer(on_setting_activate::<LapCount>)
            .add_observer(on_setting_activate::<OpponentCount>)
            .add_observer(on_setting_activate::<SteerSensitivity>)
            .add_observer(on_setting_activate::<PlayerModel>)
            .add_observer(on_setting_activate::<PlayerColor>)
            .add_observer(on_setting_activate::<Scenery>);
    }
}

fn menu_camera(mut commands: Commands) {
    commands.spawn((DespawnOnExit(GameState::Menu), Camera2d, MenuCamera));
}

// --- Splash -----------------------------------------------------------------

#[derive(Resource, Deref, DerefMut)]
struct SplashTimer(Timer);

fn splash_setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((DespawnOnExit(GameState::Splash), Camera2d, MenuCamera));
    commands.spawn((
        DespawnOnExit(GameState::Splash),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![
            (
                ImageNode::new(assets.load("branding/icon.png")),
                Node {
                    width: px(180),
                    ..default()
                },
            ),
            (Text::new("RACING CAR"), theme::heading()),
            (
                Text::new("um protótipo de corrida em Bevy + Avian"),
                theme::caption(),
            ),
        ],
    ));

    commands.insert_resource(SplashTimer(Timer::from_seconds(1.6, TimerMode::Once)));
}

fn splash_countdown(
    time: Res<Time>,
    mut timer: ResMut<SplashTimer>,
    mut state: ResMut<NextState<GameState>>,
) {
    if timer.tick(time.delta()).is_finished() {
        state.set(GameState::Menu);
    }
}

// --- Navegação ---------------------------------------------------------------

fn open_main_menu(mut menu: ResMut<NextState<MenuState>>) {
    menu.set(MenuState::Main);
}

fn close_menu(mut menu: ResMut<NextState<MenuState>>) {
    menu.set(MenuState::Disabled);
}

fn button_feedback(
    focus: Res<InputFocus>,
    focus_visible: Res<InputFocusVisible>,
    mut buttons: Query<
        (
            Entity,
            &Interaction,
            &mut BackgroundColor,
            Has<SelectedOption>,
        ),
        With<Button>,
    >,
) {
    for (entity, interaction, mut background, selected) in &mut buttons {
        // O foco de teclado só aparece depois de usar as setas, para não
        // destacar um botão enquanto o mouse está em uso.
        let keyboard_focus = focus_visible.0 && focus.get() == Some(entity);
        let hovered = *interaction == Interaction::Hovered || keyboard_focus;

        *background = match (*interaction == Interaction::Pressed, hovered, selected) {
            (true, _, _) => theme::BUTTON_PRESSED.into(),
            (false, true, true) => theme::ACCENT_DEEP.into(),
            (false, true, false) => theme::BUTTON_HOVER.into(),
            (false, false, true) => theme::BUTTON_SELECTED.into(),
            (false, false, false) => theme::BUTTON_IDLE.into(),
        };
    }
}

/// Botões da tela ordenados de cima para baixo, pela posição já calculada na UI.
///
/// Não usa a ordem das entidades: o Bevy reaproveita índices de entidades
/// removidas, então a ordem de spawn não é confiável.
fn buttons_top_to_bottom(
    buttons: &Query<(Entity, &UiGlobalTransform), With<Button>>,
) -> Vec<Entity> {
    let mut placed: Vec<(Entity, f32)> = buttons
        .iter()
        .map(|(entity, transform)| (entity, transform.translation.y))
        .collect();
    placed.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    placed.into_iter().map(|(entity, _)| entity).collect()
}

/// Setas trocam o botão focado entre os botões da tela; Enter/Espaço ativam
/// o focado pelo próprio widget `Button`.
fn keyboard_navigation(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut focus: ResMut<InputFocus>,
    mut focus_visible: ResMut<InputFocusVisible>,
    buttons: Query<(Entity, &UiGlobalTransform), With<Button>>,
) {
    if mouse.get_just_pressed().next().is_some() {
        focus_visible.0 = false;
    }

    let step = if keys.just_pressed(KeyCode::ArrowDown) {
        1
    } else if keys.just_pressed(KeyCode::ArrowUp) {
        -1
    } else {
        return;
    };

    let ordered = buttons_top_to_bottom(&buttons);
    if ordered.is_empty() {
        return;
    }

    let current = focus
        .get()
        .and_then(|entity| ordered.iter().position(|&candidate| candidate == entity));
    let next = match current {
        Some(index) => (index as i32 + step).rem_euclid(ordered.len() as i32) as usize,
        None => 0,
    };

    focus.set(ordered[next], FocusCause::Navigated);
    focus_visible.0 = true;
}

/// Garante que sempre há um botão focado quando a tela tem botões, para que
/// Enter funcione logo que o menu aparece.
fn ensure_focus(
    mut focus: ResMut<InputFocus>,
    buttons: Query<(Entity, &UiGlobalTransform), With<Button>>,
) {
    let current_is_button = focus
        .get()
        .is_some_and(|entity| buttons.iter().any(|(button, _)| button == entity));
    if current_is_button {
        return;
    }

    if let Some(&first) = buttons_top_to_bottom(&buttons).first() {
        focus.set(first, FocusCause::Navigated);
    }
}

/// Executa a ação de qualquer botão de menu ativado (mouse ou teclado).
fn on_menu_action(
    activate: On<Activate>,
    actions: Query<&MenuAction>,
    mut exit: MessageWriter<AppExit>,
    mut menu: ResMut<NextState<MenuState>>,
    mut game: ResMut<NextState<GameState>>,
    mut layout: ResMut<TrackLayout>,
    scenery: Res<Scenery>,
) {
    let Ok(action) = actions.get(activate.entity) else {
        return;
    };

    match action {
        MenuAction::Race => menu.set(MenuState::SelectCar),
        MenuAction::ToScenery => menu.set(MenuState::SelectScenery),
        MenuAction::BackToCar => menu.set(MenuState::SelectCar),
        MenuAction::StartRace => {
            // O traçado é trocado antes de a corrida começar, para que grid, IA,
            // câmera e checkpoints já leiam o traçado do cenário escolhido.
            *layout = match *scenery {
                Scenery::Circuit => TrackLayout::circuit(),
                Scenery::Desert => TrackLayout::desert(),
            };
            game.set(GameState::Racing);
            menu.set(MenuState::Disabled);
        }
        MenuAction::Settings => menu.set(MenuState::Settings),
        MenuAction::Display => menu.set(MenuState::SettingsDisplay),
        MenuAction::Audio => menu.set(MenuState::SettingsAudio),
        MenuAction::RaceRules => menu.set(MenuState::SettingsRace),
        MenuAction::Steering => menu.set(MenuState::SettingsSteering),
        MenuAction::Controls => menu.set(MenuState::Controls),
        MenuAction::Credits => menu.set(MenuState::Credits),
        MenuAction::BackToMain => menu.set(MenuState::Main),
        MenuAction::BackToSettings => menu.set(MenuState::Settings),
        MenuAction::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

/// Aplica o valor de uma opção quando o botão correspondente é ativado.
///
/// É genérico sobre o tipo da opção, então serve para qualidade, volume,
/// voltas e adversários sem repetição.
fn on_setting_activate<T: Resource<Mutability = Mutable> + Component + PartialEq + Copy>(
    activate: On<Activate>,
    choices: Query<&Setting<T>>,
    mut selected: Query<(Entity, &mut BackgroundColor), (With<SelectedOption>, With<Setting<T>>)>,
    mut commands: Commands,
    mut setting: ResMut<T>,
) {
    let Ok(choice) = choices.get(activate.entity) else {
        return;
    };
    if *setting == choice.0 {
        return;
    }

    for (previous, mut previous_color) in &mut selected {
        *previous_color = theme::BUTTON_IDLE.into();
        commands.entity(previous).remove::<SelectedOption>();
    }
    commands.entity(activate.entity).insert(SelectedOption);
    *setting = choice.0;
}

// --- Telas -------------------------------------------------------------------

/// Botão de ação largo, com rótulo e ícone opcional.
fn action_button(label: &str, action: MenuAction, icon: Option<Handle<Image>>) -> impl Bundle {
    let label = label.to_string();

    (
        Button,
        Interaction::default(),
        theme::button_node(),
        theme::button_visuals(),
        action,
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            if let Some(icon) = icon {
                parent.spawn((
                    ImageNode::new(icon),
                    Node {
                        width: px(26),
                        position_type: PositionType::Absolute,
                        left: px(14),
                        ..default()
                    },
                ));
            }
            parent.spawn((Text::new(label), theme::button_text()));
        })),
    )
}

fn main_menu(mut commands: Commands, assets: Res<AssetServer>, records: Res<Records>) {
    let best = records
        .best_lap
        .map(|lap| format!("Melhor volta: {}", format_lap_time(lap)))
        .unwrap_or_else(|| "Nenhuma volta registrada ainda".to_string());

    commands.spawn((
        DespawnOnExit(MenuState::Main),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("RACING CAR"), theme::heading()),
                (
                    Text::new("Corrida arcade • física • três voltas"),
                    theme::tagline(),
                ),
                theme::checkered_strip(14),
                action_button(
                    "Correr",
                    MenuAction::Race,
                    Some(assets.load("textures/ui/play.png"))
                ),
                action_button(
                    "Configurações",
                    MenuAction::Settings,
                    Some(assets.load("textures/ui/settings.png"))
                ),
                action_button("Controles", MenuAction::Controls, None),
                action_button("Créditos", MenuAction::Credits, None),
                action_button(
                    "Sair",
                    MenuAction::Quit,
                    Some(assets.load("textures/ui/exit.png"))
                ),
                (Text::new(best), theme::caption()),
            ]
        )],
    ));
}

/// Escolha do modelo e da cor do carro do jogador.
fn select_car_menu(mut commands: Commands, model: Res<PlayerModel>, color: Res<PlayerColor>) {
    let models: Vec<(PlayerModel, String)> = [
        (PlayerModel(0), "Sedã"),
        (PlayerModel(1), "Esportivo"),
        (PlayerModel(2), "Hatch"),
    ]
    .into_iter()
    .map(|(value, label)| (value, label.to_string()))
    .collect();
    let colors: Vec<(PlayerColor, String)> = [
        (PlayerColor(0), "Vermelho"),
        (PlayerColor(1), "Azul"),
        (PlayerColor(2), "Amarelo"),
        (PlayerColor(3), "Branco"),
    ]
    .into_iter()
    .map(|(value, label)| (value, label.to_string()))
    .collect();

    commands.spawn((
        DespawnOnExit(MenuState::SelectCar),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("Escolha o carro"), theme::subheading()),
                theme::checkered_strip(10),
                option_row("Modelo", *model, models, 200.0),
                option_row("Cor", *color, colors, 150.0),
                action_button("Avançar", MenuAction::ToScenery, None),
                action_button("Voltar", MenuAction::BackToMain, None),
            ]
        )],
    ));
}

/// Escolha do cenário: circuito ou deserto do Egito.
fn select_scenery_menu(mut commands: Commands, scenery: Res<Scenery>) {
    let options = [
        (Scenery::Circuit, "Circuito".to_string()),
        (Scenery::Desert, "Deserto do Egito".to_string()),
    ];

    commands.spawn((
        DespawnOnExit(MenuState::SelectScenery),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("Escolha o cenário"), theme::subheading()),
                theme::checkered_strip(10),
                option_row("Cenário", *scenery, options, 260.0),
                action_button("Largar", MenuAction::StartRace, None),
                action_button("Voltar", MenuAction::BackToCar, None),
            ]
        )],
    ));
}

fn settings_menu(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(MenuState::Settings),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("Configurações"), theme::subheading()),
                theme::checkered_strip(10),
                action_button("Vídeo", MenuAction::Display, None),
                action_button("Áudio", MenuAction::Audio, None),
                action_button("Corrida", MenuAction::RaceRules, None),
                action_button("Direção", MenuAction::Steering, None),
                action_button("Voltar", MenuAction::BackToMain, None),
            ]
        )],
    ));
}

/// Uma linha de opções: rótulo à esquerda e os valores possíveis à direita.
fn option_row<T, I>(label: &str, current: T, values: I, chip_width: f32) -> impl Bundle
where
    T: Resource<Mutability = Mutable> + Component + PartialEq + Copy,
    I: IntoIterator<Item = (T, String)> + Send + Sync + 'static,
{
    let label = label.to_string();

    (
        Node {
            align_items: AlignItems::Center,
            margin: UiRect::vertical(px(6)),
            ..default()
        },
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            parent.spawn((
                Text::new(label),
                theme::text(26.0, theme::TEXT_DIM),
                Node {
                    // Larga o bastante para o maior rótulo caber numa linha só.
                    width: px(230),
                    ..default()
                },
            ));

            for (value, caption) in values {
                let mut chip = parent.spawn((
                    Button,
                    Interaction::default(),
                    theme::chip_node(chip_width),
                    theme::button_visuals(),
                    Setting(value),
                    children![(Text::new(caption), theme::text(22.0, theme::TEXT))],
                ));

                if current == value {
                    chip.insert((SelectedOption, BackgroundColor(theme::BUTTON_SELECTED)));
                }
            }
        })),
    )
}

fn display_menu(mut commands: Commands, quality: Res<DisplayQuality>, show_fps: Res<ShowFps>) {
    let options = [
        (DisplayQuality::Low, "Baixa".to_string()),
        (DisplayQuality::Medium, "Média".to_string()),
        (DisplayQuality::High, "Alta".to_string()),
    ];
    let fps_options = [
        (ShowFps(true), "Ligado".to_string()),
        (ShowFps(false), "Desligado".to_string()),
    ];

    commands.spawn((
        DespawnOnExit(MenuState::SettingsDisplay),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("Vídeo"), theme::subheading()),
                theme::checkered_strip(10),
                option_row("Qualidade", *quality, options, 130.0),
                option_row("Contador de FPS", *show_fps, fps_options, 130.0),
                (
                    Text::new(
                        "A qualidade controla sombras, densidade do cenário e\n\
                         a intensidade do motion blur. O contador também liga e\n\
                         desliga com F3."
                    ),
                    theme::caption(),
                ),
                action_button("Voltar", MenuAction::BackToSettings, None),
            ]
        )],
    ));
}

fn audio_menu(mut commands: Commands, volume: Res<Volume>) {
    let options: Vec<(Volume, String)> = (0..=Volume::MAX)
        .map(|step| (Volume(step), step.to_string()))
        .collect();

    commands.spawn((
        DespawnOnExit(MenuState::SettingsAudio),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("Áudio"), theme::subheading()),
                theme::checkered_strip(10),
                option_row("Volume", *volume, options, 44.0),
                action_button("Voltar", MenuAction::BackToSettings, None),
            ]
        )],
    ));
}

fn race_menu(mut commands: Commands, laps: Res<LapCount>, opponents: Res<OpponentCount>) {
    let lap_options: Vec<(LapCount, String)> = [1u32, 2, 3, 5, 8]
        .into_iter()
        .map(|count| (LapCount(count), count.to_string()))
        .collect();
    let opponent_options: Vec<(OpponentCount, String)> = [0u32, 3, 5, 7, 9]
        .into_iter()
        .map(|count| (OpponentCount(count), count.to_string()))
        .collect();

    commands.spawn((
        DespawnOnExit(MenuState::SettingsRace),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("Corrida"), theme::subheading()),
                theme::checkered_strip(10),
                option_row("Voltas", *laps, lap_options, 66.0),
                option_row("Adversários", *opponents, opponent_options, 66.0),
                action_button("Voltar", MenuAction::BackToSettings, None),
            ]
        )],
    ));
}

fn steering_menu(mut commands: Commands, sensitivity: Res<SteerSensitivity>) {
    let options: Vec<(SteerSensitivity, String)> = (0..=SteerSensitivity::MAX)
        .map(|step| {
            let value = SteerSensitivity(step);
            (value, value.label().to_string())
        })
        .collect();

    commands.spawn((
        DespawnOnExit(MenuState::SettingsSteering),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("Direção"), theme::subheading()),
                theme::checkered_strip(10),
                option_row("Sensibilidade", *sensitivity, options, 140.0),
                (
                    Text::new(
                        "Define o quanto o volante gira ao segurar A/D e a rapidez\n\
                         da resposta. Valores baixos ajudam em alta velocidade."
                    ),
                    theme::caption(),
                ),
                action_button("Voltar", MenuAction::BackToSettings, None),
            ]
        )],
    ));
}

fn credits_menu(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(MenuState::Credits),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            children![
                (Text::new("Créditos"), theme::subheading()),
                theme::checkered_strip(10),
                (
                    Text::new("Racing Car — protótipo de corrida em Rust"),
                    theme::text(26.0, theme::TEXT),
                ),
                (
                    Text::new("Desenvolvido por William Franco"),
                    theme::text(24.0, theme::TEXT_DIM),
                ),
                (
                    Text::new("github.com/william-franco/racing-car"),
                    theme::text(26.0, theme::ACCENT),
                    Node {
                        margin: UiRect::vertical(px(14)),
                        ..default()
                    },
                ),
                (
                    Text::new(
                        "Motor Bevy 0.19 e física Avian3D 0.7.\n\
                         Tipografia Fira Sans, da Mozilla, sob a SIL Open Font\n\
                         License 1.1 (assets/fonts/OFL.txt)."
                    ),
                    theme::caption(),
                ),
                action_button("Voltar", MenuAction::BackToMain, None),
            ]
        )],
    ));
}

fn controls_menu(mut commands: Commands) {
    const BINDINGS: [(&str, &str); 9] = [
        ("W / ↑", "Acelerar"),
        ("S / ↓", "Frear e engatar a ré"),
        ("A / D", "Esterçar"),
        ("Espaço", "Freio de mão"),
        ("C", "Alternar câmera"),
        ("R", "Voltar para a pista"),
        ("1 – 4", "Ajustar o motion blur"),
        ("F3 / F7 / F8", "FPS, colisores e traçado"),
        ("Esc", "Voltar ao menu"),
    ];

    let rows: Vec<_> = BINDINGS
        .iter()
        .map(|(key, description)| {
            (
                Node {
                    width: px(520),
                    justify_content: JustifyContent::SpaceBetween,
                    margin: UiRect::vertical(px(4)),
                    ..default()
                },
                children![
                    (Text::new(*key), theme::text(24.0, theme::ACCENT)),
                    (Text::new(*description), theme::text(24.0, theme::TEXT)),
                ],
            )
        })
        .collect();

    commands.spawn((
        DespawnOnExit(MenuState::Controls),
        theme::screen(),
        BackgroundColor(theme::BACKDROP),
        children![(
            theme::panel(),
            Children::spawn((
                Spawn((Text::new("Controles"), theme::subheading())),
                Spawn(theme::checkered_strip(10)),
                bevy::ecs::spawn::SpawnIter(rows.into_iter()),
                Spawn(action_button("Voltar", MenuAction::BackToMain, None)),
            )),
        )],
    ));
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::InputPlugin;
    use bevy::input_focus::InputFocusPlugin;
    use bevy::state::app::StatesPlugin;

    use super::*;

    /// App mínimo com estados, foco e os observers do menu, sem janela.
    fn menu_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, InputPlugin, InputFocusPlugin))
            .init_state::<GameState>()
            .init_state::<MenuState>()
            .init_resource::<InputFocus>()
            .init_resource::<InputFocusVisible>()
            .init_resource::<DisplayQuality>()
            .init_resource::<Volume>()
            .init_resource::<LapCount>()
            .init_resource::<OpponentCount>()
            .init_resource::<SteerSensitivity>()
            .init_resource::<ShowFps>()
            .init_resource::<Scenery>()
            .insert_resource(TrackLayout::circuit())
            .add_observer(on_menu_action)
            .add_observer(on_setting_activate::<Volume>)
            .add_observer(on_setting_activate::<OpponentCount>);
        app
    }

    fn at_y(y: f32) -> UiGlobalTransform {
        UiGlobalTransform::from_translation(Vec2::new(0.0, y))
    }

    #[test]
    fn correr_abre_a_escolha_do_carro_antes_da_corrida() {
        let mut app = menu_app();
        let button = app.world_mut().spawn(MenuAction::Race).id();

        app.world_mut().trigger(Activate { entity: button });
        app.update();

        assert_eq!(
            *app.world().resource::<State<MenuState>>().get(),
            MenuState::SelectCar
        );
    }

    #[test]
    fn largar_inicia_a_corrida() {
        let mut app = menu_app();
        let button = app.world_mut().spawn(MenuAction::StartRace).id();

        app.world_mut().trigger(Activate { entity: button });
        app.update();

        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Racing
        );
    }

    #[test]
    fn avancar_leva_a_escolha_do_cenario() {
        let mut app = menu_app();
        let button = app.world_mut().spawn(MenuAction::ToScenery).id();

        app.world_mut().trigger(Activate { entity: button });
        app.update();

        assert_eq!(
            *app.world().resource::<State<MenuState>>().get(),
            MenuState::SelectScenery
        );
    }

    #[test]
    fn escolher_deserto_grava_o_cenario() {
        let mut app = menu_app();
        app.init_resource::<Scenery>()
            .add_observer(on_setting_activate::<Scenery>);
        let choice = app.world_mut().spawn(Setting(Scenery::Desert)).id();

        app.world_mut().trigger(Activate { entity: choice });
        app.update();

        assert_eq!(*app.world().resource::<Scenery>(), Scenery::Desert);
    }

    #[test]
    fn ativar_botao_configuracoes_muda_tela_do_menu() {
        let mut app = menu_app();
        let button = app.world_mut().spawn(MenuAction::Settings).id();

        app.world_mut().trigger(Activate { entity: button });
        app.update();

        assert_eq!(
            *app.world().resource::<State<MenuState>>().get(),
            MenuState::Settings
        );
    }

    #[test]
    fn ativar_opcao_aplica_o_valor_e_marca_a_escolha() {
        let mut app = menu_app();
        let choice = app.world_mut().spawn(Setting(Volume(7))).id();

        app.world_mut().trigger(Activate { entity: choice });
        app.update();

        assert_eq!(*app.world().resource::<Volume>(), Volume(7));
        assert!(app.world().get::<SelectedOption>(choice).is_some());
    }

    #[test]
    fn seta_para_baixo_move_o_foco_e_enter_nao_e_ignorado() {
        let mut app = menu_app();
        let first = app.world_mut().spawn((Button, at_y(0.0))).id();
        let second = app.world_mut().spawn((Button, at_y(120.0))).id();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(first, FocusCause::Navigated);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowDown);
        app.world_mut()
            .run_system_once(keyboard_navigation)
            .unwrap();

        assert_eq!(app.world().resource::<InputFocus>().get(), Some(second));
        assert!(app.world().resource::<InputFocusVisible>().0);
    }

    #[test]
    fn garante_foco_no_primeiro_botao_quando_nenhum_esta_focado() {
        let mut app = menu_app();
        // Spawn fora da ordem visual: o de cima precisa ganhar o foco.
        let _lower = app.world_mut().spawn((Button, at_y(120.0))).id();
        let first = app.world_mut().spawn((Button, at_y(0.0))).id();

        app.world_mut().run_system_once(ensure_focus).unwrap();

        assert_eq!(app.world().resource::<InputFocus>().get(), Some(first));
    }

    #[test]
    fn escolher_chip_move_o_destaque_na_hora() {
        let mut app = menu_app();
        app.init_resource::<PlayerModel>()
            .add_observer(on_setting_activate::<PlayerModel>)
            .add_systems(Update, button_feedback);
        let models = vec![
            (PlayerModel(0), "A".to_string()),
            (PlayerModel(1), "B".to_string()),
        ];
        app.world_mut()
            .spawn(option_row("Modelo", PlayerModel(0), models, 100.0));
        app.update();

        let chip_b = app
            .world_mut()
            .query::<(Entity, &Setting<PlayerModel>)>()
            .iter(app.world())
            .find(|(_, setting)| setting.0 == PlayerModel(1))
            .map(|(entity, _)| entity)
            .expect("o chip B existe");

        app.world_mut().trigger(Activate { entity: chip_b });
        app.update();
        app.update();

        assert_eq!(*app.world().resource::<PlayerModel>(), PlayerModel(1));
        let background = app.world().get::<BackgroundColor>(chip_b).unwrap();
        assert_eq!(background.0, theme::BUTTON_SELECTED);
    }

    #[test]
    fn largar_no_deserto_troca_o_tracado() {
        let mut app = menu_app();
        app.insert_resource(Scenery::Desert);
        let button = app.world_mut().spawn(MenuAction::StartRace).id();

        app.world_mut().trigger(Activate { entity: button });
        app.update();

        let layout = app.world().resource::<TrackLayout>();
        assert!((layout.length() - TrackLayout::desert().length()).abs() < 1.0);
    }
}

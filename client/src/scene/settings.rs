use crate::{
    graphics::assets::{GameControllerAssets, KeyboardAssets, TitleAssets},
    input::KeyBindings,
    scene::{
        seats::Seat,
        ui::{button, gradient_taper, header, item_padding, item_row, label, screen_background},
    },
    ui::{events::Activated, *},
};
use bevy::{
    ecs::relationship::RelatedSpawner,
    input::{ButtonState, gamepad::GamepadButtonStateChangedEvent},
    input_focus::AutoFocus,
    prelude::*,
    settings::SaveSettingsSync,
};
use bevy_enhanced_input::{
    binding::{Binding, mod_keys::ModKeys},
    context::ContextActivity,
};
use logic::input::Input;

use crate::state::ClientState;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(ClientState::Options), setup)
        .add_systems(
            Update,
            (
                on_key_press.run_if(resource_changed::<ButtonInput<KeyCode>>),
                on_gamepad_press,
                (
                    rename_input_button.run_if(
                        resource_changed::<KeyBindings>
                            .or_else(resource_changed_or_removed::<RebindingInput>),
                    ),
                    update_icon_focus,
                )
                    .chain(),
                resume_app_inputs.run_if(not(resource_exists::<RebindingInput>)),
            ),
        )
        .add_systems(OnExit(ClientState::Options), |mut commands: Commands| {
            commands.remove_resource::<RebindingInput>();
        })
        .add_observer(update);
}

#[derive(Clone, Debug)]
enum Action {
    Back,
    Save,
    ResetArrow,
    ResetWasd,
    Rebind(Input),
}

#[derive(Resource, Debug)]
pub struct RebindingInput(Input);

#[derive(Component, Debug)]
pub struct InputButton(Input);

fn update(
    event: On<Activated<Action>>,
    contexts: Query<Entity, With<ContextActivity<Seat>>>,
    mut next_state: ResMut<NextState<ClientState>>,
    mut input: ResMut<KeyBindings>,
    mut commands: Commands,
) {
    match event.event().message {
        Action::Back => {
            next_state.set(ClientState::Title);
        }
        Action::Save => {
            commands.queue(SaveSettingsSync::IfChanged);
        }
        Action::ResetArrow => {
            input.reset_to(KeyBindings::default_bindings_arrows);
        }
        Action::ResetWasd => {
            input.reset_to(KeyBindings::default_bindings_wasd);
        }
        Action::Rebind(input) => {
            commands.insert_resource(RebindingInput(input));
            for context in &contexts {
                commands
                    .entity(context)
                    .insert(ContextActivity::<Seat>::INACTIVE);
            }
        }
    }
}

fn resume_app_inputs(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    contexts: Query<(Entity, &ContextActivity<Seat>)>,
    mut commands: Commands,
) {
    let held = keys.get_pressed().next().is_some()
        || gamepads
            .iter()
            .any(|pad| pad.get_pressed().next().is_some());
    if held {
        return;
    }
    for (context, active) in &contexts {
        if !**active {
            commands
                .entity(context)
                .insert(ContextActivity::<Seat>::ACTIVE);
        }
    }
}

fn on_key_press(
    If(rebinding): If<Res<RebindingInput>>,
    If(keyboard): If<Res<ButtonInput<KeyCode>>>,
    mut bindings: ResMut<KeyBindings>,
    mut commands: Commands,
) {
    for key in keyboard.get_just_pressed() {
        bindings.set_binding(
            rebinding.0,
            vec![Binding::Keyboard {
                key: *key,
                mod_keys: ModKeys::empty(),
            }],
        );
        commands.remove_resource::<RebindingInput>();
        break;
    }
}

fn on_gamepad_press(
    mut events: MessageReader<GamepadButtonStateChangedEvent>,
    If(rebinding): If<Res<RebindingInput>>,
    mut bindings: ResMut<KeyBindings>,
    mut commands: Commands,
) {
    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }

        bindings.set_binding(rebinding.0, vec![Binding::GamepadButton(event.button)]);
        commands.remove_resource::<RebindingInput>();
    }
}

#[derive(Component)]
struct FocusIcon {
    normal: Handle<Image>,
    focused: Handle<Image>,
}

fn update_icon_focus(
    buttons: Query<(&Focused, &Children), Or<(Changed<Focused>, Changed<Children>)>>,
    mut icons: Query<(&FocusIcon, &mut ImageNode)>,
) {
    for (focus, children) in &buttons {
        for child in children {
            if let Ok((icon, mut image)) = icons.get_mut(*child) {
                image.image = if focus.0 { &icon.focused } else { &icon.normal }.clone();
            }
        }
    }
}

fn input_icon(
    keyboard: &Res<KeyboardAssets>,
    controller: &Res<GameControllerAssets>,
    binding: &Binding,
) -> Option<(Handle<Image>, Option<Handle<Image>>)> {
    match binding {
        Binding::Keyboard { key, .. } => Some((keyboard.images.get(key)?.clone(), None)),
        Binding::GamepadButton(button) => Some((
            controller.xbox.get(button)?.clone(),
            controller.xbox_focused.get(button).cloned(),
        )),
        _ => None,
    }
}

enum Content<'a> {
    Rebinding,
    Keybindings(&'a [Binding]),
}

fn node_content(
    content: Content,
    keyboard: &Res<KeyboardAssets>,
    controller: &Res<GameControllerAssets>,
) -> impl Bundle {
    let icons: Option<Vec<_>> = match content {
        Content::Rebinding => None,
        Content::Keybindings(bindings) => Some(
            bindings
                .into_iter()
                .filter_map(|b| input_icon(keyboard, controller, b))
                .collect(),
        ),
    };

    Children::spawn(SpawnWith(
        move |parent: &mut RelatedSpawner<ChildOf>| match icons {
            None => {
                parent.spawn(text("rebinding..."));
            }
            Some(icons) => {
                for (normal, focused) in icons {
                    let mut icon = parent.spawn((
                        ImageNode::new(normal.clone()),
                        Node {
                            width: px(48),
                            height: px(48),
                            ..default()
                        },
                    ));
                    if let Some(focused) = focused {
                        icon.insert(FocusIcon { normal, focused });
                    }
                }
            }
        },
    ))
}

fn set_content(
    commands: &mut EntityCommands,
    content: Content,
    keyboard: &Res<KeyboardAssets>,
    controller: &Res<GameControllerAssets>,
) {
    commands
        .despawn_children()
        .insert(node_content(content, keyboard, controller));
}

fn rename_input_button(
    mut buttons: Query<(Entity, &InputButton)>,
    rebinding_input: Option<Res<RebindingInput>>,
    key_bindings: Res<KeyBindings>,
    keyboard: Res<KeyboardAssets>,
    controller: Res<GameControllerAssets>,
    mut commands: Commands,
) {
    for (entity, input) in &mut buttons {
        match rebinding_input {
            Some(ref res) if res.0 == input.0 => {
                set_content(
                    &mut commands.entity(entity),
                    Content::Rebinding,
                    &keyboard,
                    &controller,
                );
            }
            _ => {
                set_content(
                    &mut commands.entity(entity),
                    Content::Keybindings(&key_bindings.bindings(input.0)),
                    &keyboard,
                    &controller,
                );
            }
        }
    }
}

fn setup(
    mut commands: Commands,
    key_bindings: Res<KeyBindings>,
    keyboard: Res<KeyboardAssets>,
    controller: Res<GameControllerAssets>,
    assets: Res<TitleAssets>,
) {
    commands
        .spawn((
            DespawnOnExit(ClientState::Options),
            row(),
            style(|node| {
                node.width = Val::Vw(100.);
                node.height = Val::Vh(100.);
            }),
            row(),
            background::image(assets.title.clone()),
        ))
        .with_children(|parent| {
            parent
                .spawn((column(), spacing(4.), screen_background()))
                .with_children(|parent| {
                    parent.spawn(header("settings"));
                    parent
                        .spawn((
                            grid_columns([GridTrack::min_content(), GridTrack::fr(1.)]),
                            spacing_xy(0., 4.),
                        ))
                        .with_children(|grid| {
                            grid.spawn(item_row((
                                label(format!("action")),
                                font::bold(),
                                item_padding(),
                            )));
                            grid.spawn(item_row((
                                label(format!("binding")),
                                font::bold(),
                                item_padding(),
                            )));

                            for input in Input::ALL {
                                grid.spawn(item_row((label(format!("{input:?}")), item_padding())));
                                grid.spawn(item_row((
                                    button(),
                                    spacing(4.),
                                    node_content(
                                        Content::Keybindings(key_bindings.bindings(input)),
                                        &keyboard,
                                        &controller,
                                    ),
                                    events::on_activate(Action::Rebind(input)),
                                    InputButton(input),
                                )));
                            }
                        });
                    parent.spawn((
                        row(),
                        spacing(4.),
                        children![
                            (
                                button(),
                                text("back to title"),
                                events::on_activate(Action::Back),
                                AutoFocus,
                            ),
                            (button(), text("save"), events::on_activate(Action::Save)),
                            (
                                button(),
                                text("reset (arrow)"),
                                events::on_activate(Action::ResetArrow)
                            ),
                            (
                                button(),
                                text("reset (wasd)"),
                                events::on_activate(Action::ResetWasd)
                            ),
                        ],
                    ));
                });
            parent.spawn(gradient_taper());
        });
}

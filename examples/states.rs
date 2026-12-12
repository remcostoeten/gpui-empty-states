use std::time::Duration;

use gpui::{
    App, AppContext, Bounds, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, WindowBounds, WindowOptions, div, px, rgb,
    size,
};
use gpui_empty_states::{
    EmptyState, EmptyStateAction, EmptyStateAlign, EmptyStateColors, EmptyStateSize, Illustration,
    IllustrationLoop, IllustrationPlay,
};

struct States {
    dark: bool,
    round: u32,
    importing: bool,
}

impl States {
    fn import(&mut self, cx: &mut Context<Self>) {
        self.importing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.importing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

fn cell(
    label: &'static str,
    colors: EmptyStateColors,
    width: Option<f32>,
    state: EmptyState,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .border_1()
        .border_color(colors.border)
        .rounded(px(8.))
        .overflow_hidden()
        .child(
            div()
                .px(px(12.))
                .py(px(8.))
                .border_b_1()
                .border_color(colors.border)
                .text_size(px(12.))
                .text_color(colors.muted)
                .child(label),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .child(match width {
                    Some(width) => div()
                        .w(px(width))
                        .border_x_1()
                        .border_color(colors.border)
                        .child(state),
                    None => div().w_full().child(state),
                }),
        )
}

fn button(id: &'static str, label: String, colors: EmptyStateColors) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(12.))
        .py(px(6.))
        .border_1()
        .border_color(colors.border)
        .rounded(px(6.))
        .cursor_pointer()
        .child(label)
}

impl Render for States {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = if self.dark {
            EmptyStateColors::dark()
        } else {
            EmptyStateColors::light()
        };
        let accent = colors.accent(rgb(if self.dark { 0x60a5fa } else { 0x2563eb }));
        let round = self.round;
        let id = |name: &str| format!("{name}-{round}");
        let importing = self.importing;
        let import = cx.listener(|this, _, _, cx| this.import(cx));

        let cells = [
            cell(
                "colors.accent() with a loop",
                accent,
                None,
                EmptyState::new(id("accent"), "No records yet")
                    .description("The moving card takes the accent color.")
                    .illustration(Illustration::Records)
                    .looping(IllustrationLoop::Float)
                    .animated(true)
                    .colors(accent),
            )
            .into_any_element(),
            cell(
                "colors.accent() standing still",
                accent,
                None,
                EmptyState::new(id("accent-still"), "Nothing found")
                    .description("Without a loop the accent stays on the same part.")
                    .illustration(Illustration::Search)
                    .animated(true)
                    .colors(accent),
            )
            .into_any_element(),
            cell(
                "size(Sm)",
                colors,
                Some(300.),
                EmptyState::new(id("small"), "No results for \"deploy\"")
                    .description("Try a shorter search.")
                    .size(EmptyStateSize::Sm)
                    .illustration(Illustration::Search)
                    .looping(IllustrationLoop::Float)
                    .animated(true)
                    .colors(colors)
                    .action(EmptyStateAction::new("clear", "Clear search").secondary()),
            )
            .into_any_element(),
            cell(
                "size(Sm) + align(Start)",
                colors,
                Some(300.),
                EmptyState::new(id("start"), "Your inbox is empty")
                    .description("Mentions and reviews show up here.")
                    .size(EmptyStateSize::Sm)
                    .align(EmptyStateAlign::Start)
                    .illustration(Illustration::Inbox)
                    .looping(IllustrationLoop::Float)
                    .animated(true)
                    .colors(colors)
                    .action(EmptyStateAction::new("settings", "Notification settings").secondary()),
            )
            .into_any_element(),
            cell(
                "play(Hover): point at this cell",
                accent,
                None,
                EmptyState::new(id("hover"), "No projects to show")
                    .description("Moves only under the pointer and finishes its round on leave.")
                    .illustration(Illustration::Projects)
                    .play(IllustrationPlay::Hover)
                    .animated(true)
                    .colors(accent),
            )
            .into_any_element(),
            cell(
                "play(Once)",
                colors,
                None,
                EmptyState::new(id("once"), "No data in this range")
                    .description("Plays one round after it appears, then rests.")
                    .illustration(Illustration::Chart)
                    .play(IllustrationPlay::Once)
                    .animated(true)
                    .colors(colors),
            )
            .into_any_element(),
            cell(
                "action.loading() + action.shortcut()",
                colors,
                None,
                EmptyState::new(id("actions"), "No files uploaded")
                    .description("Click Import to see the spinner for two seconds.")
                    .illustration(Illustration::Upload)
                    .looping(IllustrationLoop::Float)
                    .animated(true)
                    .colors(colors)
                    .action(
                        EmptyStateAction::new("import", "Import")
                            .loading(importing)
                            .on_click(move |event, window, cx| import(event, window, cx)),
                    )
                    .action(
                        EmptyStateAction::new("new", "New file")
                            .secondary()
                            .shortcut("⌘N"),
                    ),
            )
            .into_any_element(),
            cell(
                "size(Sm) actions",
                colors,
                Some(300.),
                EmptyState::new(id("small-actions"), "No comments")
                    .size(EmptyStateSize::Sm)
                    .illustration(Illustration::Comments)
                    .looping(IllustrationLoop::Float)
                    .animated(true)
                    .colors(colors)
                    .action(EmptyStateAction::new("comment", "Comment").shortcut("C"))
                    .action(
                        EmptyStateAction::new("saving", "Saving")
                            .secondary()
                            .loading(true),
                    ),
            )
            .into_any_element(),
        ];

        div()
            .id("states")
            .size_full()
            .overflow_y_scroll()
            .bg(colors.background)
            .text_color(colors.foreground)
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .mb(px(16.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .mr_auto()
                            .child("New props"),
                    )
                    .child(
                        button("replay", "Replay entrances".into(), colors).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.round += 1;
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        button(
                            "theme",
                            if self.dark { "Light" } else { "Dark" }.into(),
                            colors,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dark = !this.dark;
                            cx.notify();
                        })),
                    ),
            )
            .child(div().grid().grid_cols(2).gap(px(16.)).children(cells))
    }
}

fn main() {
    let dark = !std::env::args().any(|arg| arg == "--light");
    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1240.), px(940.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        if let Err(error) = cx.open_window(options, |_, cx| {
            cx.new(|_| States {
                dark,
                round: 0,
                importing: false,
            })
        }) {
            eprintln!("could not open the window: {error}");
            cx.quit();
        }
        cx.activate(true);
    });
}

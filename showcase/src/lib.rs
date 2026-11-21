use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Bounds, Context, Div, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Render, Stateful, StatefulInteractiveElement, Styled, Window, WindowBounds,
    WindowOptions, div, px, size,
};
use gpui_empty_states::{
    EmptyState, EmptyStateAction, EmptyStateColors, EmptyStateGuide, EmptyStateLink,
    EmptyStateSize, Illustration, IllustrationLoop,
};

struct Showcase {
    dark: bool,
    selected: Illustration,
    looping: Option<IllustrationLoop>,
}

fn next_loop(looping: Option<IllustrationLoop>) -> Option<IllustrationLoop> {
    match looping {
        None => Some(IllustrationLoop::Float),
        Some(IllustrationLoop::Float) => Some(IllustrationLoop::Spread),
        Some(IllustrationLoop::Spread) => Some(IllustrationLoop::Pulse),
        Some(IllustrationLoop::Pulse) => None,
    }
}

fn copy(illustration: Illustration) -> (&'static str, &'static str) {
    match illustration {
        Illustration::Records => ("No records yet", "Rows you add show up here."),
        Illustration::Projects => (
            "No projects to show",
            "Create a project or start from a template.",
        ),
        _ => (
            "Nothing here yet",
            "This is what the screen looks like before there is data.",
        ),
    }
}

fn button(id: &'static str, label: String, colors: EmptyStateColors) -> Stateful<Div> {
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

const NARROW: f32 = 700.;

fn following(illustration: Illustration) -> Illustration {
    let index = Illustration::ALL
        .iter()
        .position(|item| *item == illustration)
        .unwrap_or(0);
    Illustration::ALL[(index + 1) % Illustration::ALL.len()]
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let narrow = window.viewport_size().width < px(NARROW);
        let colors = if self.dark {
            EmptyStateColors::dark()
        } else {
            EmptyStateColors::light()
        };
        let selected = self.selected;
        let rows = Illustration::ALL.map(|illustration| {
            let name = format!("{illustration:?}");
            let row = div()
                .id(name.clone())
                .px(px(12.))
                .py(px(7.))
                .rounded(px(6.))
                .cursor_pointer()
                .child(name)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected = illustration;
                    cx.notify();
                }));
            if illustration == selected {
                row.bg(colors.border)
            } else {
                row.text_color(colors.muted)
                    .hover(move |style| style.bg(colors.border))
            }
        });
        let (title, description) = copy(selected);
        let state = EmptyState::new(format!("stage-{selected:?}"), title)
            .size(EmptyStateSize::Lg)
            .illustration(selected)
            .description(description)
            .animated(true)
            .colors(colors)
            .action(EmptyStateAction::new("primary", "Create one"))
            .action(EmptyStateAction::new("secondary", "Import").secondary())
            .link(
                EmptyStateLink::new("remcostoeten.nl")
                    .on_click(|_, _, cx| cx.open_url("https://www.remcostoeten.nl")),
            )
            .guides_title("Quick starts")
            .guides([
                EmptyStateGuide::new("import", "Import a repository"),
                EmptyStateGuide::new("cli", "Deploy from the CLI"),
            ]);
        let loop_label = match self.looping {
            Some(kind) => format!("Loop: {kind:?}"),
            None => "Loop: off".to_string(),
        };
        let theme_label = if self.dark { "Light" } else { "Dark" }.to_string();
        div()
            .size_full()
            .flex()
            .bg(colors.background)
            .text_color(colors.foreground)
            .font_family("Geist")
            .text_size(px(13.))
            .when(!narrow, |root| {
                root.child(
                    div()
                        .id("list")
                        .w(px(220.))
                        .h_full()
                        .flex_none()
                        .overflow_y_scroll()
                        .border_r_1()
                        .border_color(colors.border)
                        .p(px(12.))
                        .child(
                            div()
                                .px(px(12.))
                                .pb(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("gpui-empty-states"),
                        )
                        .children(rows),
                )
            })
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(8.))
                            .p(px(12.))
                            .when(narrow, |bar| {
                                bar.child(
                                    button("next", format!("{selected:?}  >"), colors)
                                        .mr_auto()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.selected = following(this.selected);
                                            cx.notify();
                                        })),
                                )
                            })
                            .child(button("loop", loop_label, colors).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.looping = next_loop(this.looping);
                                    cx.notify();
                                },
                            )))
                            .child(button("theme", theme_label, colors).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.dark = !this.dark;
                                    cx.notify();
                                },
                            ))),
                    )
                    .child(
                        div()
                            .id("stage")
                            .flex_1()
                            .overflow_y_scroll()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(match self.looping {
                                Some(kind) => state.looping(kind),
                                None => state,
                            }),
                    ),
            )
    }
}

const FONTS: [&[u8]; 3] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
];

fn open(cx: &mut App, dark: bool) {
    let fonts = FONTS.map(std::borrow::Cow::Borrowed).to_vec();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("could not load the fonts: {error}");
    }
    let bounds = Bounds::centered(None, size(px(1100.), px(760.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        ..Default::default()
    };
    let opened = cx.open_window(options, |_, cx| {
        cx.new(|_| Showcase {
            dark,
            selected: Illustration::Projects,
            looping: Some(IllustrationLoop::Float),
        })
    });
    if let Err(error) = opened {
        eprintln!("could not open the window: {error}");
        cx.quit();
    }
    cx.activate(true);
}

#[cfg(not(target_family = "wasm"))]
pub fn run(dark: bool) {
    gpui_platform::application().run(move |cx: &mut App| open(cx, dark));
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(|cx: &mut App| open(cx, true));
}

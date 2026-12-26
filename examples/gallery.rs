use gpui::{
    App, AppContext, Bounds, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_empty_states::{
    EmptyState, EmptyStateAction, EmptyStateColors, EmptyStateGuide, EmptyStateLink,
    EmptyStateSize, Illustration, IllustrationLoop,
};

struct Gallery {
    dark: bool,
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

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = if self.dark {
            EmptyStateColors::dark()
        } else {
            EmptyStateColors::light()
        };
        let looping = self.looping;
        let cards = Illustration::ALL.map(|illustration| {
            let state = EmptyState::new(format!("{illustration:?}"), format!("{illustration:?}"))
                .illustration(illustration)
                .description(format!("Illustration::{illustration:?}"))
                .colors(colors);
            div()
                .border_1()
                .border_color(colors.border)
                .child(match looping {
                    Some(kind) => state.looping(kind),
                    None => state,
                })
        });
        let hero = EmptyState::new("hero", "No projects to show")
            .size(EmptyStateSize::Lg)
            .illustration(Illustration::Projects)
            .description("Create a project or start from a template.")
            .animated(true)
            .colors(colors);
        div()
            .id("gallery")
            .size_full()
            .overflow_y_scroll()
            .bg(colors.background)
            .text_color(colors.foreground)
            .p(px(32.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("gpui-empty-states"),
                    )
                    .child(
                        div()
                            .id("loop")
                            .ml_auto()
                            .mr(px(8.))
                            .px(px(12.))
                            .py(px(6.))
                            .border_1()
                            .border_color(colors.border)
                            .rounded(px(6.))
                            .cursor_pointer()
                            .child(match looping {
                                Some(kind) => format!("Loop: {kind:?}"),
                                None => "Loop: off".to_string(),
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.looping = next_loop(this.looping);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("theme")
                            .px(px(12.))
                            .py(px(6.))
                            .border_1()
                            .border_color(colors.border)
                            .rounded(px(6.))
                            .cursor_pointer()
                            .child(if self.dark { "Light" } else { "Dark" })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dark = !this.dark;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                match looping {
                    Some(kind) => hero.looping(kind),
                    None => hero,
                }
                .action(
                    EmptyStateAction::new("new", "New project").on_click(|_, _, _| {
                        println!("new project");
                    }),
                )
                .action(EmptyStateAction::new("templates", "Explore templates").secondary())
                .link(
                    EmptyStateLink::new("Learn more about projects")
                        .on_click(|_, _, cx| cx.open_url("https://www.remcostoeten.com")),
                )
                .guides_title("Quick starts")
                .guides([
                    EmptyStateGuide::new("import", "Import a repository"),
                    EmptyStateGuide::new("cli", "Deploy from the command line"),
                ]),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap(px(16.))
                    .mt(px(16.))
                    .children(cards),
            )
    }
}

fn main() {
    let dark = !std::env::args().any(|arg| arg == "--light");
    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1200.), px(900.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        if let Err(error) = cx.open_window(options, |_, cx| {
            cx.new(|_| Gallery {
                dark,
                looping: Some(IllustrationLoop::Float),
            })
        }) {
            eprintln!("could not open the window: {error}");
            cx.quit();
        }
        cx.activate(true);
    });
}

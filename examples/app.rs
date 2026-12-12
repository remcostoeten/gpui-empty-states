use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Bounds, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, StatefulInteractiveElement, Styled, Window, WindowBounds, WindowOptions,
    div, px, size,
};
use gpui_empty_states::{
    EmptyState, EmptyStateAction, EmptyStateColors, EmptyStateSize, Illustration, IllustrationLoop,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Search,
    Projects,
    Reviews,
}

impl Page {
    const ALL: [Page; 3] = [Page::Search, Page::Projects, Page::Reviews];

    fn label(self) -> &'static str {
        match self {
            Page::Search => "Search",
            Page::Projects => "Projects",
            Page::Reviews => "Reviews",
        }
    }
}

struct Shell {
    page: Page,
}

fn tab(page: Page, active: bool, colors: EmptyStateColors) -> gpui::Stateful<gpui::Div> {
    let hover = colors.foreground;
    div()
        .id(page.label())
        .relative()
        .flex()
        .items_center()
        .h_full()
        .px(px(12.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .text_color(if active {
            colors.foreground
        } else {
            colors.muted
        })
        .hover(move |style| style.text_color(hover))
        .child(page.label())
        .when(active, |this| {
            this.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left(px(12.))
                    .right(px(12.))
                    .h(px(2.))
                    .rounded(px(1.))
                    .bg(colors.foreground),
            )
        })
}

fn container(label: impl Into<SharedString>, colors: EmptyStateColors) -> impl IntoElement {
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .border_1()
        .border_color(colors.border)
        .text_size(px(12.))
        .text_color(colors.muted)
        .child(label.into())
}

fn panel(child: impl IntoElement, colors: EmptyStateColors) -> impl IntoElement {
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .border_1()
        .border_color(colors.border)
        .child(child)
}

fn search_state(colors: EmptyStateColors) -> EmptyState {
    EmptyState::new("search-empty", "No results for \"deploy\"")
        .description("Try a shorter search or check the spelling.")
        .size(EmptyStateSize::Sm)
        .illustration(Illustration::Search)
        .looping(IllustrationLoop::Float)
        .animated(true)
        .colors(colors)
        .action(EmptyStateAction::new("clear-search", "Clear search").secondary())
}

fn view(page: Page, colors: EmptyStateColors) -> impl IntoElement {
    let body = match page {
        Page::Search => div().flex().flex_1().justify_center().pt(px(48.)).child(
            div()
                .flex()
                .flex_col()
                .w(px(520.))
                .h(px(320.))
                .child(panel(search_state(colors), colors)),
        ),
        Page::Projects => div()
            .flex()
            .flex_1()
            .p(px(24.))
            .child(container("Projects container", colors)),
        Page::Reviews => div()
            .flex()
            .flex_1()
            .gap(px(16.))
            .p(px(16.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(280.))
                    .child(container("Sidebar container", colors)),
            )
            .child(container("Reviews container", colors)),
    };
    div().flex().flex_col().flex_1().min_h_0().child(body)
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = EmptyStateColors::dark();
        let current = self.page;
        let tabs = Page::ALL.map(|page| {
            tab(page, page == current, colors).on_click(cx.listener(move |this, _, _, cx| {
                this.page = page;
                cx.notify();
            }))
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(colors.background)
            .text_color(colors.foreground)
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .h(px(44.))
                    .px(px(12.))
                    .gap(px(4.))
                    .border_b_1()
                    .border_color(colors.border)
                    .child(
                        div()
                            .mr(px(16.))
                            .px(px(4.))
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Empty states"),
                    )
                    .children(tabs),
            )
            .child(view(current, colors))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        if let Err(error) =
            cx.open_window(options, |_, cx| cx.new(|_| Shell { page: Page::Search }))
        {
            eprintln!("could not open the window: {error}");
            cx.quit();
        }
        cx.activate(true);
    });
}

//! Empty states for [GPUI](https://www.gpui.rs) apps: an illustration, a title, a
//! description, actions, a help link and quick guides, in a compact or a full-page size.
//!
//! ```ignore
//! use gpui_empty_states::{EmptyState, EmptyStateAction, Illustration, IllustrationLoop};
//!
//! EmptyState::new("projects", "No projects to show")
//!     .description("Create a project or start from a template.")
//!     .illustration(Illustration::Projects)
//!     .looping(IllustrationLoop::Float)
//!     .loop_speed(1.5)
//!     .action(EmptyStateAction::new("new", "New project").on_click(|_, _, _| {}))
//!     .action(EmptyStateAction::new("templates", "Explore templates").secondary())
//! ```
//!
//! A compact state for a dropdown or a table, aligned to the start, with a branded illustration
//! that only moves under the pointer:
//!
//! ```ignore
//! use gpui_empty_states::{
//!     EmptyState, EmptyStateAction, EmptyStateAlign, EmptyStateColors, EmptyStateSize,
//!     Illustration, IllustrationPlay,
//! };
//!
//! EmptyState::new("results", "No results")
//!     .size(EmptyStateSize::Sm)
//!     .align(EmptyStateAlign::Start)
//!     .illustration(Illustration::Search)
//!     .play(IllustrationPlay::Hover)
//!     .colors(EmptyStateColors::dark().accent(gpui::rgb(0x3b82f6)))
//!     .action(EmptyStateAction::new("new", "New project").shortcut("⌘N").loading(true))
//! ```

mod colors;
#[cfg(feature = "editor")]
pub mod editor;
mod illustrations;
mod image;
mod motion;
mod motions;

use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::FluentBuilder;
use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Transformation, Window, div, img, px, radians, relative, svg,
};

pub use colors::EmptyStateColors;
pub use illustrations::Illustration;
pub use motion::{IllustrationLoop, IllustrationPlay};

use motion::{Hover, Playback, Presses, Subject};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type PressHandler = Rc<dyn Fn(&mut App)>;

/// The three layouts of an [`EmptyState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyStateSize {
    /// An inline state with a 14px title, smaller buttons and the illustration at 60%, for
    /// dropdowns, search results, table rows and narrow panels.
    Sm,
    /// A compact panel with a 16px title, for lists, tables and side panels.
    #[default]
    Md,
    /// A full page with a 24px title.
    Lg,
}

/// How the parts of an [`EmptyState`] line up, set with [`EmptyState::align`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyStateAlign {
    /// Every part is centered.
    #[default]
    Center,
    /// Every part starts at the left edge, for side panels and rows of a list.
    Start,
}

/// How the parts of an [`EmptyState`] come in, set with [`EmptyState::entrance`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyStateEntrance {
    /// Each part fades in while it rises 6px.
    #[default]
    Rise,
    /// Each part fades in where it stands.
    Fade,
}

/// The look of an [`EmptyStateAction`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionVariant {
    /// Filled with the foreground color.
    #[default]
    Primary,
    /// Outlined on the surface color.
    Secondary,
}

/// A button in the action row of an [`EmptyState`].
pub struct EmptyStateAction {
    id: ElementId,
    label: SharedString,
    icon: Option<AnyElement>,
    variant: ActionVariant,
    disabled: bool,
    loading: bool,
    shortcut: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl EmptyStateAction {
    /// A primary button. The id has to be unique within the empty state.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            variant: ActionVariant::Primary,
            disabled: false,
            loading: false,
            shortcut: None,
            on_click: None,
        }
    }

    /// Draws the button outlined instead of filled.
    pub fn secondary(mut self) -> Self {
        self.variant = ActionVariant::Secondary;
        self
    }

    /// Sets the variant.
    pub fn variant(mut self, variant: ActionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Shows an element, usually a 16px icon, before the label.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Dims the button and ignores clicks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a spinner in place of the icon and ignores clicks, for work started by the button.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Shows a key hint after the label, such as `"⌘N"` or `"Ctrl+N"`.
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Runs when the button is clicked.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A small help link under the actions, with an info icon before it.
pub struct EmptyStateLink {
    label: SharedString,
    on_click: Option<ClickHandler>,
}

impl EmptyStateLink {
    /// A link with the given label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
        }
    }

    /// Runs when the link is clicked, for example `cx.open_url(..)`.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A card in the quick guides grid at the bottom of an [`EmptyState`].
pub struct EmptyStateGuide {
    id: ElementId,
    label: SharedString,
    icon: Option<AnyElement>,
    on_click: Option<ClickHandler>,
}

impl EmptyStateGuide {
    /// A guide card. The id has to be unique within the empty state.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            on_click: None,
        }
    }

    /// Shows an element, usually a 14px icon, before the label.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Runs when the card is clicked.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// An empty state: illustration, title, description, actions, link and guides, in that order.
/// Every part except the title is optional. Children are added to the action row after the actions.
#[derive(IntoElement)]
pub struct EmptyState {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    illustration: Option<Illustration>,
    actions: Vec<EmptyStateAction>,
    children: Vec<AnyElement>,
    link: Option<EmptyStateLink>,
    guides: Vec<EmptyStateGuide>,
    guides_title: Option<SharedString>,
    size: EmptyStateSize,
    align: EmptyStateAlign,
    colors: Option<EmptyStateColors>,
    entrance: Option<EmptyStateEntrance>,
    looping: Option<IllustrationLoop>,
    play: Option<IllustrationPlay>,
    loop_speed: f32,
    illustration_scale: f32,
}

impl EmptyState {
    /// An empty state with a title. The id scopes the ids of its buttons and its entrance animation.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            illustration: None,
            actions: Vec::new(),
            children: Vec::new(),
            link: None,
            guides: Vec::new(),
            guides_title: None,
            size: EmptyStateSize::Md,
            align: EmptyStateAlign::Center,
            colors: None,
            entrance: None,
            looping: None,
            play: None,
            loop_speed: 1.,
            illustration_scale: 1.,
        }
    }

    /// The muted text under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The illustration above the title.
    pub fn illustration(mut self, illustration: Illustration) -> Self {
        self.illustration = Some(illustration);
        self
    }

    /// Adds a button to the action row.
    pub fn action(mut self, action: EmptyStateAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Adds several buttons to the action row.
    pub fn actions(mut self, actions: impl IntoIterator<Item = EmptyStateAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// The help link under the actions.
    pub fn link(mut self, link: EmptyStateLink) -> Self {
        self.link = Some(link);
        self
    }

    /// Adds a card to the quick guides grid.
    pub fn guide(mut self, guide: EmptyStateGuide) -> Self {
        self.guides.push(guide);
        self
    }

    /// Adds several cards to the quick guides grid.
    pub fn guides(mut self, guides: impl IntoIterator<Item = EmptyStateGuide>) -> Self {
        self.guides.extend(guides);
        self
    }

    /// The muted heading above the quick guides.
    pub fn guides_title(mut self, title: impl Into<SharedString>) -> Self {
        self.guides_title = Some(title.into());
        self
    }

    /// Picks the inline, the compact or the full-page layout.
    pub fn size(mut self, size: EmptyStateSize) -> Self {
        self.size = size;
        self
    }

    /// Centers every part, or lines them up at the left edge.
    pub fn align(mut self, align: EmptyStateAlign) -> Self {
        self.align = align;
        self
    }

    /// Overrides the palette. Without it, the light or dark palette follows the window appearance.
    pub fn colors(mut self, colors: EmptyStateColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Fades each part in while it rises 6px, staggered by 40ms, the first time it is shown.
    /// `animated(true)` is `entrance(EmptyStateEntrance::Rise)`.
    pub fn animated(mut self, animated: bool) -> Self {
        self.entrance = animated.then_some(EmptyStateEntrance::Rise);
        self
    }

    /// Brings each part in with the given entrance, staggered by 40ms, the first time it is shown.
    pub fn entrance(mut self, entrance: EmptyStateEntrance) -> Self {
        self.entrance = Some(entrance);
        self
    }

    /// Keeps the illustration moving in a loop.
    ///
    /// Members, Invoices, Integrations, Photos, Bookmarks, Backups, Places, Cart, Domains and
    /// Recordings also answer a click on a primary action once, and then go on with the loop.
    pub fn looping(mut self, looping: IllustrationLoop) -> Self {
        self.looping = Some(looping);
        self
    }

    /// Sets when the loop plays: always, while the pointer is over the empty state, or once.
    /// Plays the default loop when no loop is set.
    pub fn play(mut self, play: IllustrationPlay) -> Self {
        self.play = Some(play);
        self
    }

    /// Plays the loop faster or slower: `2.` is twice as fast, `0.5` half as fast. Values of zero
    /// and below are ignored.
    pub fn loop_speed(mut self, speed: f32) -> Self {
        if speed > 0. {
            self.loop_speed = speed;
        }
        self
    }

    /// Draws the illustration larger or smaller than its own size: `1.5` is one and a half times
    /// as large. Values of zero and below are ignored.
    pub fn illustration_scale(mut self, scale: f32) -> Self {
        if scale > 0. {
            self.illustration_scale = scale;
        }
        self
    }
}

impl ParentElement for EmptyState {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

const ENTER: f32 = 220.;
const STAGGER: f32 = 40.;
const RISE: f32 = 6.;
const SPIN: u64 = 800;
const SPINNER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path d="M8 1.75a6.25 6.25 0 1 1-6.25 6.25" fill="none" stroke="#fff" stroke-width="1.75" stroke-linecap="round"/></svg>"##;

struct Metrics {
    title: f32,
    title_leading: f32,
    description: f32,
    description_width: f32,
    stack_gap: f32,
    sections_gap: f32,
    guides_text: f32,
    art_scale: f32,
    button: ButtonMetrics,
}

#[derive(Clone, Copy)]
struct ButtonMetrics {
    height: f32,
    padding: f32,
    text: f32,
    gap: f32,
}

fn metrics(size: EmptyStateSize) -> Metrics {
    let regular = ButtonMetrics {
        height: 36.,
        padding: 16.,
        text: 14.,
        gap: 8.,
    };
    match size {
        EmptyStateSize::Sm => Metrics {
            title: 14.,
            title_leading: 1.4,
            description: 13.,
            description_width: 320.,
            stack_gap: 14.,
            sections_gap: 24.,
            guides_text: 12.,
            art_scale: 0.6,
            button: ButtonMetrics {
                height: 28.,
                padding: 10.,
                text: 13.,
                gap: 6.,
            },
        },
        EmptyStateSize::Md => Metrics {
            title: 16.,
            title_leading: 1.4,
            description: 14.,
            description_width: 384.,
            stack_gap: 20.,
            sections_gap: 40.,
            guides_text: 12.,
            art_scale: 1.,
            button: regular,
        },
        EmptyStateSize::Lg => Metrics {
            title: 24.,
            title_leading: 1.25,
            description: 14.,
            description_width: 400.,
            stack_gap: 24.,
            sections_gap: 96.,
            guides_text: 14.,
            art_scale: 1.,
            button: regular,
        },
    }
}

fn ease_out(t: f32) -> f32 {
    1. - (1. - t).powi(5)
}

fn lift(entrance: EmptyStateEntrance, delta: f32) -> f32 {
    match entrance {
        EmptyStateEntrance::Rise => (1. - delta) * RISE,
        EmptyStateEntrance::Fade => 0.,
    }
}

fn enter(
    part: Div,
    root: &ElementId,
    index: usize,
    entrance: Option<EmptyStateEntrance>,
) -> AnyElement {
    let Some(entrance) = entrance else {
        return part.into_any_element();
    };
    let delay = STAGGER * index as f32;
    let total = ENTER + delay;
    part.relative()
        .with_animation(
            ElementId::Name(format!("{root}-enter-{index}").into()),
            gpui::Animation::new(Duration::from_millis(total as u64))
                .with_easing(move |t| ease_out(((t * total - delay) / ENTER).clamp(0., 1.))),
            move |part, delta| part.opacity(delta).top(px(lift(entrance, delta))),
        )
        .into_any_element()
}

fn spinner(id: &ElementId, color: gpui::Rgba, size: f32) -> AnyElement {
    svg()
        .data(SPINNER.as_bytes())
        .size(px(size))
        .flex_none()
        .text_color(color)
        .with_animation(
            ElementId::Name(format!("{id}-spinner").into()),
            gpui::Animation::new(Duration::from_millis(SPIN)).repeat(),
            |spinner, delta| {
                spinner.with_transformation(Transformation::rotate(radians(delta * TAU)))
            },
        )
        .into_any_element()
}

fn keys(keys: SharedString, fg: gpui::Rgba, bg: gpui::Rgba, text: f32) -> AnyElement {
    div()
        .flex()
        .items_center()
        .flex_none()
        .h(px(text + 6.))
        .px(px(5.))
        .rounded(px(4.))
        .bg(colors::mix(fg, bg, 0.12))
        .text_color(colors::mix(fg, bg, 0.7))
        .text_size(px(text - 2.))
        .line_height(px(text - 2.))
        .font_weight(FontWeight::MEDIUM)
        .child(keys)
        .into_any_element()
}

fn action(
    button: EmptyStateAction,
    colors: &EmptyStateColors,
    size: ButtonMetrics,
    press: Option<PressHandler>,
) -> AnyElement {
    let primary = button.variant == ActionVariant::Primary;
    let (bg, fg, border, hover) = if primary {
        (
            colors.foreground,
            colors.background,
            colors.foreground,
            colors::mix(colors.foreground, colors.background, 0.85),
        )
    } else {
        (
            colors.surface,
            colors.foreground,
            colors.border,
            colors::mix(colors.foreground, colors.surface, 0.04),
        )
    };
    let disabled = button.disabled;
    let loading = button.loading;
    let idle = !disabled && !loading;
    let lead = if loading {
        Some(spinner(&button.id, fg, size.text))
    } else {
        button
            .icon
            .map(|icon| div().flex().flex_none().child(icon).into_any_element())
    };
    div()
        .id(button.id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(size.gap))
        .min_h(px(size.height))
        .px(px(size.padding))
        .rounded(px(6.))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(px(size.text))
        .line_height(px(size.text))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .when(disabled, |this| this.opacity(0.5))
        .when(idle, |this| {
            this.cursor_pointer().hover(move |style| {
                style
                    .bg(hover)
                    .border_color(if primary { hover } else { border })
            })
        })
        .children(lead)
        .child(button.label)
        .when_some(button.shortcut, |this, shortcut| {
            this.child(keys(shortcut, fg, bg, size.text))
        })
        .when(
            idle && (button.on_click.is_some() || press.is_some()),
            |this| {
                this.on_click(move |event, window, cx| {
                    if let Some(press) = &press {
                        press(cx);
                    }
                    if let Some(handler) = &button.on_click {
                        handler(event, window, cx);
                    }
                })
            },
        )
        .into_any_element()
}

fn link(link: EmptyStateLink, root: &ElementId, colors: &EmptyStateColors) -> AnyElement {
    let foreground = colors.foreground;
    div()
        .id(ElementId::Name(format!("{root}-link").into()))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(colors.muted)
        .cursor_pointer()
        .hover(move |style| style.text_color(foreground))
        .child(img(image::info(colors.muted)).size(px(14.)).flex_none())
        .child(link.label)
        .when_some(link.on_click, |this, handler| {
            this.on_click(move |event, window, cx| handler(event, window, cx))
        })
        .into_any_element()
}

const STACKED: f32 = 480.;

fn guide(guide: EmptyStateGuide, colors: &EmptyStateColors) -> AnyElement {
    let hover = colors::mix(colors.foreground, colors.surface, 0.04);
    div()
        .id(guide.id)
        .flex()
        .items_center()
        .gap(px(10.))
        .min_w_0()
        .px(px(14.))
        .py(px(12.))
        .rounded(px(6.))
        .border_1()
        .border_color(colors.border)
        .text_color(colors.foreground)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .when_some(guide.icon, |this, icon| {
            this.child(
                div()
                    .flex()
                    .flex_none()
                    .text_color(colors.muted)
                    .child(icon),
            )
        })
        .child(div().min_w_0().truncate().child(guide.label))
        .child(
            img(image::chevron(colors.muted))
                .size(px(16.))
                .ml_auto()
                .flex_none(),
        )
        .when_some(guide.on_click, |this, handler| {
            this.on_click(move |event, window, cx| handler(event, window, cx))
        })
        .into_any_element()
}

struct Motion {
    looping: Option<IllustrationLoop>,
    play: IllustrationPlay,
    pace: motion::Pace,
}

impl Motion {
    fn new(
        looping: Option<IllustrationLoop>,
        play: Option<IllustrationPlay>,
        pace: motion::Pace,
    ) -> Self {
        Self {
            looping: looping.or(play.map(|_| IllustrationLoop::default())),
            play: play.unwrap_or_default(),
            pace,
        }
    }

    fn subject(&self, illustration: Illustration) -> Option<Subject> {
        let kind = self.looping?;
        illustration.response()?;
        Some(Subject {
            illustration,
            kind,
            play: self.play,
            speed: self.pace.speed,
        })
    }

    fn hover_round(&self, illustration: Illustration) -> Option<Duration> {
        let kind = self.looping?;
        (self.play == IllustrationPlay::Hover)
            .then(|| motion::round_time(illustration, kind, self.pace.speed))
    }
}

fn hover_state(root: &ElementId, window: &mut Window, cx: &mut App) -> gpui::Entity<Hover> {
    window.use_keyed_state(
        ElementId::Name(format!("{root}-hover").into()),
        cx,
        |_, _| Hover::default(),
    )
}

fn press_handler(
    subject: Subject,
    presses: gpui::Entity<Presses>,
    hover: Option<gpui::Entity<Hover>>,
) -> PressHandler {
    Rc::new(move |cx| {
        let hovered = hover
            .as_ref()
            .map_or(0., |hover| hover.read(cx).looped_for());
        presses.update(cx, |presses, cx| {
            presses.press(&subject, hovered, cx);
            cx.notify();
        });
    })
}

fn watch_hover(
    element: gpui::Stateful<Div>,
    hover: gpui::Entity<Hover>,
    round: Duration,
) -> gpui::Stateful<Div> {
    let exit = hover.clone();
    element
        .on_hover(move |hovered, _, cx| {
            let hovered = *hovered;
            hover.update(cx, |state, cx| {
                if hovered {
                    state.enter(cx);
                } else {
                    state.leave(round);
                }
                cx.notify();
            });
        })
        .on_mouse_exit(move |_, _, cx| {
            exit.update(cx, |state, cx| {
                state.leave(round);
                cx.notify();
            });
        })
}

fn art(
    illustration: Illustration,
    motion: &Motion,
    hover: Option<&gpui::Entity<Hover>>,
    presses: Option<&gpui::Entity<Presses>>,
    colors: &EmptyStateColors,
    root: &ElementId,
    cx: &App,
) -> AnyElement {
    let (w, h) = illustration.size();
    let pace = motion.pace;
    let moving = motion.looping;
    let playback = match (motion.play, hover) {
        (IllustrationPlay::Always, _) => Playback::Free,
        (IllustrationPlay::Once, _) => Playback::Once,
        (IllustrationPlay::Hover, Some(hover)) => hover.read(cx).playback(),
        (IllustrationPlay::Hover, None) => Playback::Still,
    };
    match moving {
        Some(kind) => {
            let presses = presses.map(|presses| presses.read(cx));
            motion::looped(illustration, kind, colors, root, pace, playback, presses)
                .into_any_element()
        }
        None if colors.accent.is_some() => motion::looped(
            illustration,
            motion.looping.unwrap_or_default(),
            colors,
            root,
            pace,
            Playback::Still,
            None,
        )
        .into_any_element(),
        None => img(image::illustration(illustration, colors))
            .w(px(w * pace.scale))
            .h(px(h * pace.scale))
            .flex_none()
            .into_any_element(),
    }
}

/// An illustration on its own, without the text and the actions of an [`EmptyState`].
///
/// ```ignore
/// use gpui_empty_states::{Artwork, Illustration, IllustrationLoop};
///
/// Artwork::new("inbox-art", Illustration::Inbox)
///     .scale(0.5)
///     .looping(IllustrationLoop::Float)
/// ```
#[derive(IntoElement)]
pub struct Artwork {
    id: ElementId,
    illustration: Illustration,
    colors: Option<EmptyStateColors>,
    looping: Option<IllustrationLoop>,
    play: Option<IllustrationPlay>,
    loop_speed: f32,
    scale: f32,
}

impl Artwork {
    /// An illustration at its own size. The id scopes its loop animation.
    pub fn new(id: impl Into<ElementId>, illustration: Illustration) -> Self {
        Self {
            id: id.into(),
            illustration,
            colors: None,
            looping: None,
            play: None,
            loop_speed: 1.,
            scale: 1.,
        }
    }

    /// Overrides the palette. Without it, the light or dark palette follows the window appearance.
    pub fn colors(mut self, colors: EmptyStateColors) -> Self {
        self.colors = Some(colors);
        self
    }

    /// Keeps the illustration moving in a loop.
    pub fn looping(mut self, looping: IllustrationLoop) -> Self {
        self.looping = Some(looping);
        self
    }

    /// Sets when the loop plays: always, while the pointer is over the illustration, or once.
    /// Plays the default loop when no loop is set.
    pub fn play(mut self, play: IllustrationPlay) -> Self {
        self.play = Some(play);
        self
    }

    /// Plays the loop faster or slower. Values of zero and below are ignored.
    pub fn loop_speed(mut self, speed: f32) -> Self {
        if speed > 0. {
            self.loop_speed = speed;
        }
        self
    }

    /// Draws the illustration larger or smaller than its own size. Values of zero and below are
    /// ignored.
    pub fn scale(mut self, scale: f32) -> Self {
        if scale > 0. {
            self.scale = scale;
        }
        self
    }
}

impl RenderOnce for Artwork {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self
            .colors
            .unwrap_or_else(|| EmptyStateColors::for_appearance(window.appearance()));
        let motion = Motion::new(
            self.looping,
            self.play,
            motion::Pace {
                scale: self.scale,
                speed: self.loop_speed,
            },
        );
        let round = motion.hover_round(self.illustration);
        let hover = round.map(|_| hover_state(&self.id, window, cx));
        let art = art(
            self.illustration,
            &motion,
            hover.as_ref(),
            None,
            &colors,
            &self.id,
            cx,
        );
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .child(art)
            .when_some(hover.zip(round), |this, (hover, round)| {
                watch_hover(this, hover, round)
            })
    }
}

impl RenderOnce for EmptyState {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self
            .colors
            .unwrap_or_else(|| EmptyStateColors::for_appearance(window.appearance()));
        let size = metrics(self.size);
        let start = self.align == EmptyStateAlign::Start;
        let root = self.id;
        let entrance = self.entrance;
        let mut index = 0;
        let mut next = || {
            index += 1;
            index - 1
        };
        let line_up = |part: Div| {
            if start {
                part.justify_start()
            } else {
                part.justify_center()
            }
        };

        let motion = Motion::new(
            self.looping,
            self.play,
            motion::Pace {
                scale: self.illustration_scale * size.art_scale,
                speed: self.loop_speed,
            },
        );
        let round = self
            .illustration
            .and_then(|illustration| motion.hover_round(illustration));
        let hover = round.map(|_| hover_state(&root, window, cx));
        let subject = self
            .illustration
            .and_then(|illustration| motion.subject(illustration));
        let presses = subject.map(|_| {
            window.use_keyed_state(
                ElementId::Name(format!("{root}-presses").into()),
                cx,
                |_, cx| Presses::new(cx),
            )
        });
        let press = subject
            .zip(presses.clone())
            .map(|(subject, presses)| press_handler(subject, presses, hover.clone()));

        let mut main = div()
            .flex()
            .flex_col()
            .when(start, |this| this.items_start())
            .when(!start, |this| this.items_center())
            .w_full()
            .gap(px(size.stack_gap));

        if let Some(illustration) = self.illustration {
            let art = art(
                illustration,
                &motion,
                hover.as_ref(),
                presses.as_ref(),
                &colors,
                &root,
                cx,
            );
            main = main.child(enter(
                line_up(div().flex()).child(art),
                &root,
                next(),
                entrance,
            ));
        }

        main = main.child(enter(
            div()
                .flex()
                .flex_col()
                .when(start, |this| this.items_start())
                .when(!start, |this| this.items_center())
                .gap(px(if self.size == EmptyStateSize::Sm {
                    4.
                } else {
                    8.
                }))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(size.title))
                        .line_height(relative(size.title_leading))
                        .text_color(colors.foreground)
                        .child(self.title),
                )
                .when_some(self.description, |this, description| {
                    this.child(
                        div()
                            .max_w(px(size.description_width))
                            .text_size(px(size.description))
                            .line_height(relative(1.625))
                            .text_color(colors.muted)
                            .child(description),
                    )
                }),
            &root,
            next(),
            entrance,
        ));

        if !self.actions.is_empty() || !self.children.is_empty() {
            main = main.child(enter(
                line_up(div().flex().flex_wrap())
                    .gap(px(size.button.gap))
                    .children(self.actions.into_iter().map(|button| {
                        let press = press
                            .clone()
                            .filter(|_| button.variant == ActionVariant::Primary);
                        action(button, &colors, size.button, press)
                    }))
                    .children(self.children),
                &root,
                next(),
                entrance,
            ));
        }

        if let Some(help) = self.link {
            main = main.child(enter(
                line_up(div().flex()).child(link(help, &root, &colors)),
                &root,
                next(),
                entrance,
            ));
        }

        let guides = (!self.guides.is_empty()).then(|| {
            enter(
                div()
                    .w_full()
                    .max_w(px(448.))
                    .text_size(px(size.guides_text))
                    .when_some(self.guides_title, |this, title| {
                        this.child(div().mb(px(12.)).text_color(colors.muted).child(title))
                    })
                    .child(
                        div()
                            .grid()
                            .grid_cols(if window.viewport_size().width <= px(STACKED) {
                                1
                            } else {
                                2
                            })
                            .gap(px(12.))
                            .children(self.guides.into_iter().map(|card| guide(card, &colors))),
                    ),
                &root,
                next(),
                entrance,
            )
        });

        div()
            .id(root)
            .flex()
            .flex_col()
            .when(start, |this| this.items_start().text_left())
            .when(!start, |this| this.items_center().text_center())
            .justify_center()
            .w_full()
            .min_w_0()
            .text_color(colors.foreground)
            .gap(px(size.sections_gap))
            .map(|this| match self.size {
                EmptyStateSize::Sm => this.px(px(16.)).py(px(24.)),
                EmptyStateSize::Md => this.min_h(px(300.)).px(px(24.)).py(px(48.)),
                EmptyStateSize::Lg => this.px(px(20.)).py(px(48.)),
            })
            .child(main)
            .children(guides)
            .when_some(hover.zip(round), |this, (hover, round)| {
                watch_hover(this, hover, round)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_rise_entrance_lifts() {
        assert_eq!(lift(EmptyStateEntrance::Rise, 0.), RISE);
        assert_eq!(lift(EmptyStateEntrance::Rise, 1.), 0.);
        assert_eq!(lift(EmptyStateEntrance::Fade, 0.), 0.);
    }

    #[test]
    fn speed_and_scale_ignore_zero_and_below() {
        let state = EmptyState::new("state", "Title")
            .loop_speed(0.)
            .illustration_scale(-1.);
        assert_eq!(state.loop_speed, 1.);
        assert_eq!(state.illustration_scale, 1.);
        let state = state.loop_speed(2.).illustration_scale(1.5);
        assert_eq!(state.loop_speed, 2.);
        assert_eq!(state.illustration_scale, 1.5);
    }

    #[test]
    fn artwork_ignores_a_scale_of_zero_and_below() {
        let art = Artwork::new("art", Illustration::Inbox)
            .scale(0.)
            .loop_speed(-2.);
        assert_eq!((art.scale, art.loop_speed), (1., 1.));
        assert_eq!(art.scale(0.5).scale, 0.5);
    }

    #[test]
    fn a_loading_action_keeps_its_shortcut() {
        let action = EmptyStateAction::new("new", "New project")
            .shortcut("⌘N")
            .loading(true);
        assert!(action.loading);
        assert_eq!(action.shortcut.as_deref(), Some("⌘N"));
    }

    #[test]
    fn playing_without_a_loop_uses_the_default_loop() {
        let pace = motion::Pace {
            scale: 1.,
            speed: 1.,
        };
        let motion = Motion::new(None, Some(IllustrationPlay::Hover), pace);
        assert_eq!(motion.looping, Some(IllustrationLoop::Float));
        assert_eq!(Motion::new(None, None, pace).looping, None);
        assert_eq!(
            Motion::new(Some(IllustrationLoop::Pulse), None, pace).play,
            IllustrationPlay::Always
        );
    }

    #[test]
    fn the_small_size_shrinks_the_illustration() {
        assert_eq!(metrics(EmptyStateSize::Sm).art_scale, 0.6);
        assert_eq!(metrics(EmptyStateSize::Md).art_scale, 1.);
        let state = EmptyState::new("state", "Title")
            .size(EmptyStateSize::Sm)
            .align(EmptyStateAlign::Start);
        assert_eq!(
            (state.size, state.align),
            (EmptyStateSize::Sm, EmptyStateAlign::Start)
        );
    }

    #[test]
    fn animated_is_the_rise_entrance() {
        let state = EmptyState::new("state", "Title").animated(true);
        assert_eq!(state.entrance, Some(EmptyStateEntrance::Rise));
        assert_eq!(state.animated(false).entrance, None);
    }
}

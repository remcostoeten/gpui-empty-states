//! The editor of the crate, behind the `editor` feature: a contact sheet of the
//! illustrations, a live [`EmptyState`], an inspector for every option, and the Rust and
//! the install commands for the state on screen.
//!
//! ```text
//! cargo install gpui-empty-states --features editor
//! gpui-empty-states-editor
//! ```

mod source;
mod syntax;

use syntax::Language;

use std::borrow::Cow;
use std::time::Duration;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Bounds, ClipboardItem, Context, CursorStyle, Div, FontWeight,
    InteractiveElement, IntoElement, ListHorizontalSizingBehavior, MouseButton, MouseMoveEvent,
    ParentElement, Render, Rgba, ScrollStrategy, SharedString, Stateful,
    StatefulInteractiveElement, Styled, StyledText, UniformListScrollHandle, Window, WindowBounds,
    WindowOptions, div, px, size, uniform_list,
};

use crate::{
    Artwork, EmptyState, EmptyStateAction, EmptyStateColors, EmptyStateEntrance, EmptyStateGuide,
    EmptyStateLink, EmptyStateSize, Illustration, IllustrationLoop,
};

const NARROW: f32 = 980.;
const PHONE: f32 = 560.;
const THUMB: f32 = 0.5;
const COPIED: u64 = 1500;
const RAIL: (f32, f32, f32) = (264., 180., 440.);
const PANEL: (f32, f32, f32) = (328., 260., 560.);
const SOURCE: (f32, f32, f32) = (230., 60., 640.);
const SOURCE_HEADER: f32 = 46.;
const STAGE_WIDTH: f32 = 400.;
const STAGE_HEIGHT: f32 = 360.;
const MODE_ROW: f32 = 44.;
const FILES: f32 = 190.;
const FILES_HEIGHT: f32 = 92.;
const WRAP: usize = 72;
const INSTALL: &str = "\
# From nothing to a window with this empty state.
# Needs a current stable Rust toolchain: https://rustup.rs
cargo new empty-demo
cd empty-demo
cargo add gpui-empty-states
cargo add gpui-pre@=0.3.10 --rename gpui --no-default-features
cargo add gpui-pre-platform@=0.3.10 --rename gpui_platform \\
    --features font-kit,x11,wayland,runtime_shaders

# Replace src/main.rs with the main.rs tab, then
cargo run

# Already on gpui-pre 0.3.10, gpui-kit 0.8 or gpui-component 0.8?
# Then cargo add gpui-empty-states is all you need.
# Paste the Snippet tab into a view.";

const FONTS: [&[u8]; 4] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
];

const FEATURED: Illustration = Illustration::Cart;

fn gallery() -> [Illustration; 41] {
    let mut all = Illustration::ALL;
    if let Some(index) = all.iter().position(|item| *item == FEATURED) {
        all[..=index].rotate_right(1);
    }
    all
}

struct Sample {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    action: &'static str,
}

fn sample(illustration: Illustration) -> Sample {
    let (id, title, description, action) = match illustration {
        Illustration::Records => (
            "records",
            "Your record space is empty",
            "Connect a source or upload a CSV to add records.",
            "Connect source",
        ),
        Illustration::Projects => (
            "projects",
            "No projects to show",
            "Create a project or start from a template.",
            "New project",
        ),
        Illustration::Search => (
            "search",
            "No results found",
            "Try a different search term or clear the filters.",
            "Clear filters",
        ),
        Illustration::Chart => (
            "analytics",
            "No data yet",
            "Charts appear here once the first events arrive.",
            "View setup guide",
        ),
        Illustration::Upload => (
            "uploads",
            "No files uploaded",
            "Drop files here or browse to upload.",
            "Browse files",
        ),
        Illustration::Activity => (
            "activity",
            "No activity yet",
            "Events show up here as your team makes changes.",
            "Refresh",
        ),
        Illustration::Inbox => (
            "inbox",
            "You're all caught up",
            "New notifications will land here.",
            "Notification settings",
        ),
        Illustration::Comments => (
            "comments",
            "No comments yet",
            "Start the conversation with the first comment.",
            "Write a comment",
        ),
        Illustration::Offline => (
            "offline",
            "You're offline",
            "Changes sync when you're back online.",
            "Try again",
        ),
        Illustration::Trash => (
            "trash",
            "Trash is empty",
            "Deleted items stay here for 30 days.",
            "Back to files",
        ),
        Illustration::Calendar => (
            "calendar",
            "Nothing scheduled",
            "Events you create or accept appear on your calendar.",
            "New event",
        ),
        Illustration::Keyhole => (
            "api-keys",
            "No API keys yet",
            "Create a key to authenticate requests to the API.",
            "Create key",
        ),
        Illustration::KeyRing => (
            "tokens",
            "No tokens issued",
            "Tokens you issue for integrations are listed here.",
            "Issue token",
        ),
        Illustration::KeyMatrix => (
            "secrets",
            "No secrets stored",
            "Add a secret to share it with your deployments.",
            "Add secret",
        ),
        Illustration::Organizations => (
            "organizations",
            "Enable organizations",
            "Let users create organizations and manage members.",
            "Enable organizations",
        ),
        Illustration::FileSources => (
            "file-sources",
            "No file sources are linked",
            "Link a storage workspace to start receiving files.",
            "Link storage",
        ),
        Illustration::Candles => (
            "positions",
            "No open positions",
            "Open a long or a short and it shows up here.",
            "Open a position",
        ),
        Illustration::Coins => (
            "wallet",
            "No funds in this wallet",
            "Deposit paper money to place your first trade.",
            "Deposit funds",
        ),
        Illustration::OrderBook => (
            "order-book",
            "No open orders",
            "A limit order waits here until the price reaches it.",
            "Place a limit order",
        ),
        Illustration::Tray => (
            "messages",
            "No new messages",
            "Messages from your team appear here.",
            "Invite your team",
        ),
        Illustration::Tiles => (
            "workspace-search",
            "No results for \u{201c}q3 plan\u{201d}",
            "This workspace has no match. Search the other ones too.",
            "Search all workspaces",
        ),
        Illustration::KeyCard => (
            "credentials",
            "No credentials saved",
            "Save a key to use it in your scripts and servers.",
            "Save key",
        ),
        Illustration::Terminal => (
            "deployments",
            "Nothing deployed yet",
            "Push to main to start the first build. Its logs appear here.",
            "Read deploy guide",
        ),
        Illustration::Envelope => (
            "mail",
            "No unread mail",
            "New mail appears here as it arrives.",
            "Write mail",
        ),
        Illustration::Query => (
            "query",
            "No rows returned",
            "Check the conditions, or query a longer period.",
            "Edit query",
        ),
        Illustration::Token => (
            "access-tokens",
            "No access tokens yet",
            "Create a token to call the API from your own code.",
            "Create token",
        ),
        Illustration::Pipeline => (
            "pipeline",
            "No pipeline runs yet",
            "Push to main, or start the first run yourself.",
            "Run pipeline",
        ),
        Illustration::Lens => (
            "filters",
            "No items match these filters",
            "Remove a filter to see more items.",
            "Clear filters",
        ),
        Illustration::Chimes => (
            "notifications",
            "No new notifications",
            "Mentions, replies and review requests appear here.",
            "Notification settings",
        ),
        Illustration::Lock => (
            "vault",
            "No secrets stored yet",
            "Add a secret to share it with your deployments.",
            "Add secret",
        ),
        Illustration::FlipBoard => (
            "releases",
            "No releases yet",
            "Draft a release to publish your first version.",
            "Draft release",
        ),
        Illustration::Members => (
            "members",
            "No one else here yet",
            "Invite people to work on this project with you.",
            "Invite people",
        ),
        Illustration::Invoices => (
            "invoices",
            "No invoices yet",
            "Your first invoice appears here after the trial ends.",
            "Add billing details",
        ),
        Illustration::Integrations => (
            "integrations",
            "Nothing connected",
            "Connect a tool to bring its data into this workspace.",
            "Browse integrations",
        ),
        Illustration::Photos => (
            "photos",
            "No photos yet",
            "Add photos, or drop them anywhere on this page.",
            "Add photos",
        ),
        Illustration::Bookmarks => (
            "bookmarks",
            "Nothing saved",
            "Bookmark a page and it waits for you here.",
            "Browse pages",
        ),
        Illustration::Backups => (
            "backups",
            "No backups yet",
            "Run one now, or set a schedule to run them every night.",
            "Run a backup",
        ),
        Illustration::Places => (
            "places",
            "No places saved",
            "Search for an address, or drop a pin on the map.",
            "Drop a pin",
        ),
        Illustration::Cart => (
            "cart",
            "Your cart is empty",
            "Items you add stay here for 30 days.",
            "Continue shopping",
        ),
        Illustration::Domains => (
            "domains",
            "No domains added",
            "Add a domain you own and point its DNS here.",
            "Add domain",
        ),
        Illustration::Recordings => (
            "recordings",
            "No recordings yet",
            "Record a call and its transcript appears here.",
            "Start recording",
        ),
    };
    Sample {
        id,
        title,
        description,
        action,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Setting {
    Size(EmptyStateSize),
    Entrance(Option<EmptyStateEntrance>),
    Loop(Option<IllustrationLoop>),
    Speed(f32),
    Scale(f32),
    Dark(bool),
    Actions,
    Link,
    Guides,
    Copying(bool),
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Install,
    App,
    Snippet,
}

const TABS: [(&str, Tab); 3] = [
    ("Install", Tab::Install),
    ("main.rs", Tab::App),
    ("Snippet", Tab::Snippet),
];

type Options = &'static [(&'static str, Setting)];

const SIZES: Options = &[
    ("Compact", Setting::Size(EmptyStateSize::Md)),
    ("Full page", Setting::Size(EmptyStateSize::Lg)),
];
const ENTRANCES: Options = &[
    ("None", Setting::Entrance(None)),
    ("Rise", Setting::Entrance(Some(EmptyStateEntrance::Rise))),
    ("Fade", Setting::Entrance(Some(EmptyStateEntrance::Fade))),
];
const LOOPS: Options = &[
    ("Still", Setting::Loop(None)),
    ("Float", Setting::Loop(Some(IllustrationLoop::Float))),
    ("Spread", Setting::Loop(Some(IllustrationLoop::Spread))),
    ("Pulse", Setting::Loop(Some(IllustrationLoop::Pulse))),
];
const SCALES: [f32; 4] = [0.75, 1., 1.5, 2.];
const MODES: Options = &[
    ("Crate", Setting::Copying(false)),
    ("Copy source", Setting::Copying(true)),
];
const SPEEDS: [f32; 4] = [0.5, 1., 2., 4.];
const PARTS: [(&str, Setting); 3] = [
    ("Actions", Setting::Actions),
    ("Help link", Setting::Link),
    ("Quick guides", Setting::Guides),
];
const LINKS: [(&str, &str); 3] = [
    ("crates.io", "https://crates.io/crates/gpui-empty-states"),
    (
        "GitHub",
        "https://github.com/remcostoeten/gpui-empty-states",
    ),
    ("docs.rs", "https://docs.rs/gpui-empty-states"),
];

struct Editor {
    selected: Illustration,
    dark: bool,
    size: EmptyStateSize,
    entrance: Option<EmptyStateEntrance>,
    looping: Option<IllustrationLoop>,
    speed: f32,
    scale: f32,
    actions: bool,
    link: bool,
    guides: bool,
    replay: usize,
    copied: bool,
    copied_all: bool,
    copying: bool,
    file: usize,
    scroll: UniformListScrollHandle,
    hovered: Option<Illustration>,
    tab: Tab,
    open: bool,
    rail: f32,
    panel: f32,
    source: f32,
    drag: Option<Edge>,
    view: (f32, f32),
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Rail,
    Panel,
    Source,
}

fn import(names: &[&str], module: &str) -> String {
    let one = format!("use {module}::{{{}}};", names.join(", "));
    if one.len() <= WRAP {
        return one;
    }
    let mut rows = vec![String::new()];
    for name in names {
        let last = rows.len() - 1;
        if !rows[last].is_empty() && rows[last].len() + name.len() + 2 > WRAP - 4 {
            rows.push(String::new());
        }
        let last = rows.len() - 1;
        if !rows[last].is_empty() {
            rows[last].push(' ');
        }
        rows[last].push_str(name);
        rows[last].push(',');
    }
    let body = rows
        .iter()
        .map(|row| format!("    {row}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("use {module}::{{\n{body}\n}};")
}

fn number(value: f32) -> String {
    if value.fract() == 0. {
        format!("{value}.")
    } else {
        format!("{value}")
    }
}

impl Editor {
    fn new(dark: bool) -> Self {
        Self {
            selected: FEATURED,
            dark,
            size: EmptyStateSize::Lg,
            entrance: Some(EmptyStateEntrance::Rise),
            looping: Some(IllustrationLoop::Float),
            speed: 1.,
            scale: 1.,
            actions: true,
            link: true,
            guides: true,
            replay: 0,
            copied: false,
            copied_all: false,
            copying: false,
            file: 0,
            scroll: UniformListScrollHandle::new(),
            hovered: None,
            tab: Tab::Snippet,
            open: true,
            rail: RAIL.0,
            panel: PANEL.0,
            source: SOURCE.0,
            drag: None,
            view: (1260., 860.),
        }
    }

    fn columns(&self) -> (f32, f32) {
        let spare = (self.rail + self.panel + STAGE_WIDTH - self.view.0).max(0.);
        let rail = (self.rail - spare).max(RAIL.1);
        let left = spare - (self.rail - rail);
        (rail, (self.panel - left).max(PANEL.1))
    }

    fn source_height(&self) -> f32 {
        if self.view.0 < NARROW {
            return self.source;
        }
        let most = self.view.1 - self.chrome() - STAGE_HEIGHT;
        self.source.min(most.max(SOURCE.1))
    }

    fn resize(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(edge) = self.drag else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.drag = None;
            cx.notify();
            return;
        }
        let (x, y) = (f32::from(event.position.x), f32::from(event.position.y));
        let (width, height) = self.view;
        let (rail, panel) = self.columns();
        match edge {
            Edge::Rail => {
                let most = RAIL.2.min(width - panel - STAGE_WIDTH);
                self.rail = x.clamp(RAIL.1, most.max(RAIL.1));
            }
            Edge::Panel => {
                let most = PANEL.2.min(width - rail - STAGE_WIDTH);
                self.panel = (width - x).clamp(PANEL.1, most.max(PANEL.1));
            }
            Edge::Source => {
                let chrome = self.chrome();
                let most = SOURCE.2.min(height - chrome - STAGE_HEIGHT);
                self.source = (height - y - chrome).clamp(SOURCE.1, most.max(SOURCE.1));
            }
        }
        cx.notify();
    }

    fn chrome(&self) -> f32 {
        if self.tab == Tab::Install {
            SOURCE_HEADER + MODE_ROW
        } else {
            SOURCE_HEADER
        }
    }

    fn handle(
        &self,
        edge: Edge,
        colors: EmptyStateColors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = self.drag == Some(edge);
        let line = if active {
            blend(colors.border, colors.foreground, 0.5)
        } else {
            colors.border
        };
        let wash = blend(colors.background, colors.foreground, 0.08);
        let (id, vertical) = match edge {
            Edge::Rail => ("resize-rail", true),
            Edge::Panel => ("resize-panel", true),
            Edge::Source => ("resize-source", false),
        };
        let handle = div()
            .id(id)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .when(active, |handle| handle.bg(wash))
            .hover(move |style| style.bg(wash))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.drag = Some(edge);
                    cx.notify();
                }),
            );
        if vertical {
            handle
                .w(px(5.))
                .h_full()
                .cursor(CursorStyle::ResizeColumn)
                .child(div().w(px(1.)).h_full().bg(line))
        } else {
            handle
                .h(px(5.))
                .w_full()
                .cursor(CursorStyle::ResizeRow)
                .child(div().h(px(1.)).w_full().bg(line))
        }
    }

    fn holds(&self, setting: Setting) -> bool {
        match setting {
            Setting::Size(size) => self.size == size,
            Setting::Entrance(entrance) => self.entrance == entrance,
            Setting::Loop(looping) => self.looping == looping,
            Setting::Speed(speed) => self.speed == speed,
            Setting::Scale(scale) => self.scale == scale,
            Setting::Dark(dark) => self.dark == dark,
            Setting::Actions => self.actions,
            Setting::Link => self.link,
            Setting::Guides => self.guides,
            Setting::Copying(copying) => self.copying == copying,
        }
    }

    fn apply(&mut self, setting: Setting) {
        match setting {
            Setting::Size(size) => self.size = size,
            Setting::Entrance(entrance) => {
                self.entrance = entrance;
                self.replay += 1;
            }
            Setting::Loop(looping) => self.looping = looping,
            Setting::Speed(speed) => self.speed = speed,
            Setting::Scale(scale) => self.scale = scale,
            Setting::Dark(dark) => self.dark = dark,
            Setting::Actions => self.actions = !self.actions,
            Setting::Link => self.link = !self.link,
            Setting::Guides => self.guides = !self.guides,
            Setting::Copying(copying) => {
                self.copying = copying;
                self.file = 0;
            }
        }
    }

    fn colors(&self) -> EmptyStateColors {
        if self.dark {
            EmptyStateColors::dark()
        } else {
            EmptyStateColors::light()
        }
    }

    fn state(&self) -> EmptyState {
        let sample = sample(self.selected);
        let id = format!("stage-{:?}-{}", self.selected, self.replay);
        let mut state = EmptyState::new(id, sample.title)
            .description(sample.description)
            .illustration(self.selected)
            .size(self.size)
            .loop_speed(self.speed)
            .illustration_scale(self.scale)
            .colors(self.colors());
        if let Some(entrance) = self.entrance {
            state = state.entrance(entrance);
        }
        if let Some(looping) = self.looping {
            state = state.looping(looping);
        }
        if self.actions {
            state = state
                .action(EmptyStateAction::new("primary", sample.action))
                .action(EmptyStateAction::new("secondary", "Import").secondary());
        }
        if self.link {
            state = state.link(
                EmptyStateLink::new("Learn more")
                    .on_click(|_, _, cx| cx.open_url("https://www.remcostoeten.com")),
            );
        }
        if self.guides {
            state = state.guides_title("Quick starts").guides([
                EmptyStateGuide::new("import", "Import a repository"),
                EmptyStateGuide::new("cli", "Deploy from the CLI"),
            ]);
        }
        state
    }

    fn builder(&self) -> (Vec<&'static str>, Vec<String>) {
        let sample = sample(self.selected);
        let mut imports = vec!["EmptyState", "Illustration"];
        let mut lines = vec![
            format!("EmptyState::new(\"{}\", \"{}\")", sample.id, sample.title),
            format!("    .description(\"{}\")", sample.description),
            format!("    .illustration(Illustration::{:?})", self.selected),
        ];
        if self.size == EmptyStateSize::Lg {
            imports.push("EmptyStateSize");
            lines.push("    .size(EmptyStateSize::Lg)".into());
        }
        match self.entrance {
            Some(EmptyStateEntrance::Rise) => lines.push("    .animated(true)".into()),
            Some(EmptyStateEntrance::Fade) => {
                imports.push("EmptyStateEntrance");
                lines.push("    .entrance(EmptyStateEntrance::Fade)".into());
            }
            None => {}
        }
        if let Some(looping) = self.looping {
            imports.push("IllustrationLoop");
            lines.push(format!("    .looping(IllustrationLoop::{looping:?})"));
            if self.speed != 1. {
                lines.push(format!("    .loop_speed({})", number(self.speed)));
            }
        }
        if self.scale != 1. {
            lines.push(format!("    .illustration_scale({})", number(self.scale)));
        }
        if self.actions {
            imports.push("EmptyStateAction");
            lines.push(format!(
                "    .action(EmptyStateAction::new(\"primary\", \"{}\"))",
                sample.action
            ));
            lines.push(
                "    .action(EmptyStateAction::new(\"secondary\", \"Import\").secondary())".into(),
            );
        }
        if self.link {
            imports.push("EmptyStateLink");
            lines.push("    .link(EmptyStateLink::new(\"Learn more\"))".into());
        }
        if self.guides {
            imports.push("EmptyStateGuide");
            lines.push("    .guides_title(\"Quick starts\")".into());
            lines.push("    .guides([".into());
            lines.push("        EmptyStateGuide::new(\"import\", \"Import a repository\"),".into());
            lines.push("        EmptyStateGuide::new(\"cli\", \"Deploy from the CLI\"),".into());
            lines.push("    ])".into());
        }
        (imports, lines)
    }

    fn snippet(&self) -> String {
        let (mut imports, lines) = self.builder();
        imports.sort_unstable();
        format!(
            "{}\n\n{}",
            import(&imports, self.module()),
            lines.join("\n")
        )
    }

    fn module(&self) -> &'static str {
        if self.copying {
            source::MODULE
        } else {
            "gpui_empty_states"
        }
    }

    fn mod_line(&self) -> &'static str {
        if self.copying {
            "mod empty_states;\n"
        } else {
            ""
        }
    }

    fn app(&self) -> String {
        let (mut imports, lines) = self.builder();
        imports.push("EmptyStateColors");
        imports.sort_unstable();
        let state = lines
            .iter()
            .map(|line| format!("                {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "\
use gpui::{{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, size,
}};
{}{}

struct Demo;

impl Render for Demo {{
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {{
        let colors = EmptyStateColors::for_appearance(window.appearance());
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(colors.background)
            .child(
{state},
            )
    }}
}}

fn main() {{
    gpui_platform::application().run(|cx: &mut App| {{
        let bounds = Bounds::centered(None, size(px(900.), px(640.)), cx);
        let options = WindowOptions {{
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        }};
        if let Err(error) = cx.open_window(options, |_, cx| cx.new(|_| Demo)) {{
            eprintln!(\"could not open the window: {{error}}\");
            cx.quit();
        }}
        cx.activate(true);
    }});
}}",
            self.mod_line(),
            import(&imports, self.module())
        )
    }

    fn text(&self) -> String {
        match self.tab {
            Tab::Install if self.copying => source::files()[self.file].text.clone(),
            Tab::Install => INSTALL.to_string(),
            Tab::App => self.app(),
            Tab::Snippet => self.snippet(),
        }
    }

    fn copy(&mut self, all: bool, cx: &mut Context<Self>) {
        let text = if all {
            source::everything()
        } else {
            self.text()
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.copied = !all;
        self.copied_all = all;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(COPIED))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.copied = false;
                this.copied_all = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn tile(
        &self,
        illustration: Illustration,
        colors: EmptyStateColors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let name = format!("{illustration:?}");
        let selected = illustration == self.selected;
        let awake = selected || self.hovered == Some(illustration);
        let art = Artwork::new(SharedString::from(format!("art-{name}")), illustration)
            .scale(THUMB)
            .colors(colors);
        div()
            .id(SharedString::from(format!("tile-{name}")))
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .justify_between()
            .h(px(100.))
            .pt(px(10.))
            .pb(px(9.))
            .cursor_pointer()
            .when(selected, |tile| {
                tile.bg(blend(colors.background, colors.foreground, 0.05))
                    .children(marks(colors))
            })
            .when(!selected, |tile| {
                tile.hover(move |style| style.bg(blend(colors.background, colors.foreground, 0.03)))
            })
            .child(
                div()
                    .h(px(64.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if awake {
                        art.looping(IllustrationLoop::Float)
                    } else {
                        art
                    }),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(if selected {
                        colors.foreground
                    } else {
                        colors.muted
                    })
                    .child(name),
            )
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered {
                    this.hovered = Some(illustration);
                } else if this.hovered == Some(illustration) {
                    this.hovered = None;
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = illustration;
                cx.notify();
            }))
    }

    fn rail(&self, colors: EmptyStateColors, cx: &mut Context<Self>) -> Div {
        let tiles = gallery().map(|illustration| self.tile(illustration, colors, cx));
        let links = LINKS.map(|(label, url)| {
            div()
                .id(label)
                .text_size(px(11.5))
                .text_color(colors.muted)
                .cursor_pointer()
                .hover(move |style| style.text_color(colors.foreground))
                .child(label)
                .on_click(move |_, _, cx| cx.open_url(url))
        });
        div()
            .w(px(self.columns().0))
            .h_full()
            .flex()
            .flex_col()
            .flex_none()
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .px(px(16.))
                    .pt(px(16.))
                    .pb(px(12.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("gpui-empty-states"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(colors.muted)
                            .child(concat!("v", env!("CARGO_PKG_VERSION"))),
                    ),
            )
            .child(
                div()
                    .id("sheet")
                    .flex_1()
                    .overflow_y_scroll()
                    .restrict_scroll_to_axis()
                    .px(px(12.))
                    .pb(px(12.))
                    .child(div().grid().grid_cols(2).gap(px(4.)).children(tiles)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(14.))
                    .px(px(16.))
                    .py(px(12.))
                    .border_t_1()
                    .border_color(colors.border)
                    .children(links),
            )
    }

    fn strip(&self, colors: EmptyStateColors, cx: &mut Context<Self>) -> Stateful<Div> {
        let tiles = gallery().map(|illustration| self.tile(illustration, colors, cx).w(px(108.)));
        div()
            .id("strip")
            .flex()
            .flex_none()
            .gap(px(4.))
            .p(px(12.))
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .border_b_1()
            .border_color(colors.border)
            .children(tiles)
    }

    fn segments(
        &self,
        name: &'static str,
        options: Options,
        colors: EmptyStateColors,
        cx: &mut Context<Self>,
    ) -> Div {
        let buttons = options.iter().map(|&(label, setting)| {
            let on = self.holds(setting);
            div()
                .id(SharedString::from(format!("{name}-{label}")))
                .flex()
                .flex_1()
                .justify_center()
                .py(px(4.))
                .rounded(px(5.))
                .border_1()
                .text_size(px(12.))
                .whitespace_nowrap()
                .cursor_pointer()
                .when(on, |button| {
                    button.bg(colors.background).border_color(colors.border)
                })
                .when(!on, |button| {
                    button
                        .border_color(gpui::transparent_black())
                        .text_color(colors.muted)
                        .hover(move |style| style.text_color(colors.foreground))
                })
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply(setting);
                    cx.notify();
                }))
        });
        div()
            .flex()
            .flex_1()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(7.))
            .bg(blend(colors.background, colors.foreground, 0.07))
            .children(buttons)
    }

    fn meter(
        &self,
        name: &'static str,
        steps: [(Setting, String); 4],
        colors: EmptyStateColors,
        cx: &mut Context<Self>,
    ) -> Div {
        let level = steps
            .iter()
            .position(|(setting, _)| self.holds(*setting))
            .unwrap_or(0);
        let value = steps[level].1.clone();
        let bars = steps.into_iter().enumerate().map(|(index, (setting, _))| {
            div()
                .id(SharedString::from(format!("{name}-{index}")))
                .flex()
                .items_end()
                .h(px(22.))
                .cursor_pointer()
                .hover(|style| style.opacity(0.7))
                .child(
                    div()
                        .w(px(13.))
                        .h(px(7. + 5. * index as f32))
                        .rounded(px(1.5))
                        .bg(if index <= level {
                            colors.foreground
                        } else {
                            colors.border
                        }),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply(setting);
                    cx.notify();
                }))
        });
        div()
            .flex()
            .flex_1()
            .items_end()
            .justify_end()
            .gap(px(12.))
            .child(div().flex().items_end().gap(px(3.)).children(bars))
            .child(
                div()
                    .w(px(40.))
                    .flex()
                    .justify_end()
                    .text_size(px(12.))
                    .child(value),
            )
    }

    fn switch(
        &self,
        name: &'static str,
        setting: Setting,
        colors: EmptyStateColors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = self.holds(setting);
        div()
            .id(name)
            .flex()
            .flex_none()
            .items_center()
            .w(px(32.))
            .h(px(18.))
            .p(px(2.))
            .rounded(px(9.))
            .cursor_pointer()
            .bg(if on { colors.foreground } else { colors.border })
            .when(on, |track| track.justify_end())
            .child(div().size(px(14.)).rounded(px(7.)).bg(if on {
                colors.background
            } else {
                colors.muted
            }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.apply(setting);
                cx.notify();
            }))
    }

    fn swatch(
        &self,
        dark: bool,
        colors: EmptyStateColors,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = self.dark == dark;
        let palette = if dark {
            EmptyStateColors::dark()
        } else {
            EmptyStateColors::light()
        };
        div()
            .id(if dark { "dark" } else { "light" })
            .flex()
            .items_center()
            .gap(px(7.))
            .pl(px(5.))
            .pr(px(10.))
            .py(px(4.))
            .rounded(px(7.))
            .border_1()
            .border_color(if on { colors.foreground } else { colors.border })
            .cursor_pointer()
            .text_size(px(12.))
            .when(!on, |swatch| swatch.text_color(colors.muted))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(16.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(palette.border)
                    .bg(palette.background)
                    .child(div().size(px(6.)).rounded(px(3.)).bg(palette.foreground)),
            )
            .child(if dark { "Dark" } else { "Light" })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.apply(Setting::Dark(dark));
                cx.notify();
            }))
    }

    fn inspector(&self, colors: EmptyStateColors, columns: u16, cx: &mut Context<Self>) -> Div {
        let (width, height) = self.selected.size();
        let scales = SCALES.map(|scale| {
            let label = format!("{}%", (scale * 100.).round());
            (Setting::Scale(scale), label)
        });
        let speeds = SPEEDS.map(|speed| (Setting::Speed(speed), format!("{speed}\u{d7}")));
        let replay = chip("replay".into(), colors, false)
            .flex_none()
            .child("Replay")
            .on_click(cx.listener(|this, _, _, cx| {
                this.replay += 1;
                cx.notify();
            }));
        let layout = section()
            .child(row("Layout", colors).child(self.segments("size", SIZES, colors, cx)))
            .child(row("Drawing", colors).child(self.meter("scale", scales, colors, cx)));
        let motion = section()
            .child(
                row("Entrance", colors)
                    .child(self.segments("entrance", ENTRANCES, colors, cx))
                    .child(replay),
            )
            .child(row("Loop", colors).child(self.segments("loop", LOOPS, colors, cx)))
            .child(row("Speed", colors).child(self.meter("speed", speeds, colors, cx)));
        let parts = section().children(PARTS.map(|(label, setting)| {
            row(label, colors)
                .justify_between()
                .child(self.switch(label, setting, colors, cx))
        }));
        let palette = section().child(
            row("Palette", colors).child(
                div()
                    .flex()
                    .flex_1()
                    .justify_end()
                    .gap(px(6.))
                    .child(self.swatch(true, colors, cx))
                    .child(self.swatch(false, colors, cx)),
            ),
        );
        let heading = div()
            .flex()
            .items_baseline()
            .justify_between()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("{:?}", self.selected)),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(colors.muted)
                    .child(format!("{width} \u{d7} {height}")),
            );
        let rule = || div().h(px(1.)).flex_none().bg(colors.border);
        if columns > 1 {
            return div()
                .grid()
                .grid_cols(columns)
                .gap_x(px(28.))
                .gap_y(px(18.))
                .p(px(16.))
                .child(layout)
                .child(motion)
                .child(parts)
                .child(palette);
        }
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(16.))
            .child(heading)
            .child(rule())
            .child(layout)
            .child(rule())
            .child(motion)
            .child(rule())
            .child(parts)
            .child(rule())
            .child(palette)
    }

    fn modes(&self, colors: EmptyStateColors, cx: &mut Context<Self>) -> Div {
        let note = if self.copying && self.view.0 < PHONE {
            String::from("Add mod empty_states;")
        } else if self.copying {
            format!(
                "Put these in {}/ and add `mod empty_states;` to main.rs",
                source::FOLDER
            )
        } else {
            String::new()
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .h(px(MODE_ROW))
            .px(px(16.))
            .flex_none()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .w(px(220.))
                    .child(self.segments("mode", MODES, colors, cx)),
            )
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(px(11.5))
                    .text_color(colors.muted)
                    .child(note),
            )
    }

    fn files(&self, colors: EmptyStateColors, cx: &mut Context<Self>) -> Div {
        let dark = self.dark;
        let index = self.file;
        let rows = source::files().iter().enumerate().map(|(at, file)| {
            let on = at == index;
            div()
                .id(SharedString::from(format!("file-{}", file.name)))
                .flex()
                .items_center()
                .justify_between()
                .px(px(8.))
                .py(px(5.))
                .rounded(px(6.))
                .cursor_pointer()
                .font_family("Geist Mono")
                .text_size(px(11.5))
                .when(on, |row| row.bg(colors.border))
                .when(!on, |row| {
                    row.text_color(colors.muted)
                        .hover(move |style| style.text_color(colors.foreground))
                })
                .child(file.name)
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(colors.muted)
                        .child(format!("{}", file.lines)),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.file = at;
                    this.scroll.scroll_to_item(0, ScrollStrategy::Top);
                    cx.notify();
                }))
        });
        let list = uniform_list(
            "source-lines",
            source::files()[index].lines,
            move |range, _, _| {
                let file = &source::files()[index];
                file.text
                    .lines()
                    .skip(range.start)
                    .take(range.len())
                    .map(|line| {
                        let line = source::shown(line).replace(' ', "\u{a0}");
                        let marks = syntax::highlights(&line, Language::Rust, dark);
                        div()
                            .h(px(19.))
                            .whitespace_nowrap()
                            .child(StyledText::new(line).with_highlights(marks))
                    })
                    .collect::<Vec<_>>()
            },
        )
        .track_scroll(&self.scroll)
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .with_width_from_item(Some(source::files()[index].widest))
        .size_full();
        let phone = self.view.0 < PHONE;
        div()
            .flex()
            .when(phone, |files| files.flex_col())
            .h(px(self.source_height()))
            .border_t_1()
            .border_color(colors.border)
            .child(
                div()
                    .id("files")
                    .flex_none()
                    .when(phone, |list| list.w_full().h(px(FILES_HEIGHT)).border_b_1())
                    .when(!phone, |list| list.w(px(FILES)).h_full().border_r_1())
                    .overflow_y_scroll()
                    .restrict_scroll_to_axis()
                    .border_color(colors.border)
                    .p(px(12.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .px(px(8.))
                            .pb(px(6.))
                            .text_size(px(11.))
                            .text_color(colors.muted)
                            .child(format!("{}/", source::FOLDER)),
                    )
                    .children(rows),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .when(!phone, |code| code.h_full())
                    .px(px(16.))
                    .py(px(10.))
                    .font_family("Geist Mono")
                    .text_size(px(12.))
                    .line_height(px(19.))
                    .child(list),
            )
    }

    fn source(&self, colors: EmptyStateColors, framed: bool, cx: &mut Context<Self>) -> Div {
        let dark = self.dark;
        let language = match self.tab {
            Tab::Install => Language::Shell,
            Tab::App | Tab::Snippet => Language::Rust,
        };
        let tabs = TABS.map(|(label, tab)| {
            let on = self.tab == tab;
            div()
                .id(label)
                .py(px(6.))
                .border_b_1()
                .border_color(gpui::transparent_black())
                .text_size(px(12.))
                .cursor_pointer()
                .when(on, |tab| tab.border_color(colors.foreground))
                .when(!on, |tab| {
                    tab.text_color(colors.muted)
                        .hover(move |style| style.text_color(colors.foreground))
                })
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.tab = tab;
                    this.open = true;
                    cx.notify();
                }))
        });
        let copy = chip("copy".into(), colors, false)
            .child(if self.copied { "Copied" } else { "Copy" })
            .on_click(cx.listener(|this, _, _, cx| this.copy(false, cx)));
        let everything = chip("copy-all".into(), colors, false)
            .child(if self.copied_all {
                "Copied"
            } else {
                "Copy all"
            })
            .on_click(cx.listener(|this, _, _, cx| this.copy(true, cx)));
        let installing = self.tab == Tab::Install;
        let copying = installing && self.copying;
        let toggle = chip("toggle".into(), colors, false)
            .child(if self.open { "Hide" } else { "Show" })
            .on_click(cx.listener(|this, _, _, cx| {
                this.open = !this.open;
                cx.notify();
            }));
        let lines = if copying {
            Vec::new()
        } else {
            self.text().lines().map(String::from).collect::<Vec<_>>()
        };
        let body = div()
            .id("source")
            .h(px(self.source_height()))
            .overflow_scroll()
            .restrict_scroll_to_axis()
            .px(px(16.))
            .pb(px(12.))
            .font_family("Geist Mono")
            .text_size(px(12.))
            .line_height(px(19.))
            .children(lines.into_iter().map(|line| {
                let line = line.replace(' ', "\u{a0}");
                let marks = syntax::highlights(&line, language, dark);
                div()
                    .h(px(19.))
                    .whitespace_nowrap()
                    .child(StyledText::new(line).with_highlights(marks))
            }));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .when(framed, |panel| {
                panel.border_t_1().border_color(colors.border)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(16.))
                    .py(px(8.))
                    .child(div().flex().gap(px(18.)).children(tabs))
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .child(copy)
                            .when(copying, |row| row.child(everything))
                            .child(toggle),
                    ),
            )
            .when(self.open && installing, |panel| {
                panel.child(self.modes(colors, cx))
            })
            .when(self.open && copying, |panel| {
                panel.child(self.files(colors, cx))
            })
            .when(self.open && !copying, |panel| panel.child(body))
    }
}

fn chip(id: SharedString, colors: EmptyStateColors, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(9.))
        .py(px(5.))
        .rounded(px(6.))
        .border_1()
        .border_color(colors.border)
        .cursor_pointer()
        .text_size(px(12.))
        .when(on, |chip| chip.bg(colors.border))
        .when(!on, |chip| {
            chip.text_color(colors.muted)
                .hover(move |style| style.bg(colors.border))
        })
}

fn blend(from: Rgba, to: Rgba, amount: f32) -> Rgba {
    Rgba {
        r: from.r + (to.r - from.r) * amount,
        g: from.g + (to.g - from.g) * amount,
        b: from.b + (to.b - from.b) * amount,
        a: from.a + (to.a - from.a) * amount,
    }
}

fn marks(colors: EmptyStateColors) -> [Div; 4] {
    [(true, true), (true, false), (false, true), (false, false)].map(|(top, left)| {
        let mark = div()
            .absolute()
            .size(px(7.))
            .border_color(colors.foreground);
        let mark = if top {
            mark.top_0().border_t_1()
        } else {
            mark.bottom_0().border_b_1()
        };
        if left {
            mark.left_0().border_l_1()
        } else {
            mark.right_0().border_r_1()
        }
    })
}

fn section() -> Div {
    div().flex().flex_col().gap(px(8.))
}

fn row(label: &'static str, colors: EmptyStateColors) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .min_h(px(28.))
        .child(
            div()
                .flex_none()
                .min_w(px(74.))
                .whitespace_nowrap()
                .text_size(px(12.))
                .text_color(colors.muted)
                .child(label),
        )
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = window.viewport_size();
        self.view = (f32::from(view.width), f32::from(view.height));
        let narrow = self.view.0 < NARROW;
        let colors = self.colors();
        let stage = div()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .child(self.state());
        let root = div()
            .id("root")
            .size_full()
            .flex()
            .bg(colors.background)
            .text_color(colors.foreground)
            .font_family("Geist")
            .text_size(px(13.));
        if narrow {
            let columns = if self.view.0 < PHONE { 1 } else { 2 };
            return root
                .flex_col()
                .overflow_y_scroll()
                .restrict_scroll_to_axis()
                .child(self.strip(colors, cx))
                .child(stage.min_h(px(460.)).flex_none())
                .child(
                    div()
                        .flex_none()
                        .border_t_1()
                        .border_color(colors.border)
                        .child(self.inspector(colors, columns, cx)),
                )
                .child(self.source(colors, true, cx));
        }
        root.on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
            this.resize(event, cx);
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                if this.drag.take().is_some() {
                    cx.notify();
                }
            }),
        )
        .child(self.rail(colors, cx))
        .child(self.handle(Edge::Rail, colors, cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("stage")
                        .flex_1()
                        .overflow_y_scroll()
                        .restrict_scroll_to_axis()
                        .child(stage.min_h_full()),
                )
                .when(self.open, |column| {
                    column.child(self.handle(Edge::Source, colors, cx))
                })
                .child(self.source(colors, !self.open, cx)),
        )
        .child(self.handle(Edge::Panel, colors, cx))
        .child(
            div()
                .id("panel")
                .w(px(self.columns().1))
                .h_full()
                .flex_none()
                .overflow_y_scroll()
                .restrict_scroll_to_axis()
                .child(self.inspector(colors, 1, cx)),
        )
    }
}

fn open(cx: &mut App, dark: bool) {
    let fonts = FONTS.map(Cow::Borrowed).to_vec();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("could not load the fonts: {error}");
    }
    let bounds = Bounds::centered(None, size(px(1260.), px(860.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        ..Default::default()
    };
    let opened = cx.open_window(options, |_, cx| cx.new(|_| Editor::new(dark)));
    if let Err(error) = opened {
        eprintln!("could not open the window: {error}");
        cx.quit();
    }
    cx.activate(true);
}

/// Opens the editor in a native window, in the dark or the light palette, and runs
/// until the window closes.
#[cfg(not(target_family = "wasm"))]
pub fn run(dark: bool) {
    gpui_platform::application().run(move |cx: &mut App| open(cx, dark));
}

/// Starts the editor on a canvas when the WebAssembly build of the crate loads.
#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web().run(|cx: &mut App| open(cx, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_full_program_holds_the_snippet_and_a_main() {
        let editor = Editor::new(true);
        let app = editor.app();
        assert!(app.contains("fn main()"));
        assert!(app.contains("impl Render for Demo"));
        assert!(app.contains("                EmptyState::new(\"cart\", \"Your cart is empty\")"));
        assert!(app.contains("EmptyStateColors"));
        assert!(!editor.snippet().contains("fn main()"));
    }

    #[test]
    fn the_gallery_starts_with_the_featured_illustration() {
        let gallery = gallery();
        assert!(gallery[0] == FEATURED);
        assert!(Illustration::ALL.iter().all(|item| gallery.contains(item)));
    }

    #[test]
    fn the_stage_keeps_its_room_in_a_small_window() {
        let mut editor = Editor::new(true);
        editor.rail = RAIL.2;
        editor.panel = PANEL.2;
        editor.view = (1100., 620.);
        let (rail, panel) = editor.columns();
        assert!(rail >= RAIL.1 && panel >= PANEL.1);
        assert!(editor.view.0 - rail - panel >= STAGE_WIDTH);
        assert!(editor.source_height() < editor.source);
        editor.view = (2000., 1200.);
        assert!(editor.columns() == (RAIL.2, PANEL.2));
        assert!(editor.source_height() == editor.source);
    }

    #[test]
    fn every_tab_has_text() {
        let mut editor = Editor::new(true);
        for (_, tab) in TABS {
            editor.tab = tab;
            assert!(!editor.text().is_empty());
        }
        editor.tab = Tab::Install;
        assert!(editor.text().contains("cargo add gpui-empty-states"));
    }
}

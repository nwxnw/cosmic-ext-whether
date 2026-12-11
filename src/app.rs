use std::collections::HashSet;
use std::sync::LazyLock;

use cosmic::app::{Core, Task};
use cosmic::cctk::wayland_protocols::xdg::shell::client::xdg_positioner::{Anchor, Gravity};
use cosmic::iced::core::window;
use cosmic::iced::runtime::platform_specific::wayland::popup::{SctkPopupSettings, SctkPositioner};
use cosmic::iced::window::Id;
use cosmic::iced::{Alignment, Length, Limits, Rectangle, Subscription};
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::widget;
use cosmic::Application;
use cosmic::Element;

static AUTOSIZE_MAIN_ID: LazyLock<widget::Id> = LazyLock::new(|| widget::Id::new("autosize-main"));

pub(crate) const FLYOUT_MAX_WIDTH: f32 = 680.0;
/// libcosmic's `popup_container` height cap; the output cap can only lower it
pub(crate) const POPUP_MAX_HEIGHT: f32 = 1000.0;
/// space kept clear beyond the panel slot
const POPUP_SCREEN_MARGIN: f32 = 16.0;
/// Fetches every instance would send at once (startup, the refresh timer,
/// another instance's change) start after a random delay in this range, so
/// instances on several outputs don't hit the weather APIs together.
const BACKGROUND_FETCH_DELAY_MS: std::ops::Range<u64> = 500..3000;
/// The fetch after a resume waits this long, on top of the background delay,
/// so it doesn't race the network coming back up.
const RESUME_FETCH_DELAY: std::time::Duration = std::time::Duration::from_secs(5);
/// The one retry after a failed resume fetch.
const RESUME_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(60);

use crate::backend;
use crate::config::{self, detect_military_time, WhetherConfig, APP_ID};
use crate::geocoding;
use crate::types::{
    group_alerts, saved_location_name, AirQuality, Alerts, CurrentObservation, FetchState,
    Forecast, SavedLocation, SearchResult, WeatherResult,
};
use crate::views::{badge_tint, tinted_icon};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Main,
    Setup,
    Locations,
    About,
}

pub struct AppModel {
    pub(crate) core: Core,
    pub(crate) popup: Option<Id>,
    pub(crate) flyout: Option<Id>,
    pub(crate) flyout_for: Option<String>,
    pub(crate) air_quality: Option<AirQuality>,
    pub(crate) current_expanded: bool,
    pub(crate) config: WhetherConfig,
    pub(crate) config_handle: Option<cosmic::cosmic_config::Config>,
    pub(crate) forecast: Option<Forecast>,
    pub(crate) observation: Option<CurrentObservation>,
    pub(crate) fetch_state: FetchState,
    pub(crate) page: Page,
    pub(crate) search_input: String,
    pub(crate) search_results: Vec<SearchResult>,
    pub(crate) searching: bool,
    pub(crate) search_error: Option<String>,
    pub(crate) search_done: bool,
    pub(crate) hourly_offset: usize,
    pub(crate) expanded_day: Option<usize>,
    pub(crate) last_updated: Option<std::time::SystemTime>,
    pub(crate) location_names: Vec<String>,
    pub(crate) alerts: Alerts,
    /// Alert ids the user has expanded. Keyed on id, not index, so the set
    /// survives a refresh in which entries shift as alerts expire.
    pub(crate) expanded_alerts: HashSet<String>,
    pub(crate) fetch_generation: u64,
    /// The fetch generation whose first failure retries quietly instead of
    /// showing an error: the fetch sent on resume.
    pub(crate) quiet_generation: Option<u64>,
    pub(crate) military_time: bool,
    pub(crate) output_height: Option<f32>,
}

/// Number of hourly columns visible at once between the arrow buttons.
pub(crate) const HOURLY_PAGE_SIZE: usize = 6;

impl Default for AppModel {
    fn default() -> Self {
        Self {
            core: Core::default(),
            popup: None,
            flyout: None,
            flyout_for: None,
            air_quality: None,
            current_expanded: false,
            config: WhetherConfig::default(),
            config_handle: None,
            forecast: None,
            observation: None,
            fetch_state: FetchState::Idle,
            page: Page::Setup,
            search_input: String::new(),
            search_results: Vec::new(),
            searching: false,
            search_error: None,
            search_done: false,
            hourly_offset: 0,
            expanded_day: None,
            last_updated: None,
            location_names: Vec::new(),
            alerts: Alerts::default(),
            expanded_alerts: HashSet::new(),
            fetch_generation: 0,
            quiet_generation: None,
            military_time: false,
            output_height: None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Message {
    PopupClosed(Id),
    /// Panel button pressed while the popup is open: destroy child first.
    ClosePopup,
    /// The fly-out trigger row: (`layout.virtual_offset()`, row bounds).
    ToggleFlyout(String, cosmic::iced::Vector, Rectangle),
    Surface(cosmic::surface::Action<Message>),
    FetchWeather,
    WeatherFetched(u64, Box<Result<WeatherResult, String>>),
    /// A background fetch whose delay has elapsed; dropped if the generation moved on.
    DelayedFetch(u64),
    Tick(()),
    SearchInput(String),
    SearchSubmit,
    SearchResults(Result<Vec<SearchResult>, String>),
    SelectLocation(usize),

    ActivateLocation(usize),

    AddLocation,
    RemoveLocation(usize),
    BackToMain,
    ToggleUnits,
    HourlyPrev,
    HourlyNext,
    ToggleDay(usize),
    ToggleCurrentMore,
    ToggleAlert(String),
    ConfigChanged(WhetherConfig),
    OpenAbout,
    OpenUrl(String),
    Ignore,
    /// (output name, logical height) from a Wayland output event.
    OutputHeight(String, f32),
    /// The system woke from suspend.
    Resumed,
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Message>) {
        let (config, config_handle) = config::load_config();
        let page = if config.locations.is_empty() {
            Page::Setup
        } else {
            Page::Main
        };

        let location_names = config.locations.iter().map(|l| l.name.clone()).collect();
        let military_time = detect_military_time();

        let mut app = Self {
            core,
            config,
            config_handle,
            page,
            location_names,
            military_time,
            ..Default::default()
        };

        let task = if app.config.active_location().is_some() {
            app.start_background_fetch()
        } else {
            Task::none()
        };

        (app, task)
    }

    fn view(&self) -> Element<'_, Message> {
        let have_popup = self.popup;
        let icon_name = self.weather_icon_name();
        let suggested_size = self.core.applet.suggested_size(true);
        let sp = cosmic::theme::spacing();

        let size = suggested_size.0;
        let base = tinted_icon(icon_name, size, |t| {
            t.cosmic().background(t.transparent).on.into()
        });
        let icon: Element<'_, Message> = match self.panel_badge_severity() {
            Some(sev) => cosmic::iced::widget::stack![
                base,
                tinted_icon("badge-triangle-halo-symbolic", size, |t| {
                    t.cosmic().background(t.transparent).base.into()
                }),
                tinted_icon("badge-triangle-symbolic", size, move |t| {
                    badge_tint(&sev, t)
                }),
            ]
            .into(),
            None => base,
        };

        // Text from the first frame keeps the panel from clipping the temperature when it arrives.
        let temp = self
            .current_temp_text()
            .unwrap_or_else(|| "--°".to_string());
        let temp_widget = widget::text::body(temp).width(Length::Shrink);
        let content: Element<'_, Message> = if self.core.applet.is_horizontal() {
            cosmic::iced::widget::row![icon, temp_widget]
                .spacing(sp.space_xxxs)
                .align_y(Alignment::Center)
                .into()
        } else {
            cosmic::iced::widget::column![icon, temp_widget]
                .spacing(sp.space_xxxs)
                .align_x(Alignment::Center)
                .into()
        };

        let horizontal = self.core.applet.is_horizontal();
        let pad = self.core.applet.suggested_padding(true).0;

        // A zero-width spacer of slot height makes the button, and so its
        // hover highlight, fill the panel's applet slot.
        let (icon_w, icon_h) = suggested_size;
        let minor = self.core.applet.suggested_padding(true).1;
        let content: Element<'_, Message> = if horizontal {
            let slot = f32::from(icon_h + 2 * minor);
            cosmic::iced::widget::row![content, widget::Space::new().height(Length::Fixed(slot))]
                .align_y(Alignment::Center)
                .into()
        } else {
            let slot = f32::from(icon_w + 2 * minor);
            cosmic::iced::widget::column![content, widget::Space::new().width(Length::Fixed(slot))]
                .align_x(Alignment::Center)
                .into()
        };

        let button = cosmic::widget::button::custom(content)
            .padding(if horizontal { [0, pad] } else { [pad, 0] })
            .class(cosmic::theme::Button::AppletIcon)
            .on_press_with_rectangle(move |offset, bounds| {
                if have_popup.is_some() {
                    Message::ClosePopup
                } else {
                    Message::Surface(app_popup::<AppModel>(
                        |_| Default::default(),
                        move |state: &mut AppModel| {
                            let new_id = Id::unique();
                            state.military_time = detect_military_time();
                            state.popup = Some(new_id);
                            let mut popup_settings = state.core.applet.get_popup_settings(
                                state.core.main_window_id().unwrap(),
                                new_id,
                                None,
                                None,
                                None,
                            );
                            popup_settings.positioner.anchor_rect = Rectangle {
                                x: (bounds.x - offset.x) as i32,
                                y: (bounds.y - offset.y) as i32,
                                width: bounds.width as i32,
                                height: bounds.height as i32,
                            };
                            // The panel centers the applet window in a slot of icon size plus
                            // twice the minor-axis padding; push the popup out to the slot edge.
                            let (icon_w, icon_h) = state.core.applet.suggested_size(true);
                            let (_, minor) = state.core.applet.suggested_padding(true);
                            let (slot, extent) = if state.core.applet.is_horizontal() {
                                (f32::from(icon_h + 2 * minor), bounds.height)
                            } else {
                                (f32::from(icon_w + 2 * minor), bounds.width)
                            };
                            let shortfall = ((slot - extent) / 2.0).max(0.0).round() as i32;
                            let (ox, oy) = popup_settings.positioner.offset;
                            popup_settings.positioner.offset =
                                (ox + ox.signum() * shortfall, oy + oy.signum() * shortfall);
                            popup_settings
                        },
                        None,
                    ))
                }
            });

        widget::autosize::autosize(button, AUTOSIZE_MAIN_ID.clone()).into()
    }

    fn view_window(&self, id: Id) -> Element<'_, Message> {
        if self.flyout == Some(id) {
            return self.view_flyout();
        }
        let content = match &self.page {
            Page::Setup => self.view_setup(),
            Page::Main => self.view_main(),
            Page::Locations => self.view_locations(),
            Page::About => self.view_about(),
        };
        self.core
            .applet
            .popup_container(content)
            .max_height(self.popup_max_height())
            .into()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let task = self.handle(message);
        self.reconcile_flyout(task)
    }

    fn subscription(&self) -> Subscription<Message> {
        let config_sub = self
            .core()
            .watch_config::<WhetherConfig>(APP_ID)
            .map(|update| Message::ConfigChanged(update.config));

        let timer_sub = cosmic::iced::time::every(std::time::Duration::from_secs(
            self.config.refresh_interval_minutes as u64 * 60,
        ))
        .map(|_| Message::Tick(()));

        let output_sub = cosmic::iced::event::listen_with(|event, _, _| {
            use cosmic::iced::event::{wayland, PlatformSpecific};
            let cosmic::iced::Event::PlatformSpecific(PlatformSpecific::Wayland(
                wayland::Event::Output(evt, _),
            )) = event
            else {
                return None;
            };
            let info = match evt {
                wayland::OutputEvent::Created(Some(info))
                | wayland::OutputEvent::InfoUpdate(info) => info,
                _ => return None,
            };
            let (_, height) = info.logical_size?;
            Some(Message::OutputHeight(info.name?, height as f32))
        });

        let sleep_sub = Subscription::run(|| {
            use cosmic::iced::futures::StreamExt;
            weathervane::sleep_stream().map(|event| match event {
                weathervane::SleepEvent::Resumed => Message::Resumed,
            })
        });

        Subscription::batch(vec![config_sub, timer_sub, output_sub, sleep_sub])
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl AppModel {
    /// Destroy the fly-out when the row it hangs off is no longer on screen:
    /// collapsed, pruned by a fetch, cleared by a location change, or hidden
    /// by a page change. One invariant instead of a destroy at every site.
    fn reconcile_flyout(&mut self, task: Task<Message>) -> Task<Message> {
        if self.flyout.is_none() && self.flyout_for.is_none() {
            return task;
        }
        if self
            .flyout_for
            .as_deref()
            .is_some_and(|key| self.flyout_row_visible(key))
        {
            return task;
        }
        self.flyout_for = None;
        match self.flyout.take() {
            // Batched, not chained: after a location change `task` is the
            // fetch, and the destroy must not wait for it.
            Some(id) => Task::batch([task, self.update(Message::Surface(destroy_popup(id)))]),
            None => task,
        }
    }

    fn flyout_row_visible(&self, key: &str) -> bool {
        self.page == Page::Main
            && self.expanded_alerts.contains(key)
            && self.alerts.list().iter().any(|a| a.key() == key)
    }

    /// Tallest the popup can be on this output. Falls back to libcosmic's cap
    /// until the output height is known, or when not launched by the panel.
    pub(crate) fn popup_max_height(&self) -> f32 {
        let Some(height) = self.output_height else {
            return POPUP_MAX_HEIGHT;
        };
        let applet = &self.core.applet;
        let panel = if applet.is_horizontal() {
            let (_, icon_h) = applet.suggested_size(true);
            let (_, minor) = applet.suggested_padding(true);
            f32::from(icon_h + 2 * minor)
        } else {
            0.0 // vertical panel: the popup opens beside it, not above or below
        };
        (height - panel - POPUP_SCREEN_MARGIN).clamp(1.0, POPUP_MAX_HEIGHT)
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Surface(a) => {
                return cosmic::task::message(cosmic::Action::Surface(a));
            }
            Message::OutputHeight(name, height) => {
                if name == self.core.applet.output_name {
                    self.output_height = Some(height);
                }
            }
            Message::PopupClosed(id) => {
                if self.flyout == Some(id) {
                    self.flyout = None;
                    self.flyout_for = None;
                }
                if self.popup == Some(id) {
                    self.popup = None;
                    self.flyout = None;
                    self.flyout_for = None;
                }
            }
            Message::ClosePopup => {
                let Some(popup) = self.popup else {
                    return Task::none();
                };
                let close_parent = self.update(Message::Surface(destroy_popup(popup)));
                return match self.flyout.take() {
                    Some(child) => self
                        .update(Message::Surface(destroy_popup(child)))
                        .chain(close_parent),
                    None => close_parent,
                };
            }
            Message::ToggleFlyout(key, offset, bounds) => {
                let close = self
                    .flyout
                    .take()
                    .map(|id| self.update(Message::Surface(destroy_popup(id))));
                let same_row = self.flyout_for.take().is_some_and(|k| k == key);
                if same_row {
                    return close.unwrap_or_else(Task::none);
                }
                let Some(parent) = self.popup else {
                    return Task::none();
                };
                self.flyout_for = Some(key);
                let anchor_rect = Rectangle {
                    x: (bounds.x - offset.x) as i32,
                    y: (bounds.y - offset.y) as i32,
                    width: bounds.width as i32,
                    height: bounds.height as i32,
                };
                let open = self.update(Message::Surface(app_popup::<AppModel>(
                    |_| Default::default(),
                    move |state: &mut AppModel| {
                        let id = Id::unique();
                        state.flyout = Some(id);
                        SctkPopupSettings {
                            parent,
                            id,
                            positioner: SctkPositioner {
                                size: None,
                                size_limits: Limits::NONE
                                    .min_width(1.0)
                                    .max_width(FLYOUT_MAX_WIDTH)
                                    .min_height(1.0)
                                    .max_height(1000.0),
                                anchor_rect,
                                anchor: Anchor::TopRight,
                                gravity: Gravity::BottomRight,
                                // slide_y, flip_x, flip_y; no slide_x, so it flips
                                // to the other side at a screen edge, as the menu does.
                                constraint_adjustment: 15 & !1,
                                offset: (0, 0),
                                reactive: true,
                            },
                            parent_size: None,
                            // The parent already holds the seat grab, so the child
                            // inside its tree stays interactive either way; true keeps
                            // dismissal with the compositor. Spike, 2026-09-04.
                            grab: true,
                            close_with_children: false,
                            input_zone: None,
                        }
                    },
                    None,
                )));
                // Destroy the old child before the new one opens; the same
                // ordered chain the panel-button close uses.
                return match close {
                    Some(close) => close.chain(open),
                    None => open,
                };
            }
            Message::FetchWeather => {
                return self.start_fetch();
            }
            Message::DelayedFetch(generation) => {
                if generation == self.fetch_generation {
                    return fetch_weather_task(&self.config, generation);
                }
            }
            Message::WeatherFetched(generation, result) => {
                if generation != self.fetch_generation {
                    return Task::none();
                }
                match *result {
                    Ok(result) => {
                        self.fetch_state = FetchState::Loaded;
                        self.quiet_generation = None;
                        self.last_updated = Some(std::time::SystemTime::now());

                        let old_config = self.config.clone();
                        let idx = self.config.active_location_index;
                        if let Some(loc) = self.config.locations.get_mut(idx) {
                            if let Some(grid) = result.cached_grid {
                                loc.cached_grid = Some(grid);
                            }
                            if loc.name.is_empty() && !result.forecast.location_name.is_empty() {
                                loc.name = result.forecast.location_name.clone();
                            }
                        }
                        self.location_names = self
                            .config
                            .locations
                            .iter()
                            .map(|l| l.name.clone())
                            .collect();

                        self.alerts = result.alerts;
                        // Keep expansion for alerts still present; drop ids that expired.
                        let live = self.alerts.list();
                        let groups = group_alerts(live);
                        self.expanded_alerts.retain(|k| {
                            live.iter().any(|a| a.key() == *k)
                                || groups.iter().any(|g| g.key() == *k)
                        });
                        self.observation = result.observation;
                        self.air_quality = result.air_quality;
                        self.hourly_offset = 0;
                        self.expanded_day = None;
                        self.forecast = Some(result.forecast);
                        if self.config != old_config {
                            config::save_config(&self.config_handle, &self.config);
                        }
                    }
                    Err(e) => {
                        if self.quiet_generation.take() == Some(generation) {
                            tracing::warn!(
                                "weather fetch after resume failed, retrying in {}s: {e}",
                                RESUME_RETRY_DELAY.as_secs()
                            );
                            return delayed_fetch(generation, RESUME_RETRY_DELAY);
                        }
                        tracing::warn!("weather fetch failed: {e}");
                        self.fetch_state = FetchState::Error(e);
                    }
                }
            }
            Message::Tick(_) => {
                if self.config.active_location().is_some()
                    && !matches!(self.fetch_state, FetchState::Loading)
                {
                    return self.start_background_fetch();
                }
            }
            Message::SearchInput(input) => {
                if input.is_empty() {
                    self.search_results.clear();
                }
                self.search_input = input;
                self.search_done = false;
            }
            Message::SearchSubmit => {
                let query = self.search_input.clone();
                if !query.is_empty() {
                    self.searching = true;
                    self.search_error = None;
                    return Task::perform(geocoding::search_location(query), |result| {
                        cosmic::Action::App(Message::SearchResults(
                            result.map_err(|e| e.to_string()),
                        ))
                    });
                }
            }
            Message::SearchResults(Ok(results)) => {
                self.searching = false;
                self.search_error = None;
                self.search_done = true;
                self.search_results = results;
            }
            Message::SearchResults(Err(e)) => {
                self.searching = false;
                self.search_done = true;
                self.search_results.clear();
                self.search_error = Some(e);
            }
            Message::SelectLocation(i) => {
                if let Some(result) = self.search_results.get(i) {
                    let country_code = result.address.as_ref().and_then(|a| a.country_code.clone());
                    let location = SavedLocation {
                        name: saved_location_name(result),
                        lat: result.lat.clone(),
                        lon: result.lon.clone(),
                        cached_grid: None,
                        country_code,
                    };
                    self.config.locations.push(location);
                    self.config.active_location_index = self.config.locations.len() - 1;
                    self.location_names = self
                        .config
                        .locations
                        .iter()
                        .map(|l| l.name.clone())
                        .collect();
                    config::save_config(&self.config_handle, &self.config);
                    self.page = Page::Main;
                    self.search_results.clear();
                    self.search_input.clear();
                    self.search_done = false;
                    self.clear_location_data();
                    return self.start_fetch();
                }
            }

            Message::ActivateLocation(idx) => {
                if idx < self.config.locations.len() && idx != self.config.active_location_index {
                    self.config.active_location_index = idx;
                    self.location_names = self
                        .config
                        .locations
                        .iter()
                        .map(|l| l.name.clone())
                        .collect();
                    config::save_config(&self.config_handle, &self.config);
                    self.page = Page::Main;
                    self.clear_location_data();
                    return self.start_fetch();
                }
            }
            Message::AddLocation => {
                self.page = Page::Locations;
                self.search_results.clear();
                self.search_input.clear();
                self.current_expanded = false;
                self.search_done = false;
                self.search_error = None;
            }
            Message::RemoveLocation(idx) => {
                if idx < self.config.locations.len() {
                    self.config.locations.remove(idx);

                    if self.config.locations.is_empty() {
                        self.config.active_location_index = 0;
                        self.clear_to_no_location();
                        self.fetch_state = FetchState::Idle;
                        self.page = Page::Setup;
                    } else if idx == self.config.active_location_index {
                        self.config.active_location_index = 0;
                        self.location_names = self
                            .config
                            .locations
                            .iter()
                            .map(|l| l.name.clone())
                            .collect();
                        config::save_config(&self.config_handle, &self.config);
                        self.clear_location_data();
                        return self.start_fetch();
                    } else if idx < self.config.active_location_index {
                        self.config.active_location_index -= 1;
                    }

                    self.location_names = self
                        .config
                        .locations
                        .iter()
                        .map(|l| l.name.clone())
                        .collect();
                    config::save_config(&self.config_handle, &self.config);
                }
            }
            Message::HourlyPrev => {
                self.hourly_offset = self.hourly_offset.saturating_sub(HOURLY_PAGE_SIZE);
            }
            Message::HourlyNext => {
                let total = self
                    .forecast
                    .as_ref()
                    .map(|f| f.hourly_periods.len())
                    .unwrap_or(0);
                let max_offset = total.saturating_sub(HOURLY_PAGE_SIZE);
                self.hourly_offset = (self.hourly_offset + HOURLY_PAGE_SIZE).min(max_offset);
            }
            Message::ToggleCurrentMore => {
                self.current_expanded = !self.current_expanded;
            }
            Message::ToggleDay(idx) => {
                if self.expanded_day == Some(idx) {
                    self.expanded_day = None;
                } else {
                    self.expanded_day = Some(idx);
                }
            }
            Message::ToggleAlert(id) => {
                if !self.expanded_alerts.remove(&id) {
                    self.expanded_alerts.insert(id);
                }
            }
            Message::ToggleUnits => {
                self.config.use_fahrenheit = !self.config.use_fahrenheit;
                config::save_config(&self.config_handle, &self.config);
                if self.config.active_location().is_some() {
                    return self.start_fetch();
                }
            }
            Message::BackToMain => {
                self.page = if self.config.locations.is_empty() {
                    Page::Setup
                } else {
                    Page::Main
                };
                self.search_results.clear();
                self.search_input.clear();
                self.search_done = false;
                self.search_error = None;
            }
            Message::ConfigChanged(new_config) => {
                let location_changed =
                    active_identity(&self.config) != active_identity(&new_config);
                let units_changed = self.config.use_fahrenheit != new_config.use_fahrenheit;
                self.config = new_config;
                if self.config.active_location().is_none() {
                    if location_changed {
                        self.clear_to_no_location();
                        if self.page == Page::Main {
                            self.page = Page::Setup;
                        }
                    }
                } else if location_changed || units_changed {
                    if location_changed {
                        self.clear_location_data();
                    }
                    return self.start_background_fetch();
                }
            }
            Message::OpenAbout => {
                self.page = Page::About;
            }
            Message::OpenUrl(url) => {
                return Task::perform(
                    async move {
                        let _ = tokio::process::Command::new("xdg-open").arg(url).spawn();
                    },
                    |_| cosmic::Action::App(Message::Ignore),
                );
            }
            Message::Ignore => {}
            Message::Resumed => {
                // A connection pooled before the suspend is dead by now.
                weathervane::reset_http_client();
                if self.config.active_location().is_some() {
                    return self.start_resume_fetch();
                }
            }
        }
        Task::none()
    }

    /// Drop everything tied to the previous location so the view can't render it
    /// against the new one while the fetch is in flight.
    fn clear_location_data(&mut self) {
        self.forecast = None;
        self.observation = None;
        self.air_quality = None;
        self.alerts = Alerts::default();
        self.current_expanded = false;
    }

    /// No location left: drop its data and any fetch still in flight, so a late
    /// result can't bring the removed location back.
    fn clear_to_no_location(&mut self) {
        self.fetch_generation = self.fetch_generation.wrapping_add(1);
        self.clear_location_data();
        self.fetch_state = FetchState::Idle;
    }

    /// Bump the fetch generation, mark loading, and dispatch a fetch for the active
    /// location. Central choke point so every dispatch site stamps the generation
    fn start_fetch(&mut self) -> Task<Message> {
        self.fetch_generation = self.fetch_generation.wrapping_add(1);
        self.fetch_state = FetchState::Loading;
        fetch_weather_task(&self.config, self.fetch_generation)
    }

    /// `start_fetch` for fetches every instance would otherwise send together.
    fn start_background_fetch(&mut self) -> Task<Message> {
        self.fetch_generation = self.fetch_generation.wrapping_add(1);
        self.fetch_state = FetchState::Loading;
        delayed_fetch(self.fetch_generation, std::time::Duration::ZERO)
    }

    /// The fetch after a resume. Leaves the fetch state alone, so the
    /// previous data stays on screen while it runs, and its first failure
    /// retries once instead of showing an error.
    fn start_resume_fetch(&mut self) -> Task<Message> {
        self.fetch_generation = self.fetch_generation.wrapping_add(1);
        self.quiet_generation = Some(self.fetch_generation);
        delayed_fetch(self.fetch_generation, RESUME_FETCH_DELAY)
    }
}

/// A `DelayedFetch` after `base` plus a random delay from
/// `BACKGROUND_FETCH_DELAY_MS`.
fn delayed_fetch(generation: u64, base: std::time::Duration) -> Task<Message> {
    let span = BACKGROUND_FETCH_DELAY_MS.end - BACKGROUND_FETCH_DELAY_MS.start;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| u64::from(d.subsec_nanos()))
        .unwrap_or_default();
    let delay =
        base + std::time::Duration::from_millis(BACKGROUND_FETCH_DELAY_MS.start + nanos % span);
    Task::perform(async move { tokio::time::sleep(delay).await }, move |_| {
        cosmic::Action::App(Message::DelayedFetch(generation))
    })
}

/// The fields that actually determine "which" weather to fetch. Excludes cached_grid/name
/// so back-filling the grid caches doesn't read as a location change (breaks the self-watch loop).
fn active_identity(cfg: &WhetherConfig) -> Option<(&str, &str)> {
    cfg.active_location()
        .map(|l| (l.lat.as_str(), l.lon.as_str()))
}

fn fetch_weather_task(config: &WhetherConfig, generation: u64) -> Task<Message> {
    if let Some(loc) = config.active_location() {
        let lat = loc.lat.clone();
        let lon = loc.lon.clone();
        let use_fahrenheit = config.use_fahrenheit;
        let country_code = loc.country_code.clone();
        let cached_grid = loc.cached_grid.clone();
        let name = loc.name.clone();

        // Single adapter entry point: weathervane + US-only NWS shim, all mapped
        // into WeatherResult inside backend::fetch_weather.
        Task::perform(
            backend::fetch_weather(lat, lon, use_fahrenheit, country_code, cached_grid, name),
            move |result| {
                cosmic::Action::App(Message::WeatherFetched(generation, Box::new(result)))
            },
        )
    } else {
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AlertSeverity, WeatherAlert};

    fn alert(id: &str) -> WeatherAlert {
        WeatherAlert {
            id: id.into(),
            description: "text".into(),
            expires: chrono::Utc::now(),
            area_desc: "A".into(),
            event: "Wind".into(),
            headline: String::new(),
            severity: AlertSeverity::Moderate,
            kind: None,
        }
    }

    #[test]
    fn flyout_row_is_visible_only_when_expanded_present_and_on_main() {
        let mut m = AppModel::default();
        let a = alert("x");
        let key = a.key();
        m.page = Page::Main;
        m.alerts = Alerts::Local(vec![a]);
        m.expanded_alerts.insert(key.clone());
        assert!(m.flyout_row_visible(&key));

        m.expanded_alerts.clear();
        assert!(!m.flyout_row_visible(&key), "collapsed");
        m.expanded_alerts.insert(key.clone());

        m.page = Page::Locations;
        assert!(!m.flyout_row_visible(&key), "off the main page");
        m.page = Page::Main;

        m.alerts = Alerts::default();
        assert!(!m.flyout_row_visible(&key), "pruned or location changed");
    }

    #[test]
    fn panel_badge_takes_the_most_severe_local_alert() {
        let mut m = AppModel::default();
        assert_eq!(m.panel_badge_severity(), None, "no alerts");

        let mut minor = alert("a");
        minor.severity = AlertSeverity::Minor;
        let mut severe = alert("b");
        severe.severity = AlertSeverity::Severe;
        m.alerts = Alerts::Local(vec![minor, severe.clone()]);
        assert_eq!(m.panel_badge_severity(), Some(AlertSeverity::Severe));

        m.alerts = Alerts::National(vec![severe]);
        assert_eq!(m.panel_badge_severity(), None, "national never badges");
    }

    fn one_location() -> SavedLocation {
        SavedLocation {
            name: "Here".into(),
            lat: "47.6".into(),
            lon: "-122.3".into(),
            cached_grid: None,
            country_code: Some("us".into()),
        }
    }

    #[test]
    fn last_location_removed_elsewhere_clears_this_instance() {
        let mut m = AppModel::default();
        m.config.locations.push(one_location());
        m.page = Page::Main;
        m.alerts = Alerts::Local(vec![alert("a")]);
        m.fetch_state = FetchState::Loading;
        let generation = m.fetch_generation;

        let mut emptied = m.config.clone();
        emptied.locations.clear();
        let _ = m.handle(Message::ConfigChanged(emptied));

        assert_eq!(m.panel_badge_severity(), None, "badge cleared");
        assert!(m.forecast.is_none());
        assert!(matches!(m.fetch_state, FetchState::Idle));
        assert_eq!(m.page, Page::Setup);
        assert_ne!(m.fetch_generation, generation, "in-flight fetch dropped");
    }

    #[test]
    fn removing_the_last_location_drops_a_fetch_in_flight() {
        let mut m = AppModel::default();
        m.config.locations.push(one_location());
        m.page = Page::Locations;
        m.alerts = Alerts::Local(vec![alert("a")]);
        let generation = m.fetch_generation;

        let _ = m.handle(Message::RemoveLocation(0));

        assert_eq!(m.panel_badge_severity(), None);
        assert_eq!(m.page, Page::Setup);
        assert_ne!(m.fetch_generation, generation, "in-flight fetch dropped");
    }

    fn failed(generation: u64) -> Message {
        Message::WeatherFetched(generation, Box::new(Err("offline".into())))
    }

    #[test]
    fn resume_fetch_fails_quietly_once_then_shows_the_error() {
        let mut m = AppModel::default();
        m.config.locations.push(one_location());
        m.fetch_state = FetchState::Loaded;

        let _ = m.handle(Message::Resumed);
        let generation = m.fetch_generation;
        assert!(
            matches!(m.fetch_state, FetchState::Loaded),
            "no loading state"
        );

        let _ = m.handle(failed(generation));
        assert!(
            matches!(m.fetch_state, FetchState::Loaded),
            "first failure quiet"
        );

        let _ = m.handle(failed(generation));
        assert!(
            matches!(m.fetch_state, FetchState::Error(_)),
            "retry failure shows"
        );
    }

    #[test]
    fn a_refresh_after_resume_fails_loudly() {
        let mut m = AppModel::default();
        m.config.locations.push(one_location());
        let _ = m.handle(Message::Resumed);

        let _ = m.handle(Message::FetchWeather);
        let _ = m.handle(failed(m.fetch_generation));
        assert!(matches!(m.fetch_state, FetchState::Error(_)));
    }
}

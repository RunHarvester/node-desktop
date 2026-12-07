//! Tray icon and menu: state text, Turn on/off, Pause for 1 hour, Open window, Quit. A left click on the icon
//! opens the window; the menu stays on the right button.
//!
//! Windows and macOS: built on the GPUI thread, whose message loop also serves the tray (on macOS it is the menu-bar
//! icon, a template image the system recolours). Linux: libappindicator needs a running GTK main loop, so the tray
//! lives on its own GTK thread and gets updates through a channel.

use tokio::sync::mpsc;
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

use crate::strings as s;

const ID_TOGGLE: &str = "toggle";
const ID_PAUSE: &str = "pause";
const ID_OPEN: &str = "open";
const ID_QUIT: &str = "quit";
const ID_STATE: &str = "state";

/// `build.rs` embeds the .ico as resource 1.
#[cfg(windows)]
const ICON_RESOURCE: u16 = 1;
#[cfg(target_os = "linux")]
const ICON_PNG: &[u8] = include_bytes!("../../../assets/runharvester-node.png");
#[cfg(target_os = "linux")]
const ICON_PIXELS: i32 = 64;
/// Black on transparent: the menu bar uses only its alpha. 36 px for the 18 pt menu-bar height.
#[cfg(any(target_os = "macos", test))]
const TEMPLATE_PNG: &[u8] = include_bytes!("../../../assets/runharvester-node-template@2x.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Toggle,
    PauseHour,
    Open,
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayModel {
    pub state: String,
    pub node_on: bool,
    pub can_toggle: bool,
}

struct TrayParts {
    icon: TrayIcon,
    state: MenuItem,
    toggle: MenuItem,
    pause: MenuItem,
}

impl TrayParts {
    fn build(model: &TrayModel) -> anyhow::Result<Self> {
        let state = MenuItem::with_id(ID_STATE, &model.state, false, None);
        let toggle = MenuItem::with_id(ID_TOGGLE, toggle_text(model), model.can_toggle, None);
        let pause = MenuItem::with_id(ID_PAUSE, s::TRAY_PAUSE_HOUR, model.node_on, None);
        let open = MenuItem::with_id(ID_OPEN, s::TRAY_OPEN, true, None);
        let quit = MenuItem::with_id(ID_QUIT, s::MENU_QUIT, true, None);
        let menu = Menu::new();

        menu.append_items(&[
            &state,
            &PredefinedMenuItem::separator(),
            &toggle,
            &pause,
            &open,
            &PredefinedMenuItem::separator(),
            &quit,
        ])?;

        let builder = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(s::tray_tooltip(&model.state));
        #[cfg(target_os = "macos")]
        let builder = builder.with_icon_templated(app_icon()?);
        #[cfg(not(target_os = "macos"))]
        let builder = builder.with_icon(app_icon()?);
        let icon = builder.build()?;

        Ok(Self {
            icon,
            state,
            toggle,
            pause,
        })
    }

    fn apply(&self, model: &TrayModel) {
        self.state.set_text(&model.state);
        self.toggle.set_text(toggle_text(model));
        self.toggle.set_enabled(model.can_toggle);
        self.pause.set_enabled(model.node_on);

        if let Err(error) = self.icon.set_tooltip(Some(s::tray_tooltip(&model.state))) {
            tracing::debug!(%error, "tray tooltip");
        }
    }
}

fn toggle_text(model: &TrayModel) -> &'static str {
    if model.node_on {
        s::TRAY_TURN_OFF
    } else {
        s::TRAY_TURN_ON
    }
}

/// Win32 popup menus (the tray menu) are light unless the process opts in to dark mode; with it they follow the system
/// "app mode" setting, including later switches. uxtheme exports this only by ordinal (135 `SetPreferredAppMode`,
/// 136 `FlushMenuThemes`), present since Windows 10 1903; on older builds the lookup fails and menus stay light.
#[cfg(windows)]
fn follow_system_menu_theme() {
    use windows::{
        Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW},
        core::{PCSTR, w},
    };

    const ALLOW_DARK: i32 = 1;

    // SAFETY: uxtheme is a system library; the ordinals have these signatures on every build that exports them.
    unsafe {
        let Ok(uxtheme) = LoadLibraryW(w!("uxtheme.dll")) else {
            return;
        };
        let (Some(set_mode), Some(flush)) = (
            GetProcAddress(uxtheme, PCSTR(135 as *const u8)),
            GetProcAddress(uxtheme, PCSTR(136 as *const u8)),
        ) else {
            return;
        };
        let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set_mode);
        let flush: unsafe extern "system" fn() = std::mem::transmute(flush);

        set_mode(ALLOW_DARK);
        flush();
    }
}

#[cfg(windows)]
fn app_icon() -> anyhow::Result<Icon> {
    Ok(Icon::from_resource(ICON_RESOURCE, None)?)
}

/// Decoded with GDK's pixbuf loader, which the Linux tray already depends on.
#[cfg(target_os = "linux")]
fn app_icon() -> anyhow::Result<Icon> {
    use gtk::gdk_pixbuf::{InterpType, Pixbuf};

    let pixbuf = Pixbuf::from_read(std::io::Cursor::new(ICON_PNG))?
        .scale_simple(ICON_PIXELS, ICON_PIXELS, InterpType::Bilinear)
        .ok_or_else(|| anyhow::anyhow!("cannot scale the tray icon"))?
        .add_alpha(false, 0, 0, 0)?;
    let (width, height, stride) = (
        pixbuf.width() as usize,
        pixbuf.height() as usize,
        pixbuf.rowstride() as usize,
    );
    let bytes = pixbuf.read_pixel_bytes();
    let row_bytes = width * 4;
    let rgba = (0..height)
        .flat_map(|row| bytes[row * stride..row * stride + row_bytes].to_vec())
        .collect();

    Ok(Icon::from_rgba(rgba, width as u32, height as u32)?)
}

#[cfg(target_os = "macos")]
fn app_icon() -> anyhow::Result<Icon> {
    let (rgba, width, height) = decode_rgba(TEMPLATE_PNG)?;

    Ok(Icon::from_rgba(rgba, width, height)?)
}

/// The template assets are 8-bit RGBA by construction; anything else is a packaging mistake, not a case to convert.
#[cfg(any(target_os = "macos", test))]
fn decode_rgba(png_bytes: &[u8]) -> anyhow::Result<(Vec<u8>, u32, u32)> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png_bytes)).read_info()?;
    let mut rgba = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or_else(|| anyhow::anyhow!("the icon is too large"))?
    ];
    let info = reader.next_frame(&mut rgba)?;

    anyhow::ensure!(
        info.color_type == png::ColorType::Rgba && info.bit_depth == png::BitDepth::Eight,
        "the tray icon must be 8-bit RGBA, not {:?} {:?}",
        info.color_type,
        info.bit_depth
    );
    rgba.truncate(info.buffer_size());

    Ok((rgba, info.width, info.height))
}

/// Lets other sources (a second start of the app) deliver commands through the same channel.
static EXTERNAL: std::sync::OnceLock<mpsc::UnboundedSender<TrayCommand>> = std::sync::OnceLock::new();

/// Sends a command as if it came from the tray; ignored before the window listens.
pub fn send(command: TrayCommand) {
    if let Some(sender) = EXTERNAL.get() {
        let _ = sender.send(command);
    }
}

/// Delivers menu and icon clicks as they happen. The handlers run on whichever thread owns the tray, and the
/// channel wakes the GPUI task that awaits it, so nothing polls.
pub fn commands() -> mpsc::UnboundedReceiver<TrayCommand> {
    let (sender, receiver) = mpsc::unbounded_channel();
    let menu_sender = sender.clone();
    let _ = EXTERNAL.set(sender.clone());

    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let command = match event.id.as_ref() {
            ID_TOGGLE => TrayCommand::Toggle,
            ID_PAUSE => TrayCommand::PauseHour,
            ID_OPEN => TrayCommand::Open,
            ID_QUIT => TrayCommand::Quit,
            _ => return,
        };
        let _ = menu_sender.send(command);
    }));
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        let open = matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } | TrayIconEvent::DoubleClick { .. }
        );

        if open {
            let _ = sender.send(TrayCommand::Open);
        }
    }));

    receiver
}

#[cfg(not(target_os = "linux"))]
pub struct Tray(TrayParts);

#[cfg(not(target_os = "linux"))]
impl Tray {
    pub fn new(model: &TrayModel) -> anyhow::Result<Self> {
        #[cfg(windows)]
        follow_system_menu_theme();
        TrayParts::build(model).map(Self)
    }

    pub fn update(&self, model: &TrayModel) {
        self.0.apply(model);
    }
}

#[cfg(target_os = "linux")]
pub struct Tray(mpsc::UnboundedSender<TrayModel>);

#[cfg(target_os = "linux")]
impl Tray {
    pub fn new(model: &TrayModel) -> anyhow::Result<Self> {
        let (updates, mut receiver) = mpsc::unbounded_channel::<TrayModel>();
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let initial = model.clone();

        std::thread::Builder::new().name("tray".into()).spawn(move || {
            if let Err(error) = gtk::init() {
                let _ = ready_tx.send(Err(anyhow::anyhow!("GTK is unavailable: {error}")));
                return;
            }

            let parts = match TrayParts::build(&initial) {
                Ok(parts) => parts,
                Err(error) => {
                    let _ = ready_tx.send(Err(error));
                    return;
                }
            };
            let _ = ready_tx.send(Ok(()));

            gtk::glib::MainContext::default().spawn_local(async move {
                while let Some(model) = receiver.recv().await {
                    parts.apply(&model);
                }
            });
            gtk::main();
        })?;

        ready_rx.recv()??;

        Ok(Self(updates))
    }

    pub fn update(&self, model: &TrayModel) {
        let _ = self.0.send(model.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_bar_template_decodes_to_a_black_alpha_mask_without_gtk() {
        let (rgba, width, height) = decode_rgba(TEMPLATE_PNG).unwrap();

        assert_eq!((width, height), (36, 36));
        assert_eq!(rgba.len(), 36 * 36 * 4);
        assert!(rgba.chunks(4).any(|pixel| pixel[3] > 0), "the mark is drawn");
        assert!(
            rgba.chunks(4).all(|pixel| pixel[3] == 0 || pixel[..3] == [0, 0, 0]),
            "black on transparent"
        );
        assert!(Icon::from_rgba(rgba, width, height).is_ok());
        assert!(decode_rgba(b"not a png").is_err());
    }
}

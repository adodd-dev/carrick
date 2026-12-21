#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod device;
mod selection;
#[cfg(test)]
mod tests;
mod view;

use gpui_kit::{prelude::*, *};
use std::path::PathBuf;

use component::input::{InputEvent, InputState};
use device::Device;
use selection::Selection;

fn main() {
    gpui_kit::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            gpui_kit::init(cx);
            // Only the wordmark uses this face. The system font remains the fallback.
            let _ = cx
                .text_system()
                .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
                    "../assets/geist-pixel-square.ttf"
                ))]);
            let bounds = Bounds::centered(None, size(px(780.), px(550.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(480.), px(360.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Skiet".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            let opening = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| {
                    let mut desktop = Desktop::new(window, cx);
                    desktop.load_device(window, cx);
                    desktop
                })
            });
            cx.spawn(async move |cx| {
                if let Err(error) = opening.await {
                    // A native dialog can dispatch more events. Leave the app free to handle them.
                    report_startup_error(&format!("Could not open the Skiet window.\n\n{error}"));
                    cx.update(|cx| cx.quit());
                } else {
                    cx.update(|cx| cx.activate(true));
                }
            })
            .detach();
        });
}

#[cfg(windows)]
fn report_startup_error(message: &str) {
    use windows::{
        Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW},
        core::{HSTRING, w},
    };

    // There is no console or GPUI window to display the error.
    // SAFETY: both strings are null-terminated and live until the dialog closes.
    let text = HSTRING::from(message);
    unsafe {
        MessageBoxW(None, &text, w!("Skiet"), MB_OK | MB_ICONERROR);
    }
}

#[cfg(not(windows))]
fn report_startup_error(message: &str) {
    eprintln!("{message}");
}

enum Page {
    Loading,
    Problem(device::Error),
    Setup(Device),
    Files(Option<Device>),
}

struct Desktop {
    page: Page,
    name: Entity<InputState>,
    saving: bool,
    save_error: Option<device::Error>,
    selection: Selection,
    queued: Vec<PathBuf>,
    checking: bool,
    picking: bool,
    picker_error: bool,
    dark: Option<bool>,
    skipped: bool,
    cursor: usize,
    scroll: UniformListScrollHandle,
    list_focus: FocusHandle,
    choose_focus: FocusHandle,
}

impl Desktop {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let choose_focus = cx.focus_handle().tab_stop(true);
        window.focus(&choose_focus, cx);
        cx.observe_window_appearance(window, |this, window, cx| {
            if this.dark.is_none() {
                component::Theme::sync_system_appearance(Some(window), cx);
                cx.notify();
            }
        })
        .detach();
        let name = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe_in(
            &name,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => this.save_device(window, cx),
                InputEvent::Focus | InputEvent::Blur => cx.notify(),
                InputEvent::Change if this.save_error == Some(device::Error::Name) => {
                    this.save_error = None;
                    cx.notify();
                }
                _ => {}
            },
        )
        .detach();
        Self {
            page: Page::Files(None),
            name,
            saving: false,
            save_error: None,
            selection: Selection::default(),
            queued: Vec::new(),
            checking: false,
            picking: false,
            picker_error: false,
            dark: None,
            skipped: false,
            cursor: 0,
            scroll: UniformListScrollHandle::new(),
            list_focus: cx.focus_handle().tab_stop(true),
            choose_focus,
        }
    }

    fn choose(&mut self, cx: &mut Context<Self>) {
        if self.picking {
            return;
        }
        self.picking = true;
        self.picker_error = false;
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let answer = prompt.await;
            let _ = this.update(cx, |this, cx| {
                this.picking = false;
                match answer {
                    Ok(Ok(Some(paths))) => this.enqueue(paths, cx),
                    Ok(Ok(None)) => {}
                    _ => this.picker_error = true,
                }
                cx.notify();
            });
        })
        .detach();
    }

    // One batch at a time keeps drops in order, even on a slow drive.
    fn enqueue(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        self.picker_error = false;
        if self.checking {
            self.queued.extend(paths);
            return;
        }
        self.selection.skipped.clear();
        if self.skipped {
            self.show_list(false);
        }
        self.checking = true;
        cx.notify();
        self.check_batch(paths, cx);
    }

    fn check_batch(&self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let task = cx.background_spawn(async move { selection::inspect(paths) });
        cx.spawn(async move |this, cx| {
            let files = task.await;
            let _ = this.update(cx, |this, cx| {
                this.selection.add(files);
                if this.queued.is_empty() {
                    this.checking = false;
                    if this.selection.files.is_empty() {
                        this.show_list(true);
                    }
                } else {
                    let queued = std::mem::take(&mut this.queued);
                    this.check_batch(queued, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn show_list(&mut self, skipped: bool) {
        self.skipped = skipped;
        self.cursor = 0;
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
    }

    fn count(&self) -> usize {
        if self.skipped {
            self.selection.skipped.len()
        } else {
            self.selection.files.len()
        }
    }

    fn remove(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selection.remove(index);
        self.cursor = index.min(self.count().saturating_sub(1));
        if self.count() == 0 {
            window.focus(&self.choose_focus, cx);
        } else {
            window.focus(&self.list_focus, cx);
            self.scroll
                .scroll_to_item(self.cursor, ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    fn navigate(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let last = self.count().saturating_sub(1);
        match event.keystroke.key.as_str() {
            "up" => self.cursor = self.cursor.saturating_sub(1),
            "down" => self.cursor = (self.cursor + 1).min(last),
            "home" => self.cursor = 0,
            "end" => self.cursor = last,
            "delete" | "backspace" if !self.skipped && self.cursor < self.count() => {
                self.remove(self.cursor, window, cx);
                return;
            }
            _ => return,
        }
        self.scroll
            .scroll_to_item(self.cursor, ScrollStrategy::Nearest);
        cx.notify();
    }
}

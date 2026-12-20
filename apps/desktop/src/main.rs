#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod selection;
#[cfg(test)]
mod tests;
mod view;

use gpui_kit::{prelude::*, *};
use std::path::PathBuf;

use selection::Selection;

fn main() {
    gpui_kit::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            gpui_kit::init(cx);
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
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Desktop::new(window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

struct Desktop {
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
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        Self {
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
        self.checking = true;
        cx.notify();
        let task = cx.background_spawn(async move { selection::inspect(paths) });
        cx.spawn(async move |this, cx| {
            let files = task.await;
            let _ = this.update(cx, |this, cx| {
                this.checking = false;
                this.selection.add(files);
                this.show_list(this.selection.files.is_empty());
                let queued = std::mem::take(&mut this.queued);
                this.enqueue(queued, cx);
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

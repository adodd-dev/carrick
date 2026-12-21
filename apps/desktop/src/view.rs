use gpui_kit::{
    component::{Theme, ThemeMode, button::*, scroll::ScrollableElement as _, tooltip::Tooltip},
    prelude::*,
    *,
};

use crate::{Desktop, Page, selection::size_label};

mod setup;

#[derive(Clone, Copy)]
struct Palette {
    paper: Hsla,
    ink: Hsla,
    muted: Hsla,
    line: Hsla,
    subtle: Hsla,
}

impl Palette {
    fn new(dark: bool) -> Self {
        let tone = |light, night| Hsla::from(rgb(if dark { night } else { light }));
        Self {
            paper: tone(0xffffff, 0x1b1b1b),
            ink: tone(0x191919, 0xfafafa),
            muted: tone(0x525252, 0xcccccc),
            line: tone(0xe4e4e4, 0x393939),
            subtle: tone(0xf6f6f6, 0x272727),
        }
    }
}

// Same three folds as the website mark, in its original 32-unit grid.
fn logo() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let origin = bounds.origin;
            let unit = bounds.size.width / 32.;
            let at = |x: f32, y: f32| origin + point(unit * x, unit * y);
            for (color, left, top, bottom_left, bottom) in [
                (0x3fdcf2, 11., 2., 1., 12.),
                (0x6d56ff, 1., 12., 11., 20.),
                (0xff693f, 11., 20., 1., 30.),
            ] {
                let mut path = PathBuilder::fill();
                path.move_to(at(left, top));
                path.line_to(at(left + 20., top));
                path.line_to(at(bottom_left + 20., bottom));
                path.line_to(at(bottom_left, bottom));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(color));
                }
            }
        },
    )
    .size(px(26.))
}

fn heading(text: &'static str) -> impl IntoElement {
    div()
        .id("title")
        .test_support()
        .role(Role::Heading)
        .aria_level(1)
        .aria_label(text)
        .text_size(px(27.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

impl Desktop {
    fn primary(
        id: &'static str,
        label: &'static str,
        colors: Palette,
        cx: &Context<Self>,
    ) -> Button {
        let style = ButtonCustomVariant::new(cx)
            .color(colors.ink)
            .foreground(colors.paper)
            .hover(colors.muted)
            .active(colors.ink)
            .shadow(false);
        Button::new(id)
            .label(label)
            .custom(style)
            .bg(colors.ink)
            .h(px(38.))
            .px_4()
            .tab_stop(true)
    }

    fn choose_button(&self, colors: Palette, cx: &Context<Self>) -> Button {
        let label = if self.selection.files.is_empty() {
            "Choose files"
        } else {
            "Add files"
        };
        Self::primary("choose", label, colors, cx)
            .track_focus(&self.choose_focus)
            .on_click(cx.listener(|this, _, _, cx| this.choose(cx)))
    }

    fn row(
        &self,
        index: usize,
        colors: Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let (path, detail) = if self.skipped {
            let (path, reason) = &self.selection.skipped[index];
            (path, reason.to_string())
        } else {
            let file = &self.selection.files[index];
            (&file.path, size_label(file.bytes.into()))
        };
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        let parent = path
            .parent()
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        let focused = self.list_focus.is_focused(window) && self.cursor == index;
        let label = format!("{name}, {detail}, {parent}");
        let location = path.display().to_string();
        div()
            .id(("file", index))
            .role(Role::ListBoxOption)
            .aria_label(label)
            .tooltip(move |window, cx| Tooltip::new(location.clone()).build(window, cx))
            .aria_position_in_set(index + 1)
            .aria_size_of_set(self.count())
            .aria_selected(focused)
            .flex()
            .items_center()
            .gap_3()
            .h(px(68.))
            .w_full()
            .px_3()
            .border_b_1()
            .border_color(colors.line)
            .hover(move |style| style.bg(colors.subtle))
            .when(focused, |row| {
                row.bg(colors.subtle)
                    .border_l_2()
                    .border_color(colors.ink)
                    .aria_active_descendant()
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.cursor = index;
                    window.focus(&this.list_focus, cx);
                    cx.notify();
                }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_color(colors.muted)
                            .text_size(px(13.))
                            .child(parent),
                    ),
            )
            .child(div().flex_shrink_0().text_color(colors.muted).child(detail))
            .when(!self.skipped, |row| {
                row.child(
                    Button::new(SharedString::from(format!("remove-{index}")))
                        .ghost()
                        .label("Remove")
                        .accessibility_label(format!("Remove {name} from the list"))
                        .tab_stop(false)
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.remove(index, window, cx)),
                        ),
                )
            })
    }

    fn list(&self, colors: Palette, cx: &Context<Self>) -> impl IntoElement {
        let title = if self.skipped {
            "Skipped files"
        } else {
            "Selected files"
        };
        div().flex().flex_col().flex_1().min_h_0().gap_4().px_6().pt_5()
            .child(div().flex().items_center().justify_between()
                .child(heading(title)).child(self.choose_button(colors, cx)))
            .child(div().id("files").flex_1().min_h_0().border_t_1().border_color(colors.line)
                .track_focus(&self.list_focus).role(Role::ListBox).aria_label(title)
                .aria_description(if self.skipped {
                    "Use the arrow keys to review why files were skipped."
                } else {
                    "Use the arrow keys to review files. Delete removes a selected file from the list."
                })
                .on_key_down(cx.listener(Self::navigate))
                .child(uniform_list("rows", self.count(), cx.processor(move |this, range: std::ops::Range<usize>, window, cx| {
                    range.map(|i| this.row(i, colors, window, cx).into_any_element()).collect::<Vec<_>>()
                })).size_full().track_scroll(&self.scroll))
                .vertical_scrollbar(&self.scroll))
    }

    fn footer(&self, colors: Palette, cx: &Context<Self>) -> impl IntoElement {
        let count = self.selection.files.len();
        let summary = match count {
            0 => "No files selected".to_owned(),
            1 => format!("1 file, {}", size_label(self.selection.total())),
            _ => format!("{count} files, {}", size_label(self.selection.total())),
        };
        let skipped = self.selection.skipped.len();
        let action = if self.skipped {
            "Back to selection".to_string()
        } else {
            format!("Review {skipped} skipped")
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(56.))
            .flex_shrink_0()
            .px_6()
            .bg(colors.subtle)
            .border_t_1()
            .border_color(colors.line)
            .child(
                div()
                    .id("summary")
                    .role(Role::Status)
                    .test_support()
                    .aria_label(summary.clone())
                    .font_weight(FontWeight::MEDIUM)
                    .child(summary),
            )
            .when(skipped > 0, |bar| {
                bar.child(
                    Button::new("skipped")
                        .ghost()
                        .label(action)
                        .tab_stop(true)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_list(!this.skipped);
                            window.focus(
                                if this.count() == 0 {
                                    &this.choose_focus
                                } else {
                                    &this.list_focus
                                },
                                cx,
                            );
                            cx.notify();
                        })),
                )
            })
    }
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let system_dark = ThemeMode::from(window.appearance()).is_dark();
        let dark = self.dark.unwrap_or(system_dark);
        let colors = Palette::new(dark);
        let mode = if dark { "Light mode" } else { "Dark mode" };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(60.))
            .flex_shrink_0()
            .border_b_1()
            .border_color(colors.line)
            .px_6()
            .child(
                div().flex().items_center().gap_2().child(logo()).child(
                    div()
                        .text_size(px(21.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Skiet"),
                ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when_some(self.device_button(cx), |row, button| row.child(button))
                    .child(
                        Button::new("theme")
                            .ghost()
                            .label(mode)
                            .tab_stop(true)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dark = (dark == system_dark).then_some(!dark);
                                let mode = if dark {
                                    ThemeMode::Light
                                } else {
                                    ThemeMode::Dark
                                };
                                Theme::change(mode, Some(window), cx);
                                cx.notify();
                            })),
                    ),
            );
        let root = div()
            .id("desktop")
            .flex()
            .flex_col()
            .size_full()
            .bg(colors.paper)
            .text_color(colors.ink)
            .text_size(px(15.))
            .child(header);
        if !matches!(self.page, Page::Files(_)) {
            return root.child(self.setup(colors, window, cx));
        }
        let content = if self.count() == 0 {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_4()
                .child(heading("Drop files here"))
                .child(
                    div()
                        .text_color(colors.muted)
                        .child("Check names and sizes. Files stay on this computer."),
                )
                .child(self.choose_button(colors, cx))
                .into_any_element()
        } else {
            self.list(colors, cx).into_any_element()
        };
        let notice = if self.picker_error {
            Some("Could not open the file picker. Drop files here instead.")
        } else if self.checking {
            Some("Checking file sizes…")
        } else {
            None
        };

        root.on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
            if ev.keystroke.key == "o" && ev.keystroke.modifiers.secondary(cx) {
                this.choose(cx);
            }
        }))
        .drag_over::<ExternalPaths>(move |s, _, _, _| {
            s.bg(colors.subtle).border_2().border_color(colors.ink)
        })
        .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
            this.enqueue(paths.paths().to_vec(), cx)
        }))
        .child(content)
        .when_some(notice, |el, message| {
            el.child(
                div()
                    .id("notice")
                    .role(Role::Status)
                    .aria_label(message)
                    .px_6()
                    .py_2()
                    .text_color(colors.muted)
                    .child(message),
            )
        })
        .child(self.footer(colors, cx))
    }
}

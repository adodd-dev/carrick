use gpui_kit::{
    base::Disableable,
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
            paper: tone(0xffffff, 0x171b23),
            ink: tone(0x141820, 0xf5f7fa),
            muted: tone(0x465161, 0xc1c9d5),
            line: tone(0xdfe3e9, 0x343c4a),
            subtle: tone(0xf5f6f8, 0x202631),
        }
    }
}

fn header_button(id: &'static str, label: &'static str, cx: &Context<Desktop>) -> Button {
    let foreground = Hsla::from(rgb(0xe2e7ef));
    let style = ButtonCustomVariant::new(cx)
        .color(rgb(0x131720).into())
        .foreground(foreground)
        .hover(rgb(0x303847).into())
        .hover_foreground(rgb(0xffffff).into())
        .active(rgb(0x3d4757).into())
        .shadow(false);
    Button::new(id)
        .label(label)
        .custom(style)
        .text_color(foreground)
        .rounded(px(7.))
        .tab_stop(true)
}

fn current_section(title: &'static str) -> impl IntoElement {
    div()
        .id("section")
        .role(Role::Label)
        .aria_value(format!("{title}, current section"))
        .flex()
        .items_center()
        .px_3()
        .h(px(32.))
        .rounded(px(7.))
        .bg(rgb(0x303847))
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .child(title)
}

fn file_icon(color: Hsla, side: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let unit = bounds.size.width / 24.;
            let at = |x: f32, y: f32| bounds.origin + point(unit * x, unit * y);
            let mut path = PathBuilder::stroke(px(1.5));
            path.move_to(at(5., 2.));
            path.line_to(at(14., 2.));
            path.line_to(at(19., 7.));
            path.line_to(at(19., 22.));
            path.line_to(at(5., 22.));
            path.close();
            path.move_to(at(14., 2.));
            path.line_to(at(14., 7.));
            path.line_to(at(19., 7.));
            path.move_to(at(8., 12.));
            path.line_to(at(16., 12.));
            path.move_to(at(8., 16.));
            path.line_to(at(13., 16.));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(side))
    .flex_shrink_0()
}

fn heading(text: &'static str) -> impl IntoElement {
    div()
        .id("title")
        .test_support()
        .role(Role::Heading)
        .aria_level(1)
        .aria_label(text)
        .text_size(px(29.))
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
            .rounded(px(8.))
            .h(px(40.))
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
            .tooltip(if cfg!(target_os = "macos") {
                "Choose files (Cmd+O)"
            } else {
                "Choose files (Ctrl+O)"
            })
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
            .h(if window.viewport_size().height < px(420.) {
                px(51.)
            } else {
                px(60.)
            })
            .w_full()
            .px_2()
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
            .child(file_icon(colors.muted, 21.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .truncate()
                            .text_ellipsis_middle()
                            .font_weight(FontWeight::MEDIUM)
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_ellipsis_start()
                            .text_color(colors.muted)
                            .text_size(px(13.))
                            .child(parent),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(14.))
                    .text_color(colors.muted)
                    .child(detail),
            )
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
            .when(skipped == 0, |bar| {
                if let Page::Files(Some(device)) = &self.page {
                    let name = device.display_name();
                    bar.child(
                        div()
                            .id("local-name")
                            .role(Role::Label)
                            .aria_value(format!("This computer: {name}"))
                            .test_support()
                            .ml_4()
                            .min_w_0()
                            .truncate()
                            .text_size(px(14.))
                            .text_color(colors.muted)
                            .child(name),
                    )
                } else {
                    bar
                }
            })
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
        let mut header = div()
            .flex()
            .items_center()
            .gap_5()
            .h(px(60.))
            .flex_shrink_0()
            .px_6()
            .bg(rgb(0x131720))
            .text_color(rgb(0xf5f7fa))
            .child(
                div()
                    .id("wordmark")
                    .role(Role::Label)
                    .aria_value("Skiet")
                    .test_support()
                    .font_family("Geist Pixel Square")
                    .text_size(px(26.))
                    .child("Skiet"),
            );

        let nav = div().flex().gap_2().items_center();
        match &self.page {
            Page::Files(device) => {
                let label = if device.is_some() {
                    "This computer"
                } else {
                    "Retry setup"
                };
                let settings = header_button("device", label, cx).on_click(cx.listener(
                    |this, _, window, cx| match &this.page {
                        Page::Files(Some(device)) => this.edit_device(device.clone(), window, cx),
                        Page::Files(None) => this.load_device(window, cx),
                        _ => {}
                    },
                ));
                header = header.child(nav.child(current_section("Files")).child(settings));
            }
            Page::Setup(device) if device.name.is_some() => {
                header = header.child(
                    nav.child(
                        header_button("back", "Files", cx)
                            .disabled(self.saving)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.cancel_edit(window, cx)),
                            ),
                    )
                    .child(current_section("This computer")),
                );
            }
            _ => {}
        }
        let header = header
            .child(div().flex_1())
            .child(header_button("theme", mode, cx).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.dark = (dark == system_dark).then_some(!dark);
                    let mode = if dark {
                        ThemeMode::Light
                    } else {
                        ThemeMode::Dark
                    };
                    Theme::change(mode, Some(window), cx);
                    cx.notify();
                },
            )));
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
                .child(file_icon(colors.muted, 36.))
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

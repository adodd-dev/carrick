use super::{Desktop, Page, Palette, heading};
use crate::{
    Device,
    device::{self, Error},
};
use gpui_kit::{
    base::Disableable,
    component::{button::*, input::Input, scroll::ScrollableElement as _},
    prelude::*,
    *,
};

fn message(error: Error) -> &'static str {
    match error {
        Error::Busy => "Another Skiet window is updating this computer. Try again in a moment.",
        Error::Locked => {
            "Unlock your credential store and allow Skiet to access it, then try again."
        }
        Error::Key => {
            "The key is missing or different. Check your system credential store or restore the original key from a backup. Skiet has kept your profile."
        }
        Error::Profile => {
            "Skiet can’t read this profile. Check your app version or restore the device file from a backup."
        }
        Error::Disk => {
            "Check free space and write access to the Skiet data folder, then try again."
        }
        Error::Random => "Skiet couldn’t create a device key. Restart this computer and try again.",
        Error::Changed => "Another window changed this profile. Reload to use the saved name.",
        Error::Name => "Enter a name with 1 to 32 characters on one line.",
    }
}

impl Desktop {
    pub(crate) fn load_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Loading;
        cx.notify();
        let task = cx.background_spawn(async { device::load() });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = cx.update(|window, cx| {
                let _ = this.update(cx, |this, cx| match result {
                    Ok(device) if device.name.is_none() => this.edit_device(device, window, cx),
                    Ok(device) => this.show_files(Some(device), window, cx),
                    Err(error) => this.problem(error, window, cx),
                });
            });
        })
        .detach();
    }

    fn problem(&mut self, error: Error, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Problem(error);
        window.focus(&self.choose_focus, cx);
        cx.notify();
    }

    pub(crate) fn edit_device(
        &mut self,
        device: Device,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.name.update(cx, |input, cx| {
            input.set_value(device.display_name(), window, cx);
            input.focus(window, cx);
        });
        self.page = Page::Setup(device);
        self.save_error = None;
        cx.notify();
    }

    fn show_files(&mut self, device: Option<Device>, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Files(device);
        window.focus(&self.choose_focus, cx);
        cx.notify();
    }

    pub(crate) fn save_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Page::Setup(device) = &self.page else {
            return;
        };
        if self.saving {
            return;
        }
        self.saving = true;
        self.save_error = None;
        cx.notify();
        let device = device.clone();
        let name = self.name.read(cx).value();
        let task = cx.background_spawn(async move { device.save(&name) });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = cx.update(|window, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.saving = false;
                    match result {
                        Ok(device) => this.show_files(Some(device), window, cx),
                        Err(error @ (Error::Changed | Error::Profile | Error::Key)) => {
                            this.problem(error, window, cx)
                        }
                        Err(error) => {
                            this.save_error = Some(error);
                            this.name.update(cx, |input, cx| input.focus(window, cx));
                            cx.notify();
                        }
                    }
                });
            });
        })
        .detach();
    }

    pub(super) fn device_button(&self, cx: &Context<Self>) -> Option<Button> {
        let Page::Files(device) = &self.page else {
            return None;
        };
        let label = if device.is_some() {
            "This computer"
        } else {
            "Retry setup"
        };
        Some(
            Button::new("device")
                .ghost()
                .label(label)
                .tab_stop(true)
                .on_click(cx.listener(|this, _, window, cx| match &this.page {
                    Page::Files(Some(device)) => this.edit_device(device.clone(), window, cx),
                    Page::Files(None) => this.load_device(window, cx),
                    _ => {}
                })),
        )
    }

    pub(super) fn setup(
        &self,
        colors: Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let panel = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(384.))
            .gap_3()
            .py_4()
            .flex_shrink_0();
        let panel = match &self.page {
            Page::Loading => panel.child(
                div()
                    .id("opening")
                    .role(Role::Status)
                    .aria_label("Opening this computer")
                    .child("Opening this computer…"),
            ),
            Page::Problem(error) => panel
                .child(heading("Setup needs attention"))
                .child(alert(*error))
                .when(matches!(error, Error::Profile | Error::Key), |panel| {
                    panel.child(
                        div().flex().child(
                            Button::new("folder")
                                .ghost()
                                .label("Show data folder")
                                .tab_stop(true)
                                .on_click(|_, _, cx| {
                                    if let Some(dir) = device::data_folder() {
                                        cx.reveal_path(&dir);
                                    }
                                }),
                        ),
                    )
                })
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(
                            Self::primary(
                                "retry",
                                if *error == Error::Changed {
                                    "Reload"
                                } else {
                                    "Try again"
                                },
                                colors,
                                cx,
                            )
                            .track_focus(&self.choose_focus)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.load_device(window, cx)),
                            ),
                        )
                        .child(
                            Button::new("local")
                                .ghost()
                                .label("Review files only")
                                .tab_stop(true)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.show_files(None, window, cx)
                                })),
                        ),
                ),
            Page::Setup(device) => {
                let first = device.name.is_none();
                let caption = if first {
                    "Welcome to Skiet"
                } else {
                    "This computer"
                };
                let action = if self.saving {
                    "Saving…"
                } else if first {
                    "Continue"
                } else {
                    "Save"
                };
                let fingerprint = device.fingerprint();
                let focus = self.name.read(cx).focus_handle(cx).is_focused(window);
                panel
                    .child(heading(caption))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().font_weight(FontWeight::MEDIUM).child("Computer name"))
                            .child(
                                Input::new(&self.name)
                                    .id("name")
                                    .aria_label("Computer name, up to 32 characters")
                                    .h(px(38.))
                                    .disabled(self.saving)
                                    .focus_bordered(false)
                                    .when(focus, |input| input.border_2())
                                    .border_color(if focus { colors.ink } else { colors.muted }),
                            )
                            .child(div().text_size(px(13.)).map(|hint| {
                                if self.save_error == Some(Error::Name) {
                                    hint.child(alert(Error::Name))
                                } else {
                                    hint.text_color(colors.muted)
                                        .child("Other people will see this name on your network.")
                                }
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_color(colors.muted)
                                    .text_size(px(13.))
                                    .child("Device fingerprint"),
                            )
                            .child(
                                div()
                                    .id("fingerprint")
                                    .test_support()
                                    .role(Role::Label)
                                    .aria_value(format!("Device fingerprint {fingerprint}"))
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(fingerprint),
                            ),
                    )
                    .when_some(
                        self.save_error.filter(|e| *e != Error::Name),
                        |panel, error| panel.child(alert(error)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Self::primary("save", action, colors, cx)
                                    .disabled(self.saving)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.save_device(window, cx)
                                    })),
                            )
                            .when(!first, |row| {
                                row.child(
                                    Button::new("cancel")
                                        .ghost()
                                        .label("Cancel")
                                        .tab_stop(true)
                                        .disabled(self.saving)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.cancel_edit(window, cx)
                                        })),
                                )
                            }),
                    )
            }
            Page::Files(_) => unreachable!(),
        };
        div()
            .id("setup")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h_full()
                    .px_6()
                    .child(panel),
            )
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                if ev.keystroke.key == "escape" {
                    this.cancel_edit(window, cx);
                }
            }))
    }

    fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Page::Setup(device) = &self.page
            && device.name.is_some()
            && !self.saving
        {
            self.show_files(Some(device.clone()), window, cx);
        }
    }
}

fn alert(error: Error) -> impl IntoElement {
    div()
        .id("problem")
        .test_support()
        .role(Role::Alert)
        .aria_label(message(error))
        .child(message(error))
}

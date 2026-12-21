use crate::Desktop;
use gpui_kit::{AppContext as _, TestAppContext, base::Root, px, size, test::TestWindowExt};

#[gpui_kit::test]
fn choosing_and_removing_a_file_leaves_the_original_alone(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("report.txt");
    std::fs::write(&file, b"notes").unwrap();

    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(640.), px(480.)), |window, cx| {
        let view = cx.new(|cx| Desktop::new(window, cx));
        Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("choose", cx);
    })
    .unwrap();
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|opts| {
        assert!(opts.files && opts.multiple && !opts.directories);
        Some(vec![file.clone()])
    });
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("summary").label(), Some("1 file, 5 B"));
        window.click("remove-0", cx);
        assert_eq!(window.find("summary").label(), Some("No files selected"));
    })
    .unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"notes");
}

#[gpui_kit::test]
fn keyboard_review_and_cancel_preserve_the_other_files(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("one");
    let second = dir.path().join("two");
    std::fs::write(&first, b"1").unwrap();
    std::fs::write(&second, b"22").unwrap();

    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(480.), px(360.)), |window, cx| {
        let view = cx.new(|cx| Desktop::new(window, cx));
        Root::new(view, window, cx)
    });
    let shortcut = if cx.update(|cx| cx.platform_info().is_mac()) {
        "cmd-o"
    } else {
        "ctrl-o"
    };
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.press(shortcut, cx);
    })
    .unwrap();
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| Some(vec![first, second.clone()]));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("summary").label(), Some("2 files, 3 B"));
        window.press("tab", cx);
        window.press("down", cx);
        window.press(shortcut, cx);
    })
    .unwrap();
    cx.simulate_path_prompt_response(|_| Some(vec![second.clone()]));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.press("delete", cx);
        assert_eq!(window.find("summary").label(), Some("1 file, 1 B"));
        window.press(shortcut, cx);
    })
    .unwrap();
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("summary").label(), Some("1 file, 1 B"));
    })
    .unwrap();
    assert_eq!(std::fs::read(second).unwrap(), b"22");
}

#[gpui_kit::test]
fn a_mixed_drop_separates_skipped_paths_from_the_total(cx: &mut TestAppContext) {
    use gpui_kit::{ExternalPaths, FileDropEvent, InputEvent as _, point};
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("report.txt");
    std::fs::write(&file, b"notes").unwrap();
    let paths = ExternalPaths(
        [file.clone(), file, dir.path().into()]
            .into_iter()
            .collect(),
    );
    let position = point(px(205.), px(140.));

    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(640.), px(480.)), |window, cx| {
        let view = cx.new(|cx| Desktop::new(window, cx));
        Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        for event in [
            FileDropEvent::Entered { position, paths },
            FileDropEvent::Submit { position },
            FileDropEvent::Ended,
        ] {
            window.dispatch_event(event.to_platform_input(), cx);
        }
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("summary").label(), Some("1 file, 5 B"));
        assert_eq!(window.find("skipped").label(), Some("Review 2 skipped"));
        window.click("skipped", cx);
        assert_eq!(window.find("skipped").label(), Some("Back to selection"));
        window.click("skipped", cx);
        assert_eq!(window.find("summary").label(), Some("1 file, 5 B"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn first_launch_and_rename_keep_the_fingerprint_and_selected_files(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let device = crate::device::test_device(dir.path());
    let label = format!("Device fingerprint {}", device.fingerprint());
    let copy = device.clone();
    let select_all = if cx.update(|cx| cx.platform_info().is_mac()) {
        "cmd-a"
    } else {
        "ctrl-a"
    };
    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(480.), px(360.)), |window, cx| {
        let view = cx.new(|cx| {
            let mut desktop = Desktop::new(window, cx);
            desktop.edit_device(copy, window, cx);
            desktop
        });
        Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("wordmark").value(), Some("Skiet"));
        assert_eq!(window.find("title").label(), Some("Set up this computer"));
        assert_eq!(window.find("fingerprint").value(), Some(label.as_str()));
        window.press(select_all, cx);
        window.press("backspace", cx);
        window.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find("problem").label(),
            Some("Enter a name with 1 to 32 characters on one line.")
        );
        window.input("Office", cx);
        window.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window.find("local-name").value(),
            Some("This computer: Office")
        );
        window.click("choose", cx);
    })
    .unwrap();
    let file = dir.path().join("notes.txt");
    std::fs::write(&file, b"notes").unwrap();
    cx.simulate_path_prompt_response(|_| Some(vec![file]));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("device", cx);
        assert_eq!(window.find("title").label(), Some("This computer"));
        assert_eq!(window.find("fingerprint").value(), Some(label.as_str()));
        window.press(select_all, cx);
        window.input("Discard", cx);
        window.click("cancel", cx);
        assert_eq!(device.reopen().name.as_deref(), Some("Office"));
        window.click("device", cx);
        window.click("back", cx);
        assert_eq!(window.find("summary").label(), Some("1 file, 5 B"));
        window.click("device", cx);
        window.press(select_all, cx);
        window.input("Desk", cx);
        window.click("save", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("summary").label(), Some("1 file, 5 B"));
        assert_eq!(
            window.find("local-name").value(),
            Some("This computer: Desk")
        );
        window.click("device", cx);
        assert_eq!(window.find("fingerprint").value(), Some(label.as_str()));
    })
    .unwrap();
    assert_eq!(device.reopen().name.as_deref(), Some("Desk"));
}

#[gpui_kit::test]
fn locked_credentials_still_allow_local_file_review(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(480.), px(360.)), |window, cx| {
        let view = cx.new(|cx| {
            let mut desktop = Desktop::new(window, cx);
            desktop.page = crate::Page::Problem(crate::device::Error::Locked);
            desktop
        });
        Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("retry").label(), Some("Try again"));
        window.click("local", cx);
        assert_eq!(window.find("device").label(), Some("Retry setup"));
        window.click("choose", cx);
    })
    .unwrap();
    assert!(cx.did_prompt_for_paths());
}

#[gpui_kit::test]
fn concurrent_setup_can_reload_without_restarting(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let device = crate::device::test_device(dir.path());
    device.save("From the other window").unwrap();
    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(480.), px(360.)), |window, cx| {
        let view = cx.new(|cx| {
            let mut desktop = Desktop::new(window, cx);
            desktop.edit_device(device, window, cx);
            desktop
        });
        Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("save", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("retry").label(), Some("Reload"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn saving_a_name_disables_both_ways_back_to_files(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let device = crate::device::test_device(dir.path())
        .save("Study PC")
        .unwrap();
    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(480.), px(360.)), |window, cx| {
        let view = cx.new(|cx| {
            let mut desktop = Desktop::new(window, cx);
            desktop.edit_device(device, window, cx);
            desktop.saving = true;
            desktop
        });
        Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("cancel").disabled(), Some(true));
        assert_eq!(window.find("back").disabled(), Some(true));
    })
    .unwrap();
}

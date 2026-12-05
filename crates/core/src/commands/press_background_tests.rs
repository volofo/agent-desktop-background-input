use super::{CommandContext, PressArgs, TwoInstancesAdapter, execute, with_active};
use crate::AdapterError;

fn background_press_args(window_id: Option<&str>) -> PressArgs {
    PressArgs {
        combo: "cmd+k".into(),
        app: Some("Electron".into()),
        window_id: window_id.map(str::to_owned),
        background_keys: true,
        force: false,
    }
}

#[test]
fn background_keys_use_the_named_windows_process_without_reading_global_focus() {
    let adapter = with_active("w-41", 41);
    *adapter.active_read_error.lock().unwrap() =
        Some(AdapterError::internal("unexpected focus read"));

    let result = execute(
        background_press_args(Some("w-42")),
        &adapter,
        &CommandContext::default(),
    )
    .unwrap();

    assert_eq!(
        *adapter.background_process.lock().unwrap(),
        Some(crate::ProcessIdentity::new(42, "generation-42")),
    );
    assert_eq!(result["disposition"]["delivery"], "delivered_unverified");
    assert!(adapter.focused_window.lock().unwrap().is_none());
    assert!(adapter.pressed_pid.lock().unwrap().is_none());
    assert!(adapter.active_read_error.lock().unwrap().is_some());
}

#[test]
fn background_keys_require_a_window_and_refuse_headed_mode() {
    let adapter = TwoInstancesAdapter::default();
    let headless = CommandContext::default();
    let headed = CommandContext::default().with_headed(true);
    for (window, context, reason) in [
        (None, &headless, "requires --window-id"),
        (Some("w-42"), &headed, "focus-changing policy"),
    ] {
        let error = execute(background_press_args(window), &adapter, context).unwrap_err();
        assert_eq!(error.code(), "INVALID_ARGS");
        assert!(error.to_string().contains(reason), "{error}");
    }

    assert!(adapter.background_process.lock().unwrap().is_none());
    assert!(adapter.focused_window.lock().unwrap().is_none());
    assert!(adapter.pressed_pid.lock().unwrap().is_none());
}

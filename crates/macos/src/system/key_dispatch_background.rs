use agent_desktop_core::{
    ActionResult, AdapterError, Deadline, ErrorCode, KeyCombo, ProcessIdentity, WindowInfo,
};

use super::{pid_key_step, post_delivery_process_result};

/// Uses the application's own focused window, which macOS reports even when
/// another process holds the system keyboard focus.
pub(crate) fn press_for_background_window(
    window: &WindowInfo,
    process: ProcessIdentity,
    combo: &KeyCombo,
    deadline: Deadline,
) -> Result<ActionResult, AdapterError> {
    use crate::system::window::window_resolve::{
        ax_window_id_with_deadline, verified_window_number,
    };

    let identity = crate::system::process::process_identity::require_core(&process)?;
    let target = verified_window_number(window, deadline).map_err(AdapterError::unsent)?;
    crate::input::keyboard::synthesize_key_checked(
        combo,
        Some(identity.pid()),
        deadline,
        |deadline| {
            crate::system::process::process_identity::require_core(&process)?;
            let focused = crate::tree::surfaces::focused_surface_for_pid(identity.pid(), deadline)?;
            let focused_number = match focused {
                Some(element) => ax_window_id_with_deadline(&element, deadline)?,
                None => None,
            };
            if focused_number != Some(target) {
                return Err(AdapterError::new(
                    ErrorCode::ActionFailed,
                    "The named window does not hold focus within its process; no key was sent",
                )
                .with_details(serde_json::json!({
                    "check": "process_window_focus",
                    "window_id": window.id,
                })));
            }
            crate::system::process::process_identity::require_core(&process)?;
            Ok(())
        },
    )?;
    post_delivery_process_result(&process, pid_key_step()).map(|result| {
        result.with_details(serde_json::json!({
            "target_scope": "process",
            "window_id": window.id,
            "pid": process.pid,
        }))
    })
}

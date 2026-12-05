use agent_desktop_core::{AdapterError, ErrorCode};
use core_graphics::event::CGEventFlags;
use rustc_hash::FxHashMap;

use super::{key_plan::KeyStep, keyboard_layout::with_translator};

const UC_SHIFT_KEY_STATE: u32 = 2;

pub(super) fn plan(text: &str) -> Result<Vec<KeyStep>, AdapterError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    with_translator(|translate| plan_with(text, translate)).ok_or_else(|| {
        AdapterError::new(
            ErrorCode::ActionFailed,
            "Could not read the active keyboard layout",
        )
        .unsent()
    })?
}

fn plan_with(
    text: &str,
    translate: impl Fn(u16, u32) -> Option<char>,
) -> Result<Vec<KeyStep>, AdapterError> {
    let mut keys = FxHashMap::default();
    for (modifiers, flags) in [
        (0, CGEventFlags::empty()),
        (UC_SHIFT_KEY_STATE, CGEventFlags::CGEventFlagShift),
    ] {
        for key_code in 0..128 {
            if let Some(character) = translate(key_code, modifiers).filter(|c| !c.is_control()) {
                keys.entry(character).or_insert(KeyStep {
                    key_code,
                    down_flags: flags,
                    up_flags: flags,
                });
            }
        }
    }
    text.chars()
        .enumerate()
        .map(|(index, character)| {
            keys.get(&character).copied().ok_or_else(|| {
                AdapterError::new(
                    ErrorCode::InvalidArgs,
                    "Text requires a character the active layout cannot type with a single key or Shift",
                )
                .with_details(serde_json::json!({ "character_index": index }))
                .unsent()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_desktop_core::DeliverySemantics;

    fn sample_layout(code: u16, modifiers: u32) -> Option<char> {
        match (code, modifiers) {
            (11, 0) => Some('b'),
            (11, UC_SHIFT_KEY_STATE) => Some('B'),
            (18, 0) => Some('1'),
            (18, UC_SHIFT_KEY_STATE) => Some('!'),
            (36, 0) => Some('\r'),
            _ => None,
        }
    }

    #[test]
    fn layout_text_maps_each_character_to_a_physical_key() {
        let keys = plan_with("bB1!", sample_layout).unwrap();
        assert_eq!(
            keys.iter().map(|key| key.key_code).collect::<Vec<_>>(),
            [11, 11, 18, 18],
        );
        assert!(keys[0].down_flags.is_empty());
        assert_eq!(keys[1].down_flags, CGEventFlags::CGEventFlagShift);
        assert!(keys[2].down_flags.is_empty());
        assert_eq!(keys[3].down_flags, CGEventFlags::CGEventFlagShift);
    }

    #[test]
    fn unsupported_text_fails_before_emitting_any_keys() {
        for text in ["b🙂", "b\r"] {
            let error = plan_with(text, sample_layout).unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidArgs);
            assert_eq!(error.disposition, DeliverySemantics::not_delivered());
            assert_eq!(error.details.unwrap()["character_index"], 1);
        }
    }
}

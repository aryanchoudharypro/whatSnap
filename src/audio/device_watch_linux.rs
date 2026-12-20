//! Watching for default audio device changes. Windows registers an
//! IMMNotificationClient; no Linux equivalent is wired up yet, so this is
//! a no-op: a device switched mid-session is picked up the next time a
//! stream is (re)opened, which `audio::OutputSlot::ensure` already does
//! on a name mismatch and on its staleness timer.

use crate::ui::wake::UiCommandSender;

pub fn start(_ui_tx: UiCommandSender) {}

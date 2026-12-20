# whatSnap Linux port — saved plan (paused 2026-12-20)

Status: RESUMED AND COMPLETED 2026-12-20 by Muse (steps 1-2 verified locally: cargo check clean, cargo build green, Go tests pass, 230 Rust unit tests pass; step 3 release workflow on the fork; steps 4-6 as recorded in the commits and the fork release).
Branch: `linux-port`. Upstream: aryanchoudharypro/whatSnap @ c32d5a90.
Goal: general Linux port running on Fedora 45 and Debian 13. Then: add to
SerrebiOS DNF repo, install on the laptop, open PR upstream (fork first:
serrebidev/whatSnap — upstream is READ only).

## Design (settled)

- Build in `debian:13` container (glibc 2.41) so the binary also runs on
  Fedora 45. Dev command:
  `MSYS_NO_PATHCONV=1 wsl.exe -u root -e bash /mnt/c/Users/admin/.claude/jobs/14d42aef/tmp/dev.sh 'bash /w/check-tmp.sh'`
  (check-tmp.sh was a scratch file, deleted; recreate as a script that runs
  `cargo check --message-format=short 2>/cache/err.txt; echo EXIT:$?; wc -l /cache/err.txt; grep -E 'error(\[|:)' /cache/err.txt | head -80`)
  Image `whatsnap-dev`, volume `whatsnap-cache`, CARGO_TARGET_DIR=/cache/target.
- Keep native GTK controls for Orca/NVDA accessibility. Painting modules
  (owner-draw etc.) become no-ops on Linux; shared Windows calls go behind
  `platform::native` (HWND + beep). Linux twins live in `X_linux.rs` via
  `#[cfg_attr(not(target_os = "windows"), path = "X_linux.rs")]`.
- Backend on Linux: Unix socket in $XDG_RUNTIME_DIR instead of named pipe.
  `backend::pipe::server_address` now returns `String` on both OSes.
  Go backend already ported and committed in wip commit d6d5fab3.

## Done

- Go backend: platform_linux.go / platform_windows.go, DPAPI replaced,
  pipesec deleted, DSN test fix (`file::memory:?`, backend/status_extras_test.go,
  uncommitted). Backend builds and vets on Linux and Windows; one test failed
  on Windows only because of the upstream DSN bug that fix addresses.
- Rust first batches (port1/port2/port3 scripts, already run): module wiring,
  clipboard, credentials, paths (XDG), quit, message list (native ListBox/
  CheckListBox behind MessageList API + src/ui/gtk.rs accessible naming).
- New files written this session (all uncommitted, now in the wip commit):
  platform/native.rs, native_linux.rs, focus_linux.rs, toast_linux.rs
  (notify-send; no click/reply/clear yet), windows_hello_linux.rs (NotSetUp),
  backend/pipe_linux.rs (Unix socket, SO_PEERCRED server_pid, pipe tests),
  media/engine_linux.rs (STUB: open() errors, video playback gap),
  media/gstreamer.rs (empty stub), image_decode_linux.rs (image crate),
  gif_video_linux.rs (ffmpeg subprocess), video_thumbnail_linux.rs (ffmpeg),
  ui/gtk.rs already existed, gdi_linux.rs (pure pixel fns, face_installed=false),
  chat_rows_linux.rs (RowArt pure parts, install/refresh no-ops, OWNER_DRAW=0),
  owner_draw_linux.rs (no-op installs; round_picture + own_jid real),
  dialog_look_linux.rs (layout real, painting no-op),
  spell_check_linux.rs (all no-ops, is_enabled=false),
  type_ahead_linux.rs (real, uses set_selection),
  emoji_replace_linux.rs (real, uses TextCtrl get_selection/replace).
- Cargo.toml: `[target.'cfg(not(windows))'.dependencies] libc, image 0.25`.
- keys.rs: Linux `is_arrow_on_button` returns false.
- Last cargo check: 123 errors, all listed in /cache/err.txt in the
  whatsnap-cache docker volume (regenerate with the command above).

## Remaining, in order

1. cargo check clean. Modules still Windows-only (E0433 windows crate):
   - audio: devices (cpal names twin), device_watch (no-op start),
     file (rodio Decoder + symphonia features for non-Windows),
     system_audio (SystemMix pure, capture start = disabled),
     voice_recorder (cpal input -> StereoResampler copy + WavWriter;
     take_level real), audio/mod.rs:243 ComGuard cfg-gate.
   - calls: audio.rs is the big one. Keep the file and DSP; cfg-gate the
     WASAPI pieces (open_communications_stream, EventGuard, ComGuard,
     MicLevelController, disable_udp_connreset lines 66-96, WasapiOpen)
     and write cpal sessions with the same shapes:
     run_capture_session (cpal input callback -> channel -> session loop,
     dsp.process(&scratch, muted, socket_out, target_addr, None)),
     run_render_session (loop thread fills bounded channel drained by
     RenderDsp::process at line 1019, which takes &mut [f32] + frame_rx),
     run_echo_reference_session (Linux: feed what our own render plays,
     no system loopback). MicLevelController param is
     `mic: Option<&mut MicLevelController>` (line ~770) — on Linux make a
     stub type or cfg the parameter to Option<&mut ()>-style; simplest:
     define an empty MicLevelController on Linux whose adjust() no-ops only
     if CaptureDsp uses it — check CaptureDsp::process body first.
   - calls video: video_devices, video_send, video_receive, screen_capture,
     wgc_capture = Linux stubs (video calls off; state it in the PR).
     Callers' APIs: survey with survey.py in the old tmp dir, or
     `grep -rn 'video_devices::\|video_send::\|video_receive::\|screen_capture::' src`.
   - platform/tray.rs: cfg Win32 parts (restore_main_window GetAsyncKeyState
     -> wxdragon::utils::get_key_state; hide_main_window subclass,
     enable_keyboard_select, set_on_select, set_on_taskbar_created =
     Linux no-ops or wx TaskBarIcon handlers). Errors at tray.rs:60,135,148,151.
   - ui/theme.rs: match_theme/change_theme need non-Windows versions
     (callers in window.rs, dialogs/accounts.rs, backend/events/session.rs);
     watch_high_contrast no-op on Linux; system_prefers_dark/high_contrast
     already have fallbacks.
   - ui/window.rs lines ~22,128-136,375-410,597-654,886,1082,2883,3158,3406,6023;
     status_viewer.rs:828,960; conversations.rs:161; avatars.rs:136 COM;
     thumbnails.rs:109; ui_commands/misc.rs:211 last_input_tick;
     ui_commands/app_lock.rs:402 system_idle; media_player.rs:450
     focused_window (Linux: wx GetFocus via get_handle of focused widget or
     return null — check callers compare handles only).
   - Emoji twin: verify TextCtrl::replace and get_selection signatures in
     wxdragon 0.9.22 (cargo registry in /cache/cargo). Type-ahead twin:
     verify CheckListBox::set_selection signature.
   - build.rs: backend binary named `backend` on Linux (done in wip?);
     main.rs backend candidate paths must add `backend` and an installed
     path like /usr/lib/whatsnap.
2. cargo build (debug), run Go tests on Linux (`go test ./...` in container),
   Rust tests for the pure modules (pipe, type_ahead, emoji, image_decode).
3. Release build on GitHub runners (never local release builds): fork
   serrebidev/whatSnap, Linux workflow on debian:13 container, bundle deps
   (tools/linux/bundle-deps.sh pattern from BlindRSS/IPTV), smoke-test the
   binary in debian:13 and fedora:45 containers.
4. DNF repo (C:/Users/admin/git/SerrebiOS-Repo-DNF): add package per repo
   pattern (build.py + catalog.txt), push to main; server timer publishes;
   force with `systemctl start serrebios-dnf` on root@serrebiradio.com after
   deleting /var/lib/serrebios-dnf/last-attempt. Install on laptop
   (serrebi@192.168.1.91). No real WhatsApp login/linking without the owner.
5. PR to aryanchoudharypro/whatSnap from the fork. List Linux gaps honestly:
   video calls, screen/system-audio sharing, Windows Hello, inline-reply
   notifications, video playback (until GStreamer engine lands), spell check.
   Include the Go test DSN fix. PR body ends with the Claude Code robot line;
   commits end with Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>.

## Known traps

- PowerShell quoting eats inline python/bash heredocs; write script files
  and run them. Scratch from the old session: C:/Users/admin/.claude/jobs/14d42aef/tmp
  (port1.py, port2.py, port3.py all already ran — do not re-run, they assert
  exact strings and will fail on already-replaced text).
- `rtk` proxy is in front of git/sed/grep in the old session's shell; plain
  commands work too.
- wxdragon Clipboard::set_data takes &mut; FileDataObject is new()+add_file.

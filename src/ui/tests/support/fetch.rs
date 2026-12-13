//! Drives a browse-fetch `Task` and asserts what its reply does to the
//! player: unwrapping the `BrowseReply` stamp, feeding a `*Loaded` reply
//! back through `update`, and dropping a superseded one.

use super::*;

/// Unwraps the [`Message::BrowseReply`] stamp `fetch_into` puts on every
/// browse reply into the `*Loaded`/`*LoadFailed` message it carries. A test
/// inspecting a fetch's mapped message unwraps the stamp first.
pub(in crate::ui::tests) fn browse_reply(message: Message) -> Message {
    match message {
        Message::BrowseReply { reply, .. } => *reply,
        other => panic!("expected a browse reply, got {other:?}"),
    }
}

/// Drives the task a browse arm schedules, feeds the resulting `*Loaded`
/// message back through the update loop, and asserts the list lands in
/// the player's matching buffer in library order. The fetch tests
/// — artists, an artist's albums, an album's songs, the flat lists, the
/// playlists list, a playlist's songs, and a library search — all repeat this
/// drive-then-feed-then-assert flow; only the buffer, the id key, and the
/// expected ids differ, so they come in as parameters and the flow lives
/// here once.
///
/// The task's own output message is fed straight back, rather than a
/// reconstructed copy: the fetch tests pass no match-and-clone closure naming
/// their `*Loaded` variant plus that variant's constructor, and this helper
/// takes neither — the task's message serves as both.
/// Feeding the message unchanged also proves the arm's task yields the
/// `*Loaded` variant whose buffer is asserted — a wrong variant would leave
/// the expected buffer empty.
pub(in crate::ui::tests) async fn drive_fetch_and_assert_loaded<T, Buffer, Key>(
    player: &mut WinampPlayer,
    task: Task<Message>,
    what: &str,
    buffer: Buffer,
    key: Key,
    expected_ids: &[&str],
) where
    Buffer: Fn(&mut WinampPlayer) -> &mut Vec<T>,
    Key: Fn(&T) -> &str,
{
    let message = task_output(task, what).await;
    let _ = update(player, message);
    assert_ids(buffer(player).as_slice(), key, expected_ids);
}

/// Asserts the "a superseded browse reply is dropped" contract shared by
/// `a_slow_stale_browse_reply_does_not_overwrite_the_newer_list` and
/// `a_slow_stale_browse_failure_does_not_overwrite_the_newer_list_or_error`:
/// once `newer` has landed and stored its list, driving the earlier `stale`
/// reply — whether it carries a success or a failure — yields
/// `Message::Ignored`, leaves `expected_ids` in the albums buffer, and records
/// no error. The caller seeds the parent artists list and issues both album
/// fetches before calling, passing the later-issued task as `newer` and the
/// earlier one as `stale`.
pub(in crate::ui::tests) async fn assert_stale_album_reply_is_dropped(
    player: &mut WinampPlayer,
    newer: Task<Message>,
    stale: Task<Message>,
    expected_ids: &[&str],
) {
    let newer = task_output(newer, "newer album fetch").await;
    let _ = update(player, newer);
    assert_ids(
        &player.albums.items,
        |album| album.id.as_str(),
        expected_ids,
    );

    let stale = task_output(stale, "stale album fetch").await;
    assert!(matches!(stale, Message::Ignored));
    let _ = update(player, stale);
    assert_ids(
        &player.albums.items,
        |album| album.id.as_str(),
        expected_ids,
    );
    assert!(player.albums.error.is_none());
}

// Startup wiring: `boot` hands iced a fresh player plus a batched task that
// loads the artist list and resolves the window id, and `update`'s
// `LoadArtists` arm runs that fetch into the player's `artists` buffer. A
// regression that stopped boot from emitting the fetch — or pointed the arm at
// the wrong fetch — would open the app with an empty browse list, so the
// wiring is pinned end to end.

/// Drives a `boot` task's stream until its initial `LoadArtists` output has
/// landed and, when `expect_session_ready`, a `SessionReady` output after it,
/// then returns. `boot` batches the artists fetch with the session wait and the
/// main window's open task, whose runtime `Action::Window` this test runtime
/// does not service, so [`drive_task`]'s single-output drive cannot be used;
/// the wait is bounded by [`TASK_TIMEOUT`].
pub(in crate::ui::tests) async fn await_boot_artist_loads(
    task: Task<Message>,
    expect_session_ready: bool,
) {
    use futures::StreamExt;

    let mut stream = iced_runtime::task::into_stream(task).expect("boot must schedule work");
    let mut artist_loaded = false;
    let mut session_ready = !expect_session_ready;
    while !(artist_loaded && session_ready) {
        let action = await_or_timeout("boot", TASK_TIMEOUT, stream.next())
            .await
            .expect("boot task must yield the artists fetch");
        match action {
            iced_runtime::Action::Output(Message::LoadArtists) => artist_loaded = true,
            iced_runtime::Action::Output(Message::SessionReady) => session_ready = true,
            _ => {}
        }
    }
}

/// Feeds a `*Loaded` message built from `items` back through `update` and
/// asserts the list lands in `buffer` unchanged and that the matching
/// `loading` flag is cleared — a `*Loaded` reply reaches `BrowseList::store`,
/// which clears the flag
/// (see `views::browse::rows::text::browse_placeholder`), so the reply must
/// leave that list not-loading. Store-a-reply tests exercise the same
/// update-then-compare flow, differing only in the fixture, the `*Loaded`
/// message variant, the buffer it fills, and the loading flag it clears. The
/// message constructor, the buffer, and the flag reader come in as parameters
/// so the shared flow lives here once and each test only names its fixture and
/// target.
pub(in crate::ui::tests) fn assert_loaded_populates_list<T: Clone + PartialEq + std::fmt::Debug>(
    player: &mut WinampPlayer,
    items: Vec<T>,
    loaded: impl Fn(Vec<T>) -> Message,
    buffer: impl Fn(&mut WinampPlayer) -> &mut Vec<T>,
    loading: impl Fn(&WinampPlayer) -> bool,
) {
    let _ = update(player, loaded(items.clone()));
    assert_eq!(&*buffer(player), &items);
    assert!(!loading(player));
}

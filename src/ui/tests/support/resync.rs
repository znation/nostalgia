//! The mirrored-list copy-replacement contract the move, song-removal,
//! duplicate-removal, and failed-append tests share.

use super::super::*;

/// What one mirrored list's replacement copy must carry: the list's name, the
/// song ids the replacement POST must hold in stored order, the remote id the
/// resync replaces, and the new remote id the stub's reply carries.
pub(in crate::ui::tests) struct MirroredReplacement<'a> {
    /// The saved list's name.
    pub name: &'a str,
    /// The song ids the replacement POST must carry, in stored order.
    pub ids: &'a [&'a str],
    /// The remote playlist id the resync replaces.
    pub old_id: &'a str,
    /// The new remote playlist id the stub's create reply carries.
    pub new_id: &'a str,
}

/// Drives a mirrored list's copy-replacement trigger and asserts the whole
/// create-then-delete resync contract in one place.
///
/// A move, a song removal, a duplicates removal, and a failed append each
/// schedule a task whose reply is `Message::SavedListCopyResynced`; feeding
/// that reply back through `update` records the new remote id and schedules
/// the old copy's removal, whose cleanup task reports
/// `Message::SaveListOldCopyRemoved`. The four tests above drove that flow
/// with the same ~45-line block, so the block lives here once: the reply's
/// name, ids, old id, and new id, the new id recorded before the cleanup
/// runs, nothing deleted until the replacement exists, one POST to the
/// playlists endpoint naming the list and carrying `replacement.ids` in
/// order, and one DELETE of the old copy. `what` names the trigger task in
/// `task_output`'s timeout panic and in the resync-reply panic.
///
/// The caller keeps its own setup and its pre-trigger assertions (the
/// rewritten stored ids, the old id still standing until the reply lands).
/// The helper feeds the cleanup's `SaveListOldCopyRemoved` report back
/// through `update` itself — that arm takes no player, so the feed is the
/// success path's report sink and changes nothing the caller can observe.
pub(in crate::ui::tests) fn assert_mirrored_copy_replacement(
    player: &mut WinampPlayer,
    stub: &StubTransport,
    task: Task<Message>,
    what: &str,
    replacement: MirroredReplacement<'_>,
) {
    let reply = futures::executor::block_on(task_output(task, what));
    let Message::SavedListCopyResynced {
        name: resynced_name,
        ids,
        old_id,
        result,
    } = &reply
    else {
        panic!("the {what} task must map onto SavedListCopyResynced, got {reply:?}");
    };
    assert_eq!(resynced_name, replacement.name);
    assert_eq!(ids.as_slice(), replacement.ids);
    assert_eq!(old_id, replacement.old_id);
    assert_eq!(result.as_ref().map(String::as_str), Ok(replacement.new_id));

    let cleanup = update(player, reply);

    assert_eq!(
        player
            .saved_playlist_remotes
            .get(replacement.name)
            .map(String::as_str),
        Some(replacement.new_id),
        "the replacement id is recorded before its cleanup runs"
    );
    assert!(
        stub.deletes().is_empty(),
        "the old copy is removed only once the replacement exists and the cleanup runs"
    );

    let posts = stub.posts();
    assert_eq!(posts.len(), 1, "one create makes the replacement");
    assert_eq!(
        posts[0].0,
        "https://api.music.apple.com/v1/me/library/playlists"
    );
    let body: serde_json::Value = serde_json::from_str(&posts[0].1).unwrap();
    assert_eq!(body["attributes"]["name"], replacement.name);
    for (index, id) in replacement.ids.iter().enumerate() {
        assert_eq!(body["relationships"]["tracks"]["data"][index]["id"], *id);
    }

    let removed = futures::executor::block_on(task_output(cleanup, "old copy removal"));
    let Message::SaveListOldCopyRemoved {
        name: removed_name,
        old_id: removed_old_id,
        result: removed_result,
    } = &removed
    else {
        panic!("the cleanup task must map onto SaveListOldCopyRemoved, got {removed:?}");
    };
    assert_eq!(removed_name, replacement.name);
    assert_eq!(removed_old_id, replacement.old_id);
    removed_result
        .as_ref()
        .expect("the fake transport answers success");
    let _ = update(player, removed);

    let deletes = stub.deletes();
    assert_eq!(deletes.len(), 1, "the old copy is removed exactly once");
    assert_eq!(
        deletes[0].0,
        format!(
            "https://api.music.apple.com/v1/me/library/playlists/{}",
            replacement.old_id
        )
    );
}

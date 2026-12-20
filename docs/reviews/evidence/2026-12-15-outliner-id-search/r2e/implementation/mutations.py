"""Exact one-at-a-time Find mutations and their rejecting stock tests."""

WORD = "find_existing_word_is_replaced_once_across_redraws"
SINGLE = "find_single_click_drag_and_cancel_keep_native_editing"
COMPACT = "find_compact_reaches_heading_and_result_without_expanding_project"
MUTATIONS = {
    "idle": (
        "&& (pending.is_some() || pressed && !inventory.query.is_empty())",
        "&& (pending.is_some() || pressed && inventory.query.is_empty())",
        WORD,
    ),
    "later-key": (
        "let at = typing_at.or((pending.is_some() && pointer_unchanged).then_some(0));",
        "let at = typing_at;",
        WORD,
    ),
    "release": (
        """if let Some(pending) = pending {
            if finish_hold {
                captured.extend(pending);
            } else {
                inventory.replay_typing.extend(pending);
            }
        }""",
        """if let Some(pending) = pending {
            inventory.replay_typing.extend(pending);
        }""",
        WORD,
    ),
    "long-hold": (
        "&& could_click\n",
        "&& (could_click || pending.is_some())\n",
        SINGLE,
    ),
    "pinned-caption": (
        "let scroll_caption = ui.available_height() < caption_height + step + height;",
        "let scroll_caption = false;",
        COMPACT,
    ),
    "pinned-note": (
        "if ui.available_height() >= note_height + height {",
        "if note_height >= 0. {",
        COMPACT,
    ),
    "extra-extent": (
        "ui.expand_to_include_y(rows_top + row_count as f32 * step - gap);",
        "ui.set_min_height(rows_top - ui.min_rect().top() + row_count as f32 * step - gap);",
        COMPACT,
    ),
}


def mutate(source, name):
    before, after, _ = MUTATIONS[name]
    if source.count(before) != 1:
        raise ValueError(f"mutation anchor not unique: {name}")
    return source.replace(before, after)

# `polls.rs`

Discord polls: making one, as Discord's "Create a Poll" dialog does,
voting, and closing this account's poll before its time, once asked to
make sure. Who voted shows in the Reactions window; see `reactions`.

## `POLL_HOURS`

How long a new poll takes votes, in hours, as Discord's dialog offers:
from an hour to two weeks.

## `DEFAULT_DURATION`

A day, Discord's choice until another is made.

## `POLL_ANSWERS`

The most answers a poll has.

## `QUESTION_LIMIT`

The longest question and answer, in characters.

## `PollDraft`

A poll being made in the "Create a Poll" dialog, for the open Discord
conversation.

## `PollDraft::next`

The id the next answer added gets.

## `PollDraft::duration`

Its place in [`POLL_HOURS`].

## `PollDraft::posting`

On its way to Discord.

## `DraftAnswer`

An answer of a poll being made. Its id tells it from the others while
they come and go.

## `DraftAnswer::emoji`

The emoji itself, or a custom one's `name:id`.

## `PollDraft::new`

An empty poll, with two answers to fill, as Discord's dialog starts.

## `PollDraft::problem`

What's too long to post, if anything.

## `PollDraft::can_post`

It has a question and an answer, none too long, and isn't on its way.

## `PollDraft::can_add`

Another answer can be added.

## `PollDraft::poll`

The poll it makes, without the answers left empty.

## `PollEdit`

A change to the poll being made.

## `PollEdit::Emoji`

An answer's emoji, or none.

## `PollEdit::Duration`

Its place in [`POLL_HOURS`].

## `Application::can_create_polls`

Whether a poll can be made in the open conversation: a Discord DM or
channel this account may write in, and in a server, post polls.

## `Application::open_poll_draft`

Open the "Create a Poll" dialog for the open conversation.

## `Application::post_poll`

Post the poll being made. The dialog closes once Discord has it.

## `Application::vote`

Vote for `answers` of the poll in `item` in place of this account's
vote, or take it back with none.

## `Application::ask_end_poll`

Ask to make sure before closing this account's poll in `item`.

## `Application::end_poll`

Close the poll asked about now.

`VoteRefusal` garde la raison d'un vote refusé jusqu'à ce que la fenêtre ferme son alerte
(`Action::DismissVoteRefusal`).

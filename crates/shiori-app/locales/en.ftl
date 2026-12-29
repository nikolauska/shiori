## English, the language every other one falls back to.

episode-count = { $count ->
    [one] { $count } episode
   *[other] { $count } episodes
}

## Statuses, list columns and filters

status-watching = Watching
status-completed = Completed
status-on-hold = On hold
status-dropped = Dropped
status-plan-to-watch = Plan to watch
status-not-in-list = Not in list
column-title = Title
column-progress = Progress
column-duration = Duration
column-rewatches = Rewatches
column-score = Score
column-average = Average
column-type = Type
column-season = Season
column-started = Started
column-completed = Completed
column-last-updated = Last updated
column-notes = Notes
column-new-episodes = New episodes
column-next-airing = Next airing
chip-all = All
chip-new-episodes = New episodes
chip-airing = Airing
chip-finished-airing = Finished airing
airing-aired = aired
airing-today = today { $time }
airing-tomorrow = tomorrow { $time }
airing-in-days = in { $days } days

## New episode notifications

notice-catch-up = { $title } · { $count } episodes to catch up on
notice-episode-out = Episode { $episode } is out
notice-new-episodes = { $count } new episodes

## Undo

undo-removed = Removed { $title } from the list
undo-added = Added { $title } to { $status }
undo-episode-watched = Marked episode { $episode } of { $title } watched
undo-moved = Moved { $title } to { $status }
undo-progress = Set { $title } to { $count } watched episodes
undo-score-cleared = Cleared the score of { $title }
undo-scored = Scored { $title }
undo-notes = Edited the notes of { $title }
undo-dates = Changed the dates of { $title }
undo-changed = Changed { $title }

## Synchronizing

sync-no-account = No { $service } account is set up.
sync-authenticating = Authenticating with { $service }...
sync-logged-in = Logged in as { $user }.
sync-synchronizing = Synchronizing with { $service }...
sync-adding = Adding to list... ({ $title })
sync-updating = Updating list entry... ({ $title })
sync-deleting = Deleting list entry... ({ $title })

## Values

type-tv = TV
type-ova = OVA
type-movie = Movie
type-special = Special
type-ona = ONA
type-music = Music
month-short =
    { $month ->
        [1] Jan
        [2] Feb
        [3] Mar
        [4] Apr
        [5] May
        [6] Jun
        [7] Jul
        [8] Aug
        [9] Sep
        [10] Oct
        [11] Nov
       *[12] Dec
    }
day-month = { $day } { $month }
weekday =
    { $day ->
        [1] Monday
        [2] Tuesday
        [3] Wednesday
        [4] Thursday
        [5] Friday
        [6] Saturday
       *[7] Sunday
    }
minutes = { $minutes } min
airing-finished = Finished airing
airing-current = Currently airing
airing-not-yet = Not yet aired
season =
    { $season ->
        [winter] Winter
        [spring] Spring
        [summer] Summer
       *[fall] Fall
    } { $year }

## Anime lists

episodes-unknown = ? episodes
row-plus-one = Watched the next episode (+)
badge-new = { $count } new
sort = Sort
sort-by = Sort: { $column }
view-mode =
    { $mode ->
        [rows] Rows
        [table] Table
       *[cards] Cards
    }

## Notifications from tracking

confirm-update = Confirm list update
confirm-update-body = { $title }: episode { $episode } is ahead of your progress ({ $previous }).

## Episode numbering

numbering-too-many-seasons = The series has more seasons than Shiori follows at once.
numbering-remembered = Remembered episode numbering for { $title }.
numbering-forgot = Forgot the episode numbering for { $title }.

## Tracking

tracker-players-file = Players file: { $problem }
tracker-start-failed = Could not start detection: { $error }
tracker-linked = Files titled "{ $file_title }" are now { $title }.
tracker-updated = { $title }: updated to episode { $episode }.

## Tray menu

tray-refresh = Refresh anime data
tray-synchronize = Synchronize
tray-open = Open Shiori
tray-detection = Enable detection
tray-settings = Settings
tray-exit = Exit

## Home

home-next-episode = Next: episode { $episode }
home-continue = Continue watching
home-up-to-date = You are up to date with everything you are watching.
home-today = Today
home-tomorrow = Tomorrow
home-episode = Episode { $episode }
home-episode-of = Episode { $episode } of { $total }
home-catch-up = { $count } to catch up
home-nothing-airing = Nothing airing
home-airing-week = Airing this week
home-title = Home

## Anime list page

list-filter = Filter by title
list-title = Anime list
list-toggle-inspector = Show or hide the inspector

## Search

search-any-season = Any season
season-name =
    { $season ->
        [winter] Winter
        [spring] Spring
        [summer] Summer
       *[fall] Fall
    }
search-any-type = Any type
search-any-status = Any status
search-year = Year
search-title = Search
anime-count = { $count } anime
search-button = Search
search-previous-season = Previous season
search-this-season = This season
search-next-season = Next season
search-load-more = Load more

## Statistics

stats-no-activity = Nothing yet: Shiori counts each episode as it is marked watched.
stats-month-tip =
    { $month } { $year }: { $count ->
        [one] { $count } episode
       *[other] { $count } episodes
    }
stats-per-month = Episodes per month, since { $month } { $year }
stats-title = Statistics
stats-all-time = All time
stats-hours = Hours watched
stats-episodes = Episodes
stats-completed = Completed
stats-mean-score = Mean score
stats-activity = Activity
stats-your-scores = Your scores
stats-top-genres = Top genres
stats-top-studios = Top studios
stats-footnote = Hours count episodes of known length, rewatches included. Scores are shown out of 10 whatever your service uses.

## Keyboard shortcuts

shortcuts-group-anywhere = Anywhere
shortcuts-group-in-list = In a list
shortcuts-group-in-library = In the library
shortcut-find = Find, run or search
shortcut-undo = Undo the last list edit
shortcut-sync = Synchronize
shortcut-play-next = Play next episode
shortcut-play-random = Play random anime
shortcut-inspector = Show or hide the inspector
shortcut-back = Back
shortcut-forward = Forward
shortcut-about = About
shortcut-quit = Quit
shortcut-increment = One more episode watched
shortcut-decrement = One episode less
shortcut-open-selected = Open the selected anime
shortcut-open = Open
shortcut-rename = Rename
shortcut-trash = Move to trash
shortcuts-mouse = Mouse
shortcuts-back-forward = Back and forward
shortcuts-side-buttons = Side buttons
shortcuts-select-several = Select several
shortcuts-ctrl-click = Ctrl or Shift + click
shortcut-shortcuts = Keyboard shortcuts

## Command palette

palette-find = Find anime
palette-group-list = In your list
palette-group-anime = For the first match
palette-group-actions = Actions
palette-group-search = Search
menu-scan = Scan available episodes
menu-add-folder = Add library folder
menu-export-markdown = Export anime list as Markdown
menu-export-mal = Export anime list as MyAnimeList XML
menu-settings = Settings
palette-placeholder = Find in your list, run an action, or search { $service }
palette-play = Play episode { $episode } of { $title }
palette-mark = Mark episode { $episode } of { $title } watched
palette-folder = Open the folder of { $title }
palette-search = Search { $service } for "{ $query }"

## Status messages

error-store-token = Could not store the token: { $error }
error-request = Request failed: { $error }
status-queued = { $title } is queued for update.
status-anime-deleted = Anime removed from database: { $title }
error-save = Could not save: { $error }
status-undone = Undone: { $action }
status-nothing-to-undo = Nothing to undo.
status-wait-sync = Wait for synchronization to finish.
status-refreshing = Refreshing { $title }...
status-refreshed = Refreshed { $title }.
error-save-settings = Could not save settings: { $error }
error-proxy-password = Could not store the proxy password: { $error }
error-proxy = Proxy settings: { $error }
status-exported = Exported list to { $path }.
error-export = Could not export list to { $path }.
status-searching = Searching...
status-found = Found { $count } anime.
error-upload-unreachable = Could not reach your list, so nothing was uploaded. Try again from Settings.
status-no-account = No { $service } account is set up. Add one in Settings.
status-synchronized = List synchronized.

## Anime menus

menu-details = Details
menu-set-now-playing = Set as now playing
menu-open-folder = Open folder
menu-links = Links
menu-torrents = Torrents and other links
menu-add-to-list = Add to list
menu-copy = Copy
menu-refresh = Refresh
menu-random-episode = Random episode
menu-start-rewatch = Start new rewatch
menu-date-started = Date started
menu-date-completed = Date completed
menu-notes = Notes...
menu-remove = Remove...
menu-episodes-watched = Episodes watched
menu-set-last-updated = Set to last updated
menu-clear = Clear
menu-cancel = Cancel
menu-ok = OK
menu-play = Play
menu-search = Search
menu-episode = Episode...
menu-score = Score
menu-status = Status
menu-edit = Edit
menu-copy-title = Title
menu-notes-title = Notes
undo-added-many = Added { $count } anime to { $status }
undo-scored-many = Scored { $count } anime
undo-moved-many = Moved { $count } anime to { $status }
menu-next-episode = Next episode (#{ $episode })
menu-last-episode = Last episode (#{ $episode })
menu-play-episode = Play episode
prompt-number-from-1 = Enter a number from 1 to { $max }.
prompt-number-from-0 = Enter a number from 0 to { $max }.
menu-set-finished-airing = Set to date finished airing
menu-set-started-airing = Set to date started airing
undo-dates-many = Changed the dates of { $count } anime
remove-one-title = Remove { $title }?
remove-one = Remove
remove-many-title = Remove { $count } anime?
remove-many = Remove { $count }
undo-removed-many = Removed { $count } anime from the list
menu-invert-selection = Invert selection

## History

history-column-title = Title
history-column-details = Details
history-column-time = Last modified
history-column-anime = Anime
history-column-changes = Changes
history-column-retries = Retries
history-column-error = Last error
history-empty = Nothing watched yet
history-empty-line = Episodes you watch show up here.
history-episode = Episode: { $episode }
history-remove-title = Remove this from history?
queue-delete = Delete
queue-field =
    { $field ->
        [episode] episode
        [score] score
        [status] status
        [rewatching] rewatching
        [rewatched] times rewatched
        [started] date started
        [completed] date completed
       *[notes] notes
    }
queue-update = Update { $fields }
queue-empty = Nothing waiting
queue-empty-line = Every change has been synchronized.
history-clear-title = Clear your history?
history-clear-detail = Every entry is removed for good.
history-clear = Clear history
queue-clear-title = Clear the sync queue?
queue-clear-detail = Changes not yet sent to { $service } are lost.
queue-clear = Clear queue
history-clear-button = Clear history...
queue-clear-button = Clear queue...
history-finales = Finales
history-no-finales = No final episodes in history.
history-title = History
queue-title = Sync queue

## Importing and exporting lists

titles-and-more = { $titles } and { $count } more
transfer-looking-up-ids = Looking up MyAnimeList ids...
transfer-ids-failed = Could not look up MyAnimeList ids: { $error }
transfer-export-failed = Could not export to { $file }.
transfer-left-out = Left out, with no MyAnimeList id: { $titles }
transfer-exported = Exported { $count } anime
transfer-read-failed = Could not read { $file }: { $error }
transfer-empty = There are no anime in { $file }.
transfer-importing = Importing { $count } anime...
transfer-import-failed = Could not import { $file }: { $error }
transfer-imported = Imported { $count } anime from { $file }.
transfer-reading = Reading { $user }'s list...
transfer-copied = Copied { $count } anime from { $user }'s list.
transfer-copy-failed = Could not read { $user }'s list: { $error }
transfer-not-found = Not found: { $titles }
transfer-finished = Import finished
transfer-added = added
transfer-already = already there
transfer-missing = not found

## Playing from the library

library-none-watched = No episode of { $title } is watched yet.
library-none-to-pick = No episode of { $title } to pick from.
library-select-first = Select an anime to play its next episode.
library-looking = Looking for episode #{ $episode } ({ $title })...
library-not-found = Could not find episode #{ $episode } ({ $title }).
library-none-up-to = Could not find any episode up to #{ $episode } ({ $title }).
library-looking-next = Looking for a next episode to play...
library-no-next = No anime in Watching has its next episode in the library.
library-no-folder = Could not find folder for { $title }.
library-opened = Opened { $name }.
library-no-folders = No library folders yet. Add one on the Library page.
library-bad-name = Enter a name without slashes.
library-exists = { $name } already exists.
library-renamed = Renamed to { $name }.
library-rename-failed = Could not rename: { $error }
library-trashed = Moved { $name } to the trash.
library-delete-failed = Could not delete { $name }: { $error }

## Signing in to MyAnimeList

mal-title = Sign in to MyAnimeList
mal-no-listener = Shiori couldn't listen for MyAnimeList's answer
mal-no-listener-detail = Approve Shiori in the browser, then paste the address it ends up on below.
mal-waiting = Waiting for MyAnimeList…
mal-waiting-detail = Approve Shiori in the browser tab that just opened.
mal-signing-in = Signing in…
mal-signing-in-detail = MyAnimeList answered; checking the account.
mal-done-detail = Your MyAnimeList list is being synchronized.
mal-failed = Could not sign in
mal-open-again = Open the page again
mal-start-over = Start over
mal-didnt-work = Didn't work?
mal-sign-in = Sign in
mal-done = Done
mal-not-active = MyAnimeList is not the active service.
mal-authenticating = Authenticating with MyAnimeList...

## Values

relation =
    { $kind ->
        [prequel] Prequel
        [sequel] Sequel
        [side-story] Side story
        [alternative] Alternative version
        [spin-off] Spin-off
        [summary] Summary
        [parent] Parent story
       *[other] Related
    }
episodes-short = { $count } eps

## Linking a video to an anime

link-group-close = Close matches
link-group-online = On { $service }
link-title = Link anime
link-adds = Adds to list
link-next-episode = Next episode
link-skips-ahead = Skips ahead
link-watched = Watched
link-has-episodes = Has { $count } episodes
link-no-number = No episode number
link-video-changed = The video changed. Pick again.
link-element =
    { $kind ->
        [season] season { $value }
        [episode] episode { $value }
       *[group] { $value }
    }
link-not-in-list = not in your list
link-no-matches = No matches
link-searching = Searching…
link-nothing-online = Nothing on { $service }
link-search = Search { $service }
link-remember = Remember "{ $file_title }"
link-remember-replace = Remember "{ $file_title }" (now { $title })
link-button = Link

## Episode numbering editor

numbering-title = { $title } · Episode numbering
numbering-load-failed = Couldn't load seasons
numbering-bad-range = { $title }: enter the first and last release numbers as whole numbers.
numbering-unknown-count = { $title }'s episode count is unknown. Enter its last release number by hand.
numbering-forget-title = Forget the numbering of { $title }?
numbering-forget-detail = Your list and history stay as they are.
numbering-forget = Forget
numbering-preview = { $title }, episode { $episode }
numbering-no-match = No match
numbering-first = First
numbering-added = Added
episodes-short-unknown = ? eps
numbering-in-order = Number in order
numbering-in-order-tip = 1–12, 13–24, … from the episode counts
numbering-reload = Reload seasons
numbering-load = Load seasons from AniList
numbering-included = INCLUDED
numbering-other = OTHER RELATED
numbering-test = Test
numbering-forget-button = Forget…
numbering-use-once = Use once
numbering-save = Save

## Main window

main-show-folder = Show
main-update-detail = See what's new and get the update.
main-update-title = Shiori { $version } is out
main-download = Download
main-list = List
library-title = Library
main-back-tip = Back (Alt+Left)
main-add-folder = Add folder
main-about =
    An anime list manager derived from Taiga.
    Licensed under the GNU General Public License, version 3 or later.
    https://github.com/erengy/taiga
main-sync-with = Synchronize with { $service }
main-sync-enabled = Enable synchronization
main-add-new-folder = Add new folder...
main-export-markdown = Export anime list as Markdown...
main-export-mal = Export anime list as MyAnimeList XML...
main-settings = Settings...
main-on-this-computer = On this computer
main-not-signed-in = Not signed in
main-add-service = Add { $service } in Settings
main-signed-in = { $service } · signed in
main-menu = Menu
main-my-list = MY LIST
main-synchronizing = Synchronizing with { $service }
main-not-synchronized = Not synchronized
main-undo = Undo
main-undo-tip = Undo: { $action } (Ctrl+Z)
main-refresh-tip = Refresh anime data (Ctrl+S)
main-sync-tip = Synchronize with { $service } (Ctrl+S)

## Now playing

playing-outside-library = Outside library folders
playing-invalid-episode = No valid episode number
playing-already-watched = Already watched
playing-not-updating = Not updating
playing-paused = Paused
playing-countdown = Updating in { $time }
playing-countdown-paused = Updating in { $time } (paused)
playing-when-closed = Updates when closed
playing-skips-ahead = Skips ahead of episode { $episode }
playing-updated = Updated
playing-cancelled = Tracking paused for this episode
update-button =
    { $kind ->
        [pause] Pause tracking
        [resume] Resume tracking
        [now] Update now
        [cancel] Cancel
        [update] Update
       *[anyway] Update anyway
    }
playing-watched = watched { $count }
playing-unknown-title = Unknown title
playing-parsed-episode = { $title } · episode { $episode }
playing-has-episodes = { $title } has { $count } episodes
playing-not-recognized = Not recognized
playing-link-remember = Link and remember
playing-link = Link anime…
playing-wrong-anime = Wrong anime?
playing-checking-seasons = Checking seasons…
playing-check-failed = Couldn't check seasons
playing-numbering-question = { $title }, episode { $episode }?
playing-review-branch = Seasons branch
playing-review-unknown-count = Episode count unknown
playing-review-no-fit = No season fits
playing-review-ambiguous = Unclear which season
playing-review = Review…
playing-yes = Yes
playing-yes-tip = Use and remember this numbering
playing-numbering-failed = Could not save the numbering: { $error }
playing-dismiss = Dismiss
matched-title = Title { $title }
matched-your-title = Your title { $title }
matched-title-year = Title with year { $title }
matched-service-title = { $service } title { $title }
matched-relations = Relations file ({ $title } #{ $episode })
matched-numbering = Your numbering ({ $title } #{ $episode })
matched-numbering-once = Suggested numbering, once ({ $title } #{ $episode })
matched-manual = Picked by you
playing-matched-by = Matched by
playing-file = File
playing-window = Window
playing-player = Player

## Library

library-folder = Folder
library-column-name = Name
library-column-anime = Anime
library-column-episode = Episode
library-column-type = Type
library-column-size = Size
library-column-modified = Last modified
library-numbering = Episode numbering...
library-link = Link to anime...
library-rename = Rename...
library-delete = Delete...
library-reading = Reading the folders...
library-nothing = Nothing here
library-nothing-line = The library folders are empty.
library-trash-title = Move { $name } to the trash?
library-numbering-button = Numbering...
library-match = Match...
library-files =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
library-ep = Ep { $episodes }
library-ep-files = Ep { $episodes } · { $count } files
library-no-videos = No videos found
library-no-videos-line = The library folders have no video files Shiori can read.
library-add-folder = Add folder...
library-no-folders-title = No folders yet
library-no-folders-line = Add the folders where you keep anime.
library-matched-so-far = { $known } of { $files } matched so far
library-matched = { $known } of { $files } matched
library-need-match = { $count } need a match
library-by-anime = By anime
library-files-view = Files
library-rescan = Scan the folders again

## Inspector

inspector-date-placeholder = YYYY-MM-DD
inspector-note-placeholder = Add a note…
inspector-folder-placeholder = Folder of this anime's files
inspector-title-placeholder = Title to show instead of the service's
inspector-bad-episodes = Enter a number of episodes from 0 to { $max }.
inspector-bad-rewatched = Enter the number of times rewatched.
inspector-bad-date = "{ $text }" is not a date (YYYY-MM-DD).
inspector-select-folder = Select folder
bulk-none-in-list = None of them in your list
bulk-all = All { $status }
bulk-some-in-list = { $count } of { $total } in your list
bulk-different = Different statuses
bulk-selected = { $count } selected
bulk-stop-rewatching = Stop rewatching { $count }
undo-stopped-rewatching = Stopped rewatching { $count } anime
bulk-remove = Remove { $count } from list
inspector-score = Score
bulk-keep-score = Keep each one's
inspector-rewatching = Rewatching
bulk-note-partial = Choosing a status adds the ones not in your list. Score and removal apply to those in it.
bulk-note-all = Changes apply to all of them and undo as one.
up-next-add = Add to { $status }
up-next = Up next
up-next-show = Show
up-next-dismiss = Don't suggest it again
score-clear = Clear score
score-set = Set to { $score }
inspector-add-to-list = Add to your list
inspector-today = Today
inspector-rewatch-now = Now
inspector-rewatch-now-tip = Rewatching it now
inspector-play-episode = Play ep { $episode }
inspector-saved = Saved
inspector-episodes = Episodes
inspector-started = Started
inspector-completed = Completed
inspector-notes = Notes
inspector-open-on = Open on { $service }
inspector-tile-episodes = episodes
inspector-tile-each = each
inspector-tile-average = average
inspector-tags = Tags
inspector-genres = Genres
inspector-synopsis = Synopsis
inspector-show-less = Show less
inspector-show-more = Show more
inspector-with = with { $names }
inspector-with-more = with { $names } +{ $count }
inspector-made-by = Made by
inspector-aka = Also known as
inspector-linked = Linked: { $titles }
inspector-numbered-with = Numbered with { $count } anime
inspector-synonyms = Alternative titles, one per line
inspector-browse = Browse...
inspector-display-title = Display title
inspector-next-airing = Ep { $episode } { $when }
inspector-empty = Select an anime to see it here.
inspector-now-playing = Now playing

## Where the list lives

error-open-list = Could not open the list: { $error }
error-reach = Could not reach { $service }: { $error }
location-using = Using your { $service } list.
error-remove-token = Could not remove the token: { $error }
location-signed-out = Signed out of { $service }.
location-now-local = Your list is now kept on this computer.
error-backup = Could not back up your list: { $error }
location-uploading = Uploading the list from this computer...
error-read-local = Could not read the list on this computer: { $error }
location-uploaded = Uploading to { $service }: { $added } new, { $updated } updated.
location-not-on-one = Not on { $service }: { $title }.
location-not-on-many = { $count } anime are not on { $service }.
location-backed-up = Backed up your list
location-saved = { $what }: { $file }.
error-save-first = Could not save your list first: { $error }
location-restored = Restored your list from { $file }.
error-restore = Could not restore: { $error }
location-data-current = Anime data is up to date.
location-refreshing = Refreshing { $count } anime...
location-refreshed = Refreshed { $count } anime.
error-refresh = Could not refresh anime data: { $error }
backup-never = Not backed up yet
backup-today = Backed up today
backup-yesterday = Backed up yesterday
backup-on = Backed up { $date } { $year }
location-ask-where = Where should your list live?
location-no-account = No account needed
location-in-anilist = In my AniList account
location-synced-anilist = Synced with AniList
location-in-mal = In my MyAnimeList account
location-synced-mal = Synced with MyAnimeList
location-start-local = Start your local list
location-on-service = on { $service }
location-copy = Copy my list
location-copy-hint = Your { $service } list as it is now
location-start-empty = Start empty
location-start-empty-hint = Add anime as you go
location-ask-local = Use the list on this computer?
location-use-local = Use this computer
location-stays = Your { $service } list stays as it is
location-ask-other-account = Switch to your other account?
location-ask-switch = Switch service?
location-signed-in = signed in
location-not-signed-in = not signed in
location-use = Use { $service }
location-switch-hint = Your { $service } list stays as it is. Library links, numbering and history are kept per service.
location-upload-hint = Adds what { $service } lacks. Removes nothing.
location-upload-hint-left-out =
    Adds what { $service } lacks. { $count ->
        [one] 1 anime is not on { $service } and stays here.
       *[other] { $count } anime are not on { $service } and stay here.
    }
location-on-this-computer = on this computer
location-can-go = can go to { $service }
location-switch-back = You can switch back any time
location-upload-mine = Upload my list
location-just-use = Just use { $service }
location-keep-apart = Keep the list on this computer apart
location-sign-in-first = Sign in, then upload from Settings
location-ask-account = Use your { $service } account?
location-local-empty = The list on this computer is empty.
location-ask-upload = Upload the list from this computer?
location-your-account = your account
location-upload = Upload

## Settings

settings-section =
    { $section ->
        [accounts] Accounts
        [library] Library
        [application] Application
        [players] Media players
        [update] Anime list update
        [recognition] Recognition
       *[advanced] Advanced
    }
settings-token-placeholder = Paste the token from AniList
settings-password-placeholder = Password (unchanged)
settings-filter-players = Filter players
settings-host = Host
settings-port = Port
settings-username = Username
settings-bad-interval = Enter a detection interval from 1 to 3600 seconds.
settings-bad-delay = Enter a delay from { $min } to { $max } seconds.
settings-bad-port = Enter a proxy port from 0 to 65535.
settings-whose-list = Whose AniList list?
settings-restore = Restore
settings-restore-title = Restore { $file }?
settings-restore-detail = Your current list is saved first, so you can go back.
settings-version = You're using Shiori { $current }.
settings-version-new = You're using Shiori { $current }. Version { $version } is out.
settings-detect = Detect what I'm watching
settings-players-on = { $on } of { $total } on
settings-players = Players
settings-browsers = Web browsers
settings-streaming-tip = Detect streaming sites in web browsers
settings-title-links = Title links
settings-nothing-linked = Nothing linked yet
settings-numbering = Episode numbering
settings-nothing-remembered = Nothing remembered yet
settings-your-list = Your list
settings-backup-weekly = Every week · the last 4 are kept
settings-backup-off = Weekly backups are off
settings-backups = Backups
settings-backup-tip = Back up every week
settings-backup-now = Back up now...
settings-restore-button = Restore...
settings-move-list = Move your list
settings-import = Import
settings-public-list = A public AniList list
settings-export = Export
settings-signed-in = Signed in
settings-sign-in-browser = Sign in through the browser
settings-sign-in-token = Authorize, then paste the token AniList shows
settings-sync = Sync
settings-sign-out = Sign out
settings-sign-in-again = Sign in again
settings-authorize = Authorize
settings-account = { $service } account
settings-local-list = List on this computer
settings-upload-hint = Add it to your { $service } list
settings-folders = Anime folders
settings-titles-in = Titles in
settings-romaji = Romaji
settings-english = English
settings-native = Native
settings-language = Language
settings-language-system = System
settings-color-scheme = Color scheme
settings-system = System
settings-light = Light
settings-dark = Dark
settings-notifications = Notifications
settings-notify-episodes = Tell me when a new episode of an anime I'm watching airs
settings-updates = Updates
settings-notify-updates = Tell me when a new version of Shiori is out
settings-update-list = Update my list
settings-after-delay = After a delay
settings-on-close = When the player closes
settings-wait = Wait
settings-seconds-first = seconds first
settings-pause = Pause the wait while the player is in the background
settings-library-only = Only update for files in my library folders
settings-proxy = Proxy
settings-use-proxy = Use a proxy

search-placeholder = Title

## Numbering errors

numbering-error-empty = Include at least one anime.
numbering-error-root = The anime this numbering was made from must stay included.
numbering-error-twice = { $title } is included twice.
numbering-error-backwards = { $title }: the first number is above the last.
numbering-error-too-long = { $title }: { $numbers } numbers, but it has only { $count } episodes.
numbering-error-overlap = { $first } and { $second } overlap.
numbering-error-other = { $title } already belongs to another remembered numbering. Forget that one first.

long-date = { $weekday }, { $day } { $month ->
    [1] January
    [2] February
    [3] March
    [4] April
    [5] May
    [6] June
    [7] July
    [8] August
    [9] September
    [10] October
    [11] November
   *[12] December
}
settings-language-restart = A few hints in text boxes and the tray menu change after restarting Shiori.

## Small words between controls

inspector-times-before = before
numbering-to = to
settings-every = every
settings-seconds-short = s

home-find = Find ep { $episode }
home-missing = Ep { $episode } missing
home-find-tip = Look for episode { $episode } in your folders and play it if found
list-ready = Ready to play
list-mark = Mark episode { $episode } watched
list-edit = Edit list entry
link-file-only = Match this file only
link-forget-file = Forget file match
history-manual = Manual
history-player = Tracked via { $player }
history-redo = Redo

## Seasonal charts

seasons = Seasons
season-wide = Wide
season-shortlist = Shortlist
season-maybe = Maybe
season-browse = Still browsing
season-filters = Filters
season-genres = Genres · Click once to include, twice to exclude
season-new = New series
season-sequels = Sequels
season-followed = Watched previous season
season-popular = Popularity
season-trending = Trending
season-average = Average score
season-premiere = Premiere date
season-favorites = Favorites
season-library = In list
season-unknown = Date pending
season-any-series = All series
season-any-list = Any list status

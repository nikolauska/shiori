## Suomi.

episode-count = { $count ->
    [one] { $count } jakso
   *[other] { $count } jaksoa
}

## Statuses, list columns and filters

status-watching = Katson
status-completed = Katsottu
status-on-hold = Tauolla
status-dropped = Jätetty kesken
status-plan-to-watch = Aion katsoa
status-not-in-list = Ei listalla
column-title = Nimi
column-progress = Edistyminen
column-duration = Kesto
column-rewatches = Uusintakerrat
column-score = Arvosana
column-average = Keskiarvo
column-type = Tyyppi
column-season = Kausi
column-started = Aloitettu
column-completed = Katsottu loppuun
column-last-updated = Viimeksi muutettu
column-notes = Muistiinpanot
column-new-episodes = Uudet jaksot
column-next-airing = Seuraava jakso
chip-all = Kaikki
chip-new-episodes = Uusia jaksoja
chip-airing = Esitetään
chip-finished-airing = Esitetty loppuun
airing-aired = esitetty
airing-today = tänään { $time }
airing-tomorrow = huomenna { $time }
airing-in-days = { $days } päivän päästä

## New episode notifications

notice-catch-up = { $title } · { $count } jaksoa katsomatta
notice-episode-out = Jakso { $episode } on julkaistu
notice-new-episodes = { $count } uutta jaksoa

## Undo

undo-removed = { $title } poistettu listalta
undo-added = { $title } lisätty listaan ({ $status })
undo-episode-watched = { $title }: jakso { $episode } merkitty katsotuksi
undo-moved = { $title }: tilaksi { $status }
undo-progress = { $title }: katsottuja jaksoja { $count }
undo-score-cleared = { $title }: arvosana poistettu
undo-scored = { $title }: arvosana annettu
undo-notes = { $title }: muistiinpanoja muokattu
undo-dates = { $title }: päivämääriä muutettu
undo-changed = { $title } muutettu

## Synchronizing

sync-no-account = { $service }-tiliä ei ole asetettu.
sync-authenticating = Kirjaudutaan palveluun { $service }...
sync-logged-in = Kirjauduttu käyttäjänä { $user }.
sync-synchronizing = Synkronoidaan palvelun { $service } kanssa...
sync-adding = Lisätään listaan... ({ $title })
sync-updating = Päivitetään merkintää... ({ $title })
sync-deleting = Poistetaan merkintää... ({ $title })

## Values

type-tv = TV
type-ova = OVA
type-movie = Elokuva
type-special = Erikoisjakso
type-ona = ONA
type-music = Musiikki
month-short =
    { $month ->
        [1] tammi
        [2] helmi
        [3] maalis
        [4] huhti
        [5] touko
        [6] kesä
        [7] heinä
        [8] elo
        [9] syys
        [10] loka
        [11] marras
       *[12] joulu
    }
day-month = { $day }.{ $number }.
weekday =
    { $day ->
        [1] Maanantai
        [2] Tiistai
        [3] Keskiviikko
        [4] Torstai
        [5] Perjantai
        [6] Lauantai
       *[7] Sunnuntai
    }
minutes = { $minutes } min
airing-finished = Esitetty loppuun
airing-current = Esitetään parhaillaan
airing-not-yet = Ei vielä esitetty
season =
    { $season ->
        [winter] Talvi
        [spring] Kevät
        [summer] Kesä
       *[fall] Syksy
    } { $year }

## Anime lists

episodes-unknown = ? jaksoa
row-plus-one = Katsoin seuraavan jakson (+)
badge-new =
    { $count ->
        [one] { $count } uusi
       *[other] { $count } uutta
    }
sort = Järjestys
sort-by = Järjestys: { $column }
view-mode =
    { $mode ->
        [rows] Rivit
        [table] Taulukko
       *[cards] Kortit
    }

## Notifications from tracking

confirm-update = Vahvista listan päivitys
confirm-update-body = { $title }: jakso { $episode } on edistymistäsi edellä ({ $previous }).

## Episode numbering

numbering-too-many-seasons = Sarjassa on enemmän kausia kuin Shiori seuraa kerralla.
numbering-remembered = { $title }: jaksonumerointi tallennettu.
numbering-forgot = { $title }: jaksonumerointi unohdettu.

## Tracking

tracker-players-file = Soitintiedosto: { $problem }
tracker-start-failed = Tunnistusta ei voitu käynnistää: { $error }
tracker-linked = Tiedostot nimellä "{ $file_title }" ovat nyt { $title }.
tracker-updated = { $title }: päivitetty jaksoon { $episode }.

## Tray menu

tray-refresh = Päivitä animetiedot
tray-synchronize = Synkronoi
tray-open = Avaa Shiori
tray-detection = Tunnistus päällä
tray-settings = Asetukset
tray-exit = Lopeta

## Home

home-next-episode = Seuraavaksi: jakso { $episode }
home-continue = Jatka katsomista
home-up-to-date = Olet ajan tasalla kaikessa, mitä katsot.
home-today = Tänään
home-tomorrow = Huomenna
home-episode = Jakso { $episode }
home-episode-of = Jakso { $episode }/{ $total }
home-catch-up = { $count } katsomatta
home-nothing-airing = Ei jaksoja
home-airing-week = Tällä viikolla
home-title = Koti

## Anime list page

list-filter = Suodata nimellä
list-title = Animelista
list-toggle-inspector = Näytä tai piilota tiedot

## Search

search-any-season = Mikä tahansa kausi
season-name =
    { $season ->
        [winter] Talvi
        [spring] Kevät
        [summer] Kesä
       *[fall] Syksy
    }
search-any-type = Mikä tahansa tyyppi
search-any-status = Mikä tahansa tila
search-year = Vuosi
search-title = Haku
anime-count = { $count } animea
search-button = Hae
search-previous-season = Edellinen kausi
search-this-season = Tämä kausi
search-next-season = Seuraava kausi
search-load-more = Lataa lisää

## Statistics

stats-no-activity = Ei vielä mitään: Shiori laskee jokaisen jakson, kun se merkitään katsotuksi.
stats-month-tip =
    { $number }/{ $year }: { $count ->
        [one] { $count } jakso
       *[other] { $count } jaksoa
    }
stats-per-month = Jaksoja kuukausittain { $number }/{ $year } alkaen
stats-title = Tilastot
stats-all-time = Kaikkien aikojen
stats-hours = Katsottuja tunteja
stats-episodes = Jaksoja
stats-completed = Katsottu loppuun
stats-mean-score = Keskiarvosana
stats-activity = Aktiivisuus
stats-your-scores = Arvosanasi
stats-top-genres = Suosituimmat lajityypit
stats-top-studios = Suosituimmat studiot
stats-footnote = Tunteihin lasketaan jaksot, joiden pituus tiedetään, uusintakatselut mukaan lukien. Arvosanat näytetään asteikolla 1–10 palvelusi asteikosta riippumatta.

## Keyboard shortcuts

shortcuts-group-anywhere = Kaikkialla
shortcuts-group-in-list = Listassa
shortcuts-group-in-library = Kirjastossa
shortcut-find = Etsi, suorita tai hae
shortcut-undo = Kumoa viimeisin listamuutos
shortcut-sync = Synkronoi
shortcut-play-next = Toista seuraava jakso
shortcut-play-random = Toista satunnainen anime
shortcut-inspector = Näytä tai piilota tiedot
shortcut-back = Takaisin
shortcut-forward = Eteenpäin
shortcut-about = Tietoja
shortcut-quit = Lopeta
shortcut-increment = Yksi jakso lisää katsottu
shortcut-decrement = Yksi jakso vähemmän
shortcut-open-selected = Avaa valittu anime
shortcut-open = Avaa
shortcut-rename = Nimeä uudelleen
shortcut-trash = Siirrä roskakoriin
shortcuts-mouse = Hiiri
shortcuts-back-forward = Takaisin ja eteenpäin
shortcuts-side-buttons = Sivupainikkeet
shortcuts-select-several = Valitse useita
shortcuts-ctrl-click = Ctrl tai Shift + napsautus
shortcut-shortcuts = Pikanäppäimet

## Command palette

palette-find = Etsi animea
palette-group-list = Listallasi
palette-group-anime = Ensimmäiselle osumalle
palette-group-actions = Toiminnot
palette-group-search = Haku
menu-scan = Etsi saatavilla olevat jaksot
menu-add-folder = Lisää kirjastokansio
menu-export-markdown = Vie animelista Markdownina
menu-export-mal = Vie animelista MyAnimeList-XML:nä
menu-settings = Asetukset
palette-placeholder = Etsi listaltasi, suorita toiminto tai hae palvelusta { $service }
palette-play = Toista { $title }, jakso { $episode }
palette-mark = Merkitse { $title }, jakso { $episode } katsotuksi
palette-folder = Avaa sarjan { $title } kansio
palette-search = Hae palvelusta { $service }: "{ $query }"

## Status messages

error-store-token = Tunnistetta ei voitu tallentaa: { $error }
error-request = Pyyntö epäonnistui: { $error }
status-queued = { $title } odottaa päivitystä.
status-anime-deleted = Anime poistettu tietokannasta: { $title }
error-save = Tallennus epäonnistui: { $error }
status-undone = Kumottu: { $action }
status-nothing-to-undo = Ei kumottavaa.
status-wait-sync = Odota, että synkronointi päättyy.
status-refreshing = Päivitetään { $title }...
status-refreshed = { $title } päivitetty.
error-save-settings = Asetuksia ei voitu tallentaa: { $error }
error-proxy-password = Välityspalvelimen salasanaa ei voitu tallentaa: { $error }
error-proxy = Välityspalvelimen asetukset: { $error }
status-exported = Lista viety tiedostoon { $path }.
error-export = Listaa ei voitu viedä tiedostoon { $path }.
status-searching = Haetaan...
status-found = Löytyi { $count } animea.
error-upload-unreachable = Listaasi ei tavoitettu, joten mitään ei lähetetty. Yritä uudelleen asetuksista.
status-no-account = { $service }-tiliä ei ole asetettu. Lisää se asetuksista.
status-synchronized = Lista synkronoitu.

## Anime menus

menu-details = Tiedot
menu-set-now-playing = Aseta toistettavaksi
menu-open-folder = Avaa kansio
menu-links = Linkit
menu-torrents = Torrentit ja muut linkit
menu-add-to-list = Lisää listaan
menu-copy = Kopioi
menu-refresh = Päivitä
menu-random-episode = Satunnainen jakso
menu-start-rewatch = Aloita uusintakatselu
menu-date-started = Aloituspäivä
menu-date-completed = Lopetuspäivä
menu-notes = Muistiinpanot...
menu-remove = Poista...
menu-episodes-watched = Katsotut jaksot
menu-set-last-updated = Aseta viimeisimmän muutoksen päivä
menu-clear = Tyhjennä
menu-cancel = Peruuta
menu-ok = OK
menu-play = Toista
menu-search = Hae
menu-episode = Jakso...
menu-score = Arvosana
menu-status = Tila
menu-edit = Muokkaa
menu-copy-title = Nimi
menu-notes-title = Muistiinpanot
undo-added-many = { $count } animea lisätty listaan ({ $status })
undo-scored-many = { $count } animelle annettu arvosana
undo-moved-many = { $count } animen tilaksi { $status }
menu-next-episode = Seuraava jakso (#{ $episode })
menu-last-episode = Viimeinen jakso (#{ $episode })
menu-play-episode = Toista jakso
prompt-number-from-1 = Anna luku väliltä 1–{ $max }.
prompt-number-from-0 = Anna luku väliltä 0–{ $max }.
menu-set-finished-airing = Aseta esityksen päättymispäivä
menu-set-started-airing = Aseta esityksen alkamispäivä
undo-dates-many = { $count } animen päivämääriä muutettu
remove-one-title = Poistetaanko { $title }?
remove-one = Poista
remove-many-title = Poistetaanko { $count } animea?
remove-many = Poista { $count }
undo-removed-many = { $count } animea poistettu listalta
menu-invert-selection = Käännä valinta

## History

history-column-title = Nimi
history-column-details = Tiedot
history-column-time = Muutettu
history-column-anime = Anime
history-column-changes = Muutokset
history-column-retries = Yrityksiä
history-column-error = Viimeisin virhe
history-empty = Ei vielä katsottuja jaksoja
history-empty-line = Katsomasi jaksot näkyvät tässä.
history-episode = Jakso: { $episode }
history-remove-title = Poistetaanko tämä historiasta?
queue-delete = Poisto
queue-field =
    { $field ->
        [episode] jakso
        [score] arvosana
        [status] tila
        [rewatching] uusintakatselu
        [rewatched] uusintakerrat
        [started] aloituspäivä
        [completed] lopetuspäivä
       *[notes] muistiinpanot
    }
queue-update = Päivitä { $fields }
queue-empty = Ei odottavia muutoksia
queue-empty-line = Kaikki muutokset on synkronoitu.
history-clear-title = Tyhjennetäänkö historia?
history-clear-detail = Kaikki merkinnät poistetaan pysyvästi.
history-clear = Tyhjennä historia
queue-clear-title = Tyhjennetäänkö synkronointijono?
queue-clear-detail = Muutokset, joita ei ole vielä lähetetty palveluun { $service }, menetetään.
queue-clear = Tyhjennä jono
history-clear-button = Tyhjennä historia...
queue-clear-button = Tyhjennä jono...
history-finales = Päätösjaksot
history-no-finales = Historiassa ei ole päätösjaksoja.
history-title = Historia
queue-title = Synkronointijono

## Importing and exporting lists

titles-and-more = { $titles } ja { $count } muuta
transfer-looking-up-ids = Haetaan MyAnimeList-tunnisteita...
transfer-ids-failed = MyAnimeList-tunnisteita ei voitu hakea: { $error }
transfer-export-failed = Vienti tiedostoon { $file } epäonnistui.
transfer-left-out = Jätetty pois, ei MyAnimeList-tunnistetta: { $titles }
transfer-exported = { $count } animea viety
transfer-read-failed = Tiedostoa { $file } ei voitu lukea: { $error }
transfer-empty = Tiedostossa { $file } ei ole animea.
transfer-importing = Tuodaan { $count } animea...
transfer-import-failed = Tiedostoa { $file } ei voitu tuoda: { $error }
transfer-imported = { $count } animea tuotu tiedostosta { $file }.
transfer-reading = Luetaan käyttäjän { $user } listaa...
transfer-copied = { $count } animea kopioitu käyttäjän { $user } listalta.
transfer-copy-failed = Käyttäjän { $user } listaa ei voitu lukea: { $error }
transfer-not-found = Ei löytynyt: { $titles }
transfer-finished = Tuonti valmis
transfer-added = lisätty
transfer-already = oli jo listalla
transfer-missing = ei löytynyt

## Playing from the library

library-none-watched = Sarjasta { $title } ei ole katsottu yhtään jaksoa.
library-none-to-pick = Sarjasta { $title } ei ole jaksoja, joista valita.
library-select-first = Valitse anime, jonka seuraava jakso toistetaan.
library-looking = Etsitään jaksoa #{ $episode } ({ $title })...
library-not-found = Jaksoa #{ $episode } ei löytynyt ({ $title }).
library-none-up-to = Yhtään jaksoa #{ $episode } asti ei löytynyt ({ $title }).
library-looking-next = Etsitään seuraavaa toistettavaa jaksoa...
library-no-next = Minkään katsottavan animen seuraava jakso ei ole kirjastossa.
library-no-folder = Sarjan { $title } kansiota ei löytynyt.
library-opened = { $name } avattu.
library-no-folders = Kirjastokansioita ei vielä ole. Lisää kansio Kirjasto-sivulla.
library-bad-name = Anna nimi ilman kauttaviivoja.
library-exists = { $name } on jo olemassa.
library-renamed = Nimetty uudelleen: { $name }.
library-rename-failed = Uudelleennimeäminen epäonnistui: { $error }
library-trashed = { $name } siirretty roskakoriin.
library-delete-failed = Kohdetta { $name } ei voitu poistaa: { $error }

## Signing in to MyAnimeList

mal-title = Kirjaudu MyAnimeListiin
mal-no-listener = Shiori ei voinut kuunnella MyAnimeListin vastausta
mal-no-listener-detail = Hyväksy Shiori selaimessa ja liitä alle osoite, johon selain päätyy.
mal-waiting = Odotetaan MyAnimeListiä…
mal-waiting-detail = Hyväksy Shiori juuri avautuneessa selainvälilehdessä.
mal-signing-in = Kirjaudutaan…
mal-signing-in-detail = MyAnimeList vastasi; tarkistetaan tiliä.
mal-done-detail = MyAnimeList-listaasi synkronoidaan.
mal-failed = Kirjautuminen epäonnistui
mal-open-again = Avaa sivu uudelleen
mal-start-over = Aloita alusta
mal-didnt-work = Eikö toiminut?
mal-sign-in = Kirjaudu
mal-done = Valmis
mal-not-active = MyAnimeList ei ole käytössä oleva palvelu.
mal-authenticating = Kirjaudutaan MyAnimeListiin...

## Values

relation =
    { $kind ->
        [prequel] Esiosa
        [sequel] Jatko-osa
        [side-story] Sivutarina
        [alternative] Vaihtoehtoinen versio
        [spin-off] Spin-off
        [summary] Yhteenveto
        [parent] Pääteos
       *[other] Liittyvä
    }
episodes-short = { $count } jaksoa

## Linking a video to an anime

link-group-close = Lähimmät osumat
link-group-online = Palvelussa { $service }
link-title = Yhdistä animeen
link-adds = Lisää listaan
link-next-episode = Seuraava jakso
link-skips-ahead = Hyppää eteenpäin
link-watched = Katsottu
link-has-episodes =
    { $count ->
        [one] Vain { $count } jakso
       *[other] Vain { $count } jaksoa
    }
link-no-number = Ei jakson numeroa
link-video-changed = Video vaihtui. Valitse uudelleen.
link-element =
    { $kind ->
        [season] kausi { $value }
        [episode] jakso { $value }
       *[group] { $value }
    }
link-not-in-list = ei listallasi
link-no-matches = Ei osumia
link-searching = Haetaan…
link-nothing-online = Ei mitään palvelussa { $service }
link-search = Hae palvelusta { $service }
link-remember = Muista "{ $file_title }"
link-remember-replace = Muista "{ $file_title }" (nyt { $title })
link-button = Yhdistä

## Episode numbering editor

numbering-title = { $title } · Jaksonumerointi
numbering-load-failed = Kausia ei voitu ladata
numbering-bad-range = { $title }: anna ensimmäinen ja viimeinen julkaisunumero kokonaislukuina.
numbering-unknown-count = Sarjan { $title } jaksomäärää ei tiedetä. Anna sen viimeinen julkaisunumero itse.
numbering-forget-title = Unohdetaanko sarjan { $title } numerointi?
numbering-forget-detail = Listasi ja historiasi pysyvät ennallaan.
numbering-forget = Unohda
numbering-preview = { $title }, jakso { $episode }
numbering-no-match = Ei osumaa
numbering-first = Ensimmäinen
numbering-added = Lisätty
episodes-short-unknown = ? jaksoa
numbering-in-order = Numeroi järjestyksessä
numbering-in-order-tip = 1–12, 13–24, … jaksomäärien mukaan
numbering-reload = Lataa kaudet uudelleen
numbering-load = Lataa kaudet AniLististä
numbering-included = MUKANA
numbering-other = MUUT LIITTYVÄT
numbering-test = Kokeile
numbering-forget-button = Unohda…
numbering-use-once = Käytä kerran
numbering-save = Tallenna

## Main window

main-show-folder = Näytä
main-update-detail = Katso, mitä uutta on, ja hae päivitys.
main-update-title = Shiori { $version } on julkaistu
main-download = Lataa
main-list = Lista
library-title = Kirjasto
main-back-tip = Takaisin (Alt+Vasen)
main-add-folder = Lisää kansio
main-about =
    Taigasta johdettu animelistojen hallintaohjelma.
    Lisenssi: GNU General Public License, versio 3 tai uudempi.
    https://github.com/erengy/taiga
main-sync-with = Synkronoi palvelun { $service } kanssa
main-sync-enabled = Synkronointi päällä
main-add-new-folder = Lisää uusi kansio...
main-export-markdown = Vie animelista Markdownina...
main-export-mal = Vie animelista MyAnimeList-XML:nä...
main-settings = Asetukset...
main-on-this-computer = Tällä tietokoneella
main-not-signed-in = Ei kirjautunut
main-add-service = Lisää { $service } asetuksista
main-signed-in = { $service } · kirjautunut
main-menu = Valikko
main-my-list = OMA LISTA
main-synchronizing = Synkronoidaan palvelun { $service } kanssa
main-not-synchronized = Ei synkronoitu
main-undo = Kumoa
main-undo-tip = Kumoa: { $action } (Ctrl+Z)
main-refresh-tip = Päivitä animetiedot (Ctrl+S)
main-sync-tip = Synkronoi palvelun { $service } kanssa (Ctrl+S)

## Now playing

playing-outside-library = Kirjastokansioiden ulkopuolella
playing-invalid-episode = Ei kelvollista jakson numeroa
playing-already-watched = Jo katsottu
playing-not-updating = Ei päivitetä
playing-paused = Keskeytetty
playing-countdown = Päivitetään { $time } kuluttua
playing-countdown-paused = Päivitetään { $time } kuluttua (keskeytetty)
playing-when-closed = Päivitetään, kun soitin suljetaan
playing-skips-ahead = Hyppää jakson { $episode } yli
playing-updated = Päivitetty
playing-cancelled = Tämän jakson seuranta on keskeytetty
update-button =
    { $kind ->
        [pause] Keskeytä seuranta
        [resume] Jatka seurantaa
        [now] Päivitä nyt
        [cancel] Peruuta
        [update] Päivitä
       *[anyway] Päivitä silti
    }
playing-watched = katsottu { $count }
playing-unknown-title = Tuntematon nimi
playing-parsed-episode = { $title } · jakso { $episode }
playing-has-episodes =
    { $count ->
        [one] Sarjassa { $title } on { $count } jakso
       *[other] Sarjassa { $title } on { $count } jaksoa
    }
playing-not-recognized = Ei tunnistettu
playing-link-remember = Yhdistä ja muista
playing-link = Yhdistä animeen…
playing-wrong-anime = Väärä anime?
playing-checking-seasons = Tarkistetaan kausia…
playing-check-failed = Kausia ei voitu tarkistaa
playing-numbering-question = { $title }, jakso { $episode }?
playing-review-branch = Kaudet haarautuvat
playing-review-unknown-count = Jaksomäärä tuntematon
playing-review-no-fit = Mikään kausi ei sovi
playing-review-ambiguous = Epäselvää, mikä kausi
playing-review = Tarkista…
playing-yes = Kyllä
playing-yes-tip = Käytä ja muista tämä numerointi
playing-numbering-failed = Numerointia ei voitu tallentaa: { $error }
playing-dismiss = Ohita
matched-title = Nimi { $title }
matched-your-title = Oma nimesi { $title }
matched-title-year = Nimi ja vuosi { $title }
matched-service-title = Palvelun { $service } nimi { $title }
matched-relations = Relaatiotiedosto ({ $title } #{ $episode })
matched-numbering = Oma numerointisi ({ $title } #{ $episode })
matched-numbering-once = Ehdotettu numerointi, kerran ({ $title } #{ $episode })
matched-manual = Itse valittu
playing-matched-by = Tunnistettu
playing-file = Tiedosto
playing-window = Ikkuna
playing-player = Soitin

## Library

library-folder = Kansio
library-column-name = Nimi
library-column-anime = Anime
library-column-episode = Jakso
library-column-type = Tyyppi
library-column-size = Koko
library-column-modified = Muutettu
library-numbering = Jaksonumerointi...
library-link = Yhdistä animeen...
library-rename = Nimeä uudelleen...
library-delete = Poista...
library-reading = Luetaan kansioita...
library-nothing = Täällä ei ole mitään
library-nothing-line = Kirjastokansiot ovat tyhjiä.
library-trash-title = Siirretäänkö { $name } roskakoriin?
library-numbering-button = Numerointi...
library-match = Tunnista...
library-files =
    { $count ->
        [one] { $count } tiedosto
       *[other] { $count } tiedostoa
    }
library-ep = Jakso { $episodes }
library-ep-files = Jaksot { $episodes } · { $count } tiedostoa
library-no-videos = Videoita ei löytynyt
library-no-videos-line = Kirjastokansioissa ei ole videotiedostoja, joita Shiori osaa lukea.
library-add-folder = Lisää kansio...
library-no-folders-title = Ei vielä kansioita
library-no-folders-line = Lisää kansiot, joissa säilytät animea.
library-matched-so-far = { $known }/{ $files } tunnistettu tähän mennessä
library-matched = { $known }/{ $files } tunnistettu
library-need-match = { $count } tunnistamatta
library-by-anime = Animeittain
library-files-view = Tiedostot
library-rescan = Lue kansiot uudelleen

## Inspector

inspector-date-placeholder = VVVV-KK-PP
inspector-note-placeholder = Lisää muistiinpano…
inspector-folder-placeholder = Tämän animen tiedostojen kansio
inspector-title-placeholder = Palvelun nimen sijaan näytettävä nimi
inspector-bad-episodes = Anna jaksojen määrä väliltä 0–{ $max }.
inspector-bad-rewatched = Anna uusintakatselujen määrä.
inspector-bad-date = "{ $text }" ei ole päivämäärä (VVVV-KK-PP).
inspector-select-folder = Valitse kansio
bulk-none-in-list = Yksikään ei ole listallasi
bulk-all = Kaikki: { $status }
bulk-some-in-list = { $count }/{ $total } listallasi
bulk-different = Eri tiloja
bulk-selected = { $count } valittu
bulk-stop-rewatching = Lopeta { $count } uusintakatselua
undo-stopped-rewatching = { $count } animen uusintakatselu lopetettu
bulk-remove = Poista { $count } listalta
inspector-score = Arvosana
bulk-keep-score = Säilytä kunkin oma
inspector-rewatching = Uusinta
bulk-note-partial = Tilan valinta lisää ne, jotka eivät ole listallasi. Arvosana ja poisto koskevat listalla olevia.
bulk-note-all = Muutokset koskevat kaikkia ja kumoutuvat yhtenä.
up-next-add = Lisää: { $status }
up-next = Seuraavaksi
up-next-show = Näytä
up-next-dismiss = Älä ehdota uudelleen
score-clear = Poista arvosana
score-set = Aseta: { $score }
inspector-add-to-list = Lisää listallesi
inspector-today = Tänään
inspector-rewatch-now = Nyt
inspector-rewatch-now-tip = Katson uudelleen parhaillaan
inspector-play-episode = Toista jakso { $episode }
inspector-saved = Tallennettu
inspector-episodes = Jaksot
inspector-started = Aloitettu
inspector-completed = Lopetettu
inspector-notes = Muistio
inspector-open-on = Avaa palvelussa { $service }
inspector-tile-episodes = jaksoa
inspector-tile-each = kukin
inspector-tile-average = keskiarvo
inspector-tags = Tunnisteet
inspector-genres = Lajityypit
inspector-synopsis = Juoni
inspector-show-less = Näytä vähemmän
inspector-show-more = Näytä enemmän
inspector-with = mukana { $names }
inspector-with-more = mukana { $names } +{ $count }
inspector-made-by = Tekijät
inspector-aka = Myös nimellä
inspector-linked = Yhdistetyt: { $titles }
inspector-numbered-with = Numeroitu { $count } animen kanssa
inspector-synonyms = Vaihtoehtoiset nimet, yksi per rivi
inspector-browse = Selaa...
inspector-display-title = Näytettävä nimi
inspector-next-airing = Jakso { $episode } { $when }
inspector-empty = Valitse anime nähdäksesi sen tässä.
inspector-now-playing = Toistossa

## Where the list lives

error-open-list = Listaa ei voitu avata: { $error }
error-reach = Palvelua { $service } ei tavoitettu: { $error }
location-using = Käytetään { $service }-listaasi.
error-remove-token = Tunnistetta ei voitu poistaa: { $error }
location-signed-out = Kirjauduttu ulos palvelusta { $service }.
location-now-local = Listasi säilytetään nyt tällä tietokoneella.
error-backup = Listasta ei voitu tehdä varmuuskopiota: { $error }
location-uploading = Lähetetään tämän tietokoneen listaa...
error-read-local = Tämän tietokoneen listaa ei voitu lukea: { $error }
location-uploaded = Lähetetään palveluun { $service }: { $added } uutta, { $updated } päivitetty.
location-not-on-one = Ei palvelussa { $service }: { $title }.
location-not-on-many = { $count } animea ei ole palvelussa { $service }.
location-backed-up = Listasta tehty varmuuskopio
location-saved = { $what }: { $file }.
error-save-first = Listaa ei voitu ensin tallentaa: { $error }
location-restored = Lista palautettu tiedostosta { $file }.
error-restore = Palautus epäonnistui: { $error }
location-data-current = Animetiedot ovat ajan tasalla.
location-refreshing = Päivitetään { $count } animea...
location-refreshed = { $count } animea päivitetty.
error-refresh = Animetietoja ei voitu päivittää: { $error }
backup-never = Ei vielä varmuuskopioitu
backup-today = Varmuuskopioitu tänään
backup-yesterday = Varmuuskopioitu eilen
backup-on = Varmuuskopioitu { $date }{ $year }
location-ask-where = Missä listasi säilytetään?
location-no-account = Tiliä ei tarvita
location-in-anilist = AniList-tililläni
location-synced-anilist = Synkronoidaan AniListin kanssa
location-in-mal = MyAnimeList-tililläni
location-synced-mal = Synkronoidaan MyAnimeListin kanssa
location-start-local = Aloita paikallinen lista
location-on-service = palvelussa { $service }
location-copy = Kopioi listani
location-copy-hint = { $service }-listasi sellaisenaan
location-start-empty = Aloita tyhjästä
location-start-empty-hint = Lisää animea sitä mukaa
location-ask-local = Käytetäänkö tämän tietokoneen listaa?
location-use-local = Käytä tätä tietokonetta
location-stays = { $service }-listasi pysyy ennallaan
location-ask-other-account = Vaihdetaanko toiselle tilillesi?
location-ask-switch = Vaihdetaanko palvelua?
location-signed-in = kirjautunut
location-not-signed-in = ei kirjautunut
location-use = Käytä palvelua { $service }
location-switch-hint = { $service }-listasi pysyy ennallaan. Kirjastolinkit, numeroinnit ja historia säilytetään palvelukohtaisesti.
location-upload-hint = Lisää sen, mitä palvelusta { $service } puuttuu. Ei poista mitään.
location-upload-hint-left-out =
    Lisää sen, mitä palvelusta { $service } puuttuu. { $count ->
        [one] 1 anime ei ole palvelussa { $service } ja jää tänne.
       *[other] { $count } animea ei ole palvelussa { $service } ja ne jäävät tänne.
    }
location-on-this-computer = tällä tietokoneella
location-can-go = voi siirtää palveluun { $service }
location-switch-back = Voit vaihtaa takaisin milloin tahansa
location-upload-mine = Lähetä listani
location-just-use = Käytä vain palvelua { $service }
location-keep-apart = Pidä tämän tietokoneen lista erillään
location-sign-in-first = Kirjaudu ja lähetä sitten asetuksista
location-ask-account = Käytetäänkö { $service }-tiliäsi?
location-local-empty = Tämän tietokoneen lista on tyhjä.
location-ask-upload = Lähetetäänkö tämän tietokoneen lista?
location-your-account = tilisi
location-upload = Lähetä

## Settings

settings-section =
    { $section ->
        [accounts] Tilit
        [library] Kirjasto
        [application] Sovellus
        [players] Mediasoittimet
        [update] Listan päivitys
        [recognition] Tunnistus
       *[advanced] Lisäasetukset
    }
settings-token-placeholder = Liitä AniListin antama tunniste
settings-password-placeholder = Salasana (ennallaan)
settings-filter-players = Suodata soittimia
settings-host = Palvelin
settings-port = Portti
settings-username = Käyttäjänimi
settings-bad-interval = Anna tunnistusväli 1–3600 sekuntia.
settings-bad-delay = Anna viive väliltä { $min }–{ $max } sekuntia.
settings-bad-port = Anna välityspalvelimen portti väliltä 0–65535.
settings-whose-list = Kenen AniList-lista?
settings-restore = Palauta
settings-restore-title = Palautetaanko { $file }?
settings-restore-detail = Nykyinen listasi tallennetaan ensin, joten voit palata siihen.
settings-version = Käytössäsi on Shiori { $current }.
settings-version-new = Käytössäsi on Shiori { $current }. Versio { $version } on julkaistu.
settings-detect = Tunnista, mitä katson
settings-players-on = { $on }/{ $total } käytössä
settings-players = Soittimet
settings-browsers = Selaimet
settings-streaming-tip = Tunnista suoratoistosivustot selaimissa
settings-title-links = Nimilinkit
settings-nothing-linked = Ei vielä linkkejä
settings-numbering = Jaksonumerointi
settings-nothing-remembered = Ei vielä muistettuja
settings-your-list = Listasi
settings-backup-weekly = Viikoittain · 4 viimeisintä säilytetään
settings-backup-off = Viikoittaiset varmuuskopiot eivät ole käytössä
settings-backups = Varmuuskopiot
settings-backup-tip = Varmuuskopioi viikoittain
settings-backup-now = Varmuuskopioi nyt...
settings-restore-button = Palauta...
settings-move-list = Siirrä listasi
settings-import = Tuo
settings-public-list = Julkinen AniList-lista
settings-export = Vie
settings-signed-in = Kirjautunut
settings-sign-in-browser = Kirjaudu selaimen kautta
settings-sign-in-token = Valtuuta ja liitä sitten AniListin näyttämä tunniste
settings-sync = Synkronointi
settings-sign-out = Kirjaudu ulos
settings-sign-in-again = Kirjaudu uudelleen
settings-authorize = Valtuuta
settings-account = { $service }-tili
settings-local-list = Tämän tietokoneen lista
settings-upload-hint = Lisää se { $service }-listaasi
settings-folders = Animekansiot
settings-titles-in = Nimet kielellä
settings-romaji = Romaji
settings-english = Englanti
settings-native = Alkuperäinen
settings-language = Kieli
settings-language-system = Järjestelmän
settings-color-scheme = Värimaailma
settings-system = Järjestelmän
settings-light = Vaalea
settings-dark = Tumma
settings-notifications = Ilmoitukset
settings-notify-episodes = Kerro, kun katsomastani animesta julkaistaan uusi jakso
settings-updates = Päivitykset
settings-notify-updates = Kerro, kun Shiorista on uusi versio
settings-update-list = Päivitä listani
settings-after-delay = Viiveen jälkeen
settings-on-close = Kun soitin suljetaan
settings-wait = Odota
settings-seconds-first = sekuntia ensin
settings-pause = Keskeytä odotus, kun soitin on taustalla
settings-library-only = Päivitä vain kirjastokansioideni tiedostoista
settings-proxy = Välityspalvelin
settings-use-proxy = Käytä välityspalvelinta

search-placeholder = Nimi

## Numbering errors

numbering-error-empty = Ota mukaan vähintään yksi anime.
numbering-error-root = Anime, josta numerointi tehtiin, täytyy pitää mukana.
numbering-error-twice = { $title } on mukana kahdesti.
numbering-error-backwards = { $title }: ensimmäinen numero on suurempi kuin viimeinen.
numbering-error-too-long = { $title }: { $numbers } numeroa, mutta jaksoja on vain { $count }.
numbering-error-overlap = { $first } ja { $second } menevät päällekkäin.
numbering-error-other = { $title } kuuluu jo toiseen muistettuun numerointiin. Unohda se ensin.

long-date = { $weekday } { $day }.{ $month }.
settings-language-restart = Osa tekstikenttien vihjeistä ja ilmoitusalueen valikko vaihtuu, kun Shiori käynnistetään uudelleen.

## Small words between controls

inspector-times-before = kertaa aiemmin
numbering-to = –
settings-every = joka
settings-seconds-short = s

home-find = Etsi jakso { $episode }
home-missing = Jakso { $episode } puuttuu
home-find-tip = Etsi jakso { $episode } kansioistasi ja toista se, jos se löytyy
list-ready = Toistettavissa
list-mark = Merkitse jakso { $episode } katsotuksi
list-edit = Muokkaa listatietoja
link-file-only = Yhdistä vain tämä tiedosto
link-forget-file = Unohda tiedoston yhdistäminen
history-manual = Käsin
history-player = Seuranta ({ $player })
history-redo = Tee uudelleen

## Seasonal charts

seasons = Kaudet
season-wide = Leveä
season-shortlist = Valinnat
season-maybe = Ehkä
season-browse = Muut sarjat
season-filters = Suodattimet
season-genres = Genret · Valitse yhdellä napsautuksella, sulje pois kahdella
season-new = Uudet sarjat
season-sequels = Jatko-osat
season-followed = Edellinen kausi katsottu
season-popular = Suosio
season-trending = Nousussa
season-average = Keskiarvo
season-premiere = Ensi-ilta
season-favorites = Suosikit
season-library = Listalla
season-unknown = Päivä avoinna
season-any-series = Kaikki sarjat
season-any-list = Kaikki listatilat

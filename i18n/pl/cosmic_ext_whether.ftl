## General / status
default-heading = Pogoda
loading = Ładowanie danych pogodowych...
fetch-error = Nie udało się pobrać pogody: {$error}
stale-data = Pokazuje wcześniej pobrane dane (aktualizacja nieudana)
no-location = Brak ustawionego położenia

## Setup & search
setup-title = Ustal swoje położenie
search-placeholder = Wyszukaj miasto...
search-button = Szukaj
searching = Szukanie...
no-results = Nie znaleziono wyników
search-error = Wyszukiwanie nieudane: {$error}

## Manage locations
manage-locations = Zarządzaj Położeniami
no-saved-locations = Brak zapisanych położeń

## Current card - hero
label-wind = Wiatr
label-precipitation = Opady
label-humidity = Wilgotność
label-aqi = AQI
label-uv = UV
feels-like = Odczuwalnie {$temp}
gusting-to = w porywach do {$gust}

## Current card - "More" expander
label-more = Więcej
label-less = Mniej
label-dew-point = Punkt rosy
label-pressure = Ciśnienie
label-air-quality = Jakość powietrza
label-ozone = Ozon

## Forecast (hourly / daily)
label-sunrise = Wschód słońca
label-sunset = Zachód słońca

## Alerts
alerts-unavailable = Ostrzeżenia niedostępne
alerts-national = { $count ->
    [one] 1 ostrzeżenie ogólnokrajowe, nie można określić twojej jednostki terytorialnej
    [few] { $count } ostrzeżenia ogólnokrajowe, nie można określić twojej jednostki terytorialnej
    *[other] { $count } ostrzeżeń ogólnokrajowych, nie można określić twojej jednostki terytorialnej
}
alert-until = Przez { $time }
alert-full-description = Pełny opis
# MeteoAlarm hazard types, used as the alert title. Name the hazard only: no "warning", no colour.
alert-kind-wind = Wiatr
alert-kind-snow-ice = Śnieg i lód
alert-kind-thunderstorm = Burze z piorunami
alert-kind-fog = Mgła
alert-kind-high-temperature = Wysokie temperatury
alert-kind-low-temperature = Niskie temperatury
alert-kind-coastal-event = Zjawiska przybrzeżne
alert-kind-forest-fire = Pożary lasów
alert-kind-avalanche = Lawiny
alert-kind-rain = Deszcz
alert-kind-flooding = Zagrożenie powodziowe
alert-kind-rain-flood = Deszcze i podtopienia

## Footer
# `$minutes` is a number, so a plural selector works here if your language needs one.
# Categories are per-language: English has only one/other, Polish adds few/many.
# If a plural selector is used, one variant must be the default, marked `*` - normally *[other].
updated-ago = Zaktualizowano {$minutes} { $minutes ->
        [one] minutę
        [few] minuty
       *[other] minut
    } temu
updated-now = Zaktualizowano przed chwilą

## Reference - UV levels
uv-level-low = Niski
uv-level-moderate = Średni
uv-level-high = Wysoki
uv-level-very-high = Bardzo wysoki
uv-level-extreme = Ekstremalny

## Reference - AQI categories
aqi-cat-good = Dobrze
aqi-cat-moderate = Średnio
aqi-cat-unhealthy-sensitive = Niezdrowo dla wrażliwych grup
aqi-cat-unhealthy = Niezdrowo
aqi-cat-very-unhealthy = Bardzo niezdrowo
aqi-cat-hazardous = Niebezpiecznie
aqi-cat-fair = Umiarkowanie
aqi-cat-poor = Słabo
aqi-cat-very-poor = Bardzo słabo
aqi-cat-extremely-poor = Ekstremalnie słabo

## Reference - weather conditions
condition-clear-sky = Bezchmurne niebo
condition-mainly-clear = W większości bezchmurnie
condition-partly-cloudy = Częściowe zachmurzenie
condition-overcast = Zachmurzenie
condition-fog = Mgła
condition-drizzle = Mżawka
condition-freezing-drizzle = Marznąca mżawka
condition-rain = Deszcz
condition-freezing-rain = Marznący deszcz
condition-snow = Śnieg
condition-snow-grains = Ziarenka śniegu
condition-rain-showers = Przelotny deszcz
condition-snow-showers = Przelotny śnieg
condition-thunderstorm = Burza
condition-thunderstorm-hail = Burza z gradem
condition-unknown = Nieznane

## Reference - compass directions
## ABBREVIATIONS, not words. Use your locale's conventional short form
## (Swedish NE = "NO", not "Nordost")
## These render inline in the wind line of a 360px popup so should be short
compass-n = pn.
compass-ne = pn.-wsch.
compass-e = wsch.
compass-se = pd.-wsch.
compass-s = pd.
compass-sw = pd.-zach.
compass-w = zach.
compass-nw = pn.-zach.

## Reference - weekdays
weekday-monday = Poniedziałek
weekday-tuesday = Wtorek
weekday-wednesday = Środa
weekday-thursday = Czwartek
weekday-friday = Piątek
weekday-saturday = Sobota
weekday-sunday = Niedziela

## Reference - relative day labels
day-today = Dzisiaj
day-this-afternoon = Popołudniu
day-tonight = Wieczorem
day-overnight = W nocy

# Hourly strip; "Now" heads the current hour's column
hourly-now = Teraz
# 12-hour clock markers. Keep short — these render in a six-column strip.
time-am = AM
time-pm = PM

##About
app-title = Whether
about = O aplecie
about-summary = Dane z Open-Meteo, NWS & JMA
about-summary-2 = poprzez weathervane
about-homepage = Strona domowa
about-issues = Zgłoś problem
# TODO: Translate English stubs
about-meteoalarm = European alerts: meteoalarm.org

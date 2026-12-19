## General / status
default-heading = Időjárás
loading = Időjárási adatok betöltése...
fetch-error = Nem sikerült lekérni az időjárást: {$error}
stale-data = Gyorsítótárazott adatok megjelenítése (a frissítés sikertelen)
no-location = Nincs hely megadva

## Setup & search
setup-title = Hely beállítása
search-placeholder = Város keresése...
search-button = Keresés
searching = Keresés...
no-results = Nincs találat
search-error = A keresés sikertelen: {$error}

## Manage locations
manage-locations = Helyek kezelése
no-saved-locations = Nincsenek mentett helyek

## Current card - hero
label-wind = Szél
label-precipitation = Csapadék
label-humidity = Páratartalom
label-aqi = AQI
label-uv = UV
feels-like = Hőérzet: {$temp}
gusting-to = lökésekben {$gust}

## Current card - "More" expander
label-more = Több
label-less = Kevesebb
label-dew-point = Harmatpont
label-pressure = Légnyomás
label-air-quality = Levegőminőség
label-ozone = Ózon

## Forecast (hourly / daily)
label-sunrise = Napkelte
label-sunset = Napnyugta

## Alerts
alerts-unavailable = Riasztások nem érhetők el
alerts-national = { $count ->
    [one] 1 országos riasztás, a területe nem határozható meg
   *[other] { $count } országos riasztás, a területe nem határozható meg
}
alert-until = Érvényes eddig: { $time }
alert-full-description = Teljes leírás
# MeteoAlarm hazard types, used as the alert title. Name the hazard only: no "warning", no colour.
alert-kind-wind = Szél
alert-kind-snow-ice = Hó és jég
alert-kind-thunderstorm = Zivatarok
alert-kind-fog = Köd
alert-kind-high-temperature = Magas hőmérséklet
alert-kind-low-temperature = Alacsony hőmérséklet
alert-kind-coastal-event = Parti jelenség
alert-kind-forest-fire = Erdőtűz
alert-kind-avalanche = Lavina
alert-kind-rain = Eső
alert-kind-flooding = Árvíz
alert-kind-rain-flood = Eső és árvíz

## Footer
# `$minutes` is a number, so a plural selector works here if your language needs one.
# Categories are per-language: English has only one/other, Polish adds few/many.
# If a plural selector is used, one variant must be the default, marked `*` - normally *[other].
updated-ago = Frissítve {$minutes} perce
updated-now = Épp most frissítve

## Reference - UV levels
uv-level-low = Alacsony
uv-level-moderate = Mérsékelt
uv-level-high = Magas
uv-level-very-high = Nagyon magas
uv-level-extreme = Extrém

## Reference - AQI categories
aqi-cat-good = Jó
aqi-cat-moderate = Mérsékelt
aqi-cat-unhealthy-sensitive = Érzékeny csoportokra egészségtelen
aqi-cat-unhealthy = Egészségtelen
aqi-cat-very-unhealthy = Nagyon egészségtelen
aqi-cat-hazardous = Veszélyes
aqi-cat-fair = Megfelelő
aqi-cat-poor = Gyenge
aqi-cat-very-poor = Nagyon gyenge
aqi-cat-extremely-poor = Rendkívül gyenge

## Reference - weather conditions
condition-clear-sky = Derült égbolt
condition-mainly-clear = Többnyire derült
condition-partly-cloudy = Részben felhős
condition-overcast = Borult
condition-fog = Köd
condition-drizzle = Szitálás
condition-freezing-drizzle = Ónos szitálás
condition-rain = Eső
condition-freezing-rain = Ónos eső
condition-snow = Havazás
condition-snow-grains = Hódara
condition-rain-showers = Záporok
condition-snow-showers = Hózáporok
condition-thunderstorm = Zivatar
condition-thunderstorm-hail = Zivatar jégesővel
condition-unknown = Ismeretlen

## Reference - compass directions
## ABBREVIATIONS, not words. Use your locale's conventional short form
## (Swedish NE = "NO", not "Nordost")
## These render inline in the wind line of a 360px popup so should be short
compass-n = É
compass-ne = ÉK
compass-e = K
compass-se = DK
compass-s = D
compass-sw = DNy
compass-w = Ny
compass-nw = ÉNy

## Reference - weekdays
weekday-monday = Hétfő
weekday-tuesday = Kedd
weekday-wednesday = Szerda
weekday-thursday = Csütörtök
weekday-friday = Péntek
weekday-saturday = Szombat
weekday-sunday = Vasárnap

## Reference - relative day labels
day-today = Ma
day-this-afternoon = Ma délután
day-tonight = Ma este
day-overnight = Éjszaka

# Hourly strip; "Now" heads the current hour's column
hourly-now = Most
# 12-hour clock markers. Keep short — these render in a six-column strip.
time-am = de.
time-pm = du.

##About
app-title = Whether
about = Névjegy
about-summary = Adatok: Open-Meteo, NWS és JMA
about-summary-2 = a weathervane segítségével
about-homepage = Honlap
about-issues = Hiba jelentése
# TODO: Translate English stub
about-meteoalarm = European alerts: meteoalarm.org

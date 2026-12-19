## General / status
default-heading = Weather
loading = Loading weather data...
fetch-error = Could not fetch weather: {$error}
stale-data = Showing cached data (update failed)
no-location = No location set

## Setup & search
setup-title = Set Your Location
search-placeholder = Search for a city...
search-button = Search
searching = Searching...
no-results = No results found
search-error = Search failed: {$error}

## Manage locations
manage-locations = Manage Locations
no-saved-locations = No saved locations

## Current card - hero
label-wind = Wind
label-precipitation = Precipitation
label-humidity = Humidity
label-aqi = AQI
label-uv = UV
feels-like = Feels like {$temp}
gusting-to = gusting to {$gust}

## Current card - "More" expander
label-more = More
label-less = Less
label-dew-point = Dew point
label-pressure = Pressure
label-air-quality = Air quality
label-ozone = Ozone

## Forecast (hourly / daily)
label-sunrise = Sunrise
label-sunset = Sunset

## Alerts
alerts-unavailable = Alerts unavailable
alerts-national = { $count ->
    [one] 1 alert nationwide, your area could not be determined
    *[other] { $count } alerts nationwide, your area could not be determined
}
alert-until = Until { $time }
alert-full-description = Full description
# MeteoAlarm hazard types, used as the alert title. Name the hazard only: no "warning", no colour.
alert-kind-wind = Wind
alert-kind-snow-ice = Snow and ice
alert-kind-thunderstorm = Thunderstorms
alert-kind-fog = Fog
alert-kind-high-temperature = High temperatures
alert-kind-low-temperature = Low temperatures
alert-kind-coastal-event = Coastal event
alert-kind-forest-fire = Forest fire
alert-kind-avalanche = Avalanches
alert-kind-rain = Rain
alert-kind-flooding = Flooding
alert-kind-rain-flood = Rain and flooding

## Footer
# `$minutes` is a number, so a plural selector works here if your language needs one.
# Categories are per-language: English has only one/other, Polish adds few/many.
# If a plural selector is used, one variant must be the default, marked `*` - normally *[other].
updated-ago = Updated {$minutes} min ago
updated-now = Updated just now

## Reference - UV levels
uv-level-low = Low
uv-level-moderate = Moderate
uv-level-high = High
uv-level-very-high = Very High
uv-level-extreme = Extreme

## Reference - AQI categories
aqi-cat-good = Good
aqi-cat-moderate = Moderate
aqi-cat-unhealthy-sensitive = Unhealthy for Sensitive Groups
aqi-cat-unhealthy = Unhealthy
aqi-cat-very-unhealthy = Very Unhealthy
aqi-cat-hazardous = Hazardous
aqi-cat-fair = Fair
aqi-cat-poor = Poor
aqi-cat-very-poor = Very Poor
aqi-cat-extremely-poor = Extremely Poor

## Reference - weather conditions
condition-clear-sky = Clear sky
condition-mainly-clear = Mainly clear
condition-partly-cloudy = Partly cloudy
condition-overcast = Overcast
condition-fog = Fog
condition-drizzle = Drizzle
condition-freezing-drizzle = Freezing drizzle
condition-rain = Rain
condition-freezing-rain = Freezing rain
condition-snow = Snow
condition-snow-grains = Snow grains
condition-rain-showers = Rain showers
condition-snow-showers = Snow showers
condition-thunderstorm = Thunderstorm
condition-thunderstorm-hail = Thunderstorm with hail
condition-unknown = Unknown

## Reference - compass directions
## ABBREVIATIONS, not words. Use your locale's conventional short form
## (Swedish NE = "NO", not "Nordost")
## These render inline in the wind line of a 360px popup so should be short
compass-n = N
compass-ne = NE
compass-e = E
compass-se = SE
compass-s = S
compass-sw = SW
compass-w = W
compass-nw = NW

## Reference - weekdays
weekday-monday = Monday
weekday-tuesday = Tuesday
weekday-wednesday = Wednesday
weekday-thursday = Thursday
weekday-friday = Friday
weekday-saturday = Saturday
weekday-sunday = Sunday

## Reference - relative day labels
day-today = Today
day-this-afternoon = This Afternoon
day-tonight = Tonight
day-overnight = Overnight

# Hourly strip; "Now" heads the current hour's column
hourly-now = Now
# 12-hour clock markers. Keep short — these render in a six-column strip.
time-am = AM
time-pm = PM

##About
app-title = Whether
about = About
about-summary = Data from Open-Meteo, NWS & JMA
about-summary-2 = via weathervane
about-homepage = Homepage
about-issues = Report an issue
about-meteoalarm = European alerts: meteoalarm.org

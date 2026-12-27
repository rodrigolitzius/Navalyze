import { Temporal } from 'temporal-polyfill'
import { logout, secs_to_time_format, setup_timezone_select, time_format_to_secs } from './util'
import { Api } from './api'

const page = document.getElementById("layout")

let sidebar_html = await fetch("sidebar.html")
sidebar_html = await sidebar_html.text()

let popover_filter = await fetch("filter-popover.html")
popover_filter = await popover_filter.text()

let popover_settings = await fetch("settings-popover.html")
popover_settings = await popover_settings.text()

page.insertAdjacentHTML("afterbegin", sidebar_html)
page.insertAdjacentHTML("afterbegin", popover_filter)
page.insertAdjacentHTML("afterbegin", popover_settings)

document.getElementById("make-a-wrapped-link").hidden = !(localStorage.getItem("make_a_wrapped") == "true")

let start_time = localStorage.getItem("start_time")
let end_time = localStorage.getItem("end_time")

// ===== Active sidebar item =====
const current_page = window.location.pathname.split("/").pop() || "dashboard.html"
const parent_page = {
    "index.html": "dashboard.html",
    "artist.html": "artists.html",
    "album.html": "albums.html",
    "track.html": "tracks.html",
    "playlist.html": "playlists.html",
}
const active_href = parent_page[current_page] ?? current_page

document.querySelectorAll("#sidebar a.nav-link").forEach(function (link) {
    link.classList.toggle("active", link.getAttribute("href") === active_href)
})

const filter_active =
    localStorage.getItem("start_ts") !== null ||
    localStorage.getItem("end_ts") !== null ||
    localStorage.getItem("start_time") !== null ||
    localStorage.getItem("end_time") !== null ||
    (localStorage.getItem("weekdays") ?? "").includes("0")

if (filter_active) {
    document
        .querySelector('[popovertarget="global-filter"]')
        .classList.add("has-filter")
}

let start_datetime_input = document.querySelector("input#start-ts")
let end_datetime_input = document.querySelector("input#end-ts")

document.querySelector("#end-input-indicator").classList.add("inactive")

let next_datetime_input = start_datetime_input;
let weekdays = [true, true, true, true, true, true, true]
let artist_types = [false, false, false]

document.querySelectorAll(".mon, .tue, .wed, .thu, .fri, .sat, .sun").forEach(function (element) {
    let weekdays_ls = localStorage.getItem("weekdays")

    if (weekdays_ls != null) {
        weekdays_ls.split(",").forEach((day, i) => {
            weekdays[i] = (day == "1")
        })
    }

    let class_name = element.className

    if (class_name == "mon") {
        element.checked = weekdays[0]
    }

    if (class_name == "tue") {
        element.checked = weekdays[1]
    }

    if (class_name == "wed") {
        element.checked = weekdays[2]
    }

    if (class_name == "thu") {
        element.checked = weekdays[3]
    }

    if (class_name == "fri") {
        element.checked = weekdays[4]
    }

    if (class_name == "sat") {
        element.checked = weekdays[5]
    }

    if (class_name == "sun") {
        element.checked = weekdays[6]
    }

    element.addEventListener("change", function (event) {
        let checked = event.target.checked

        if (class_name == "mon") {
            weekdays[0] = checked
        }

        if (class_name == "tue") {
            weekdays[1] = checked
        }

        if (class_name == "wed") {
            weekdays[2] = checked
        }

        if (class_name == "thu") {
            weekdays[3] = checked
        }

        if (class_name == "fri") {
            weekdays[4] = checked
        }

        if (class_name == "sat") {
            weekdays[5] = checked
        }

        if (class_name == "sun") {
            weekdays[6] = checked
        }
    })
})

document.querySelectorAll("input#start-time, input#end-time").forEach(function (element) {
    if (element.id == "start-time" && start_time != null) {
        element.value = secs_to_time_format(start_time)
    }

    if (element.id == "end-time" && end_time != null) {
        element.value = secs_to_time_format(end_time)
    }

    element.addEventListener("change", function (event) {
        if (element.id == "start-time") {
            start_time = time_format_to_secs(event.target.value)
        }

        if (element.id == "end-time") {
            end_time = time_format_to_secs(event.target.value)
        }
    })
})

document.querySelectorAll("input#start-ts, input#end-ts").forEach(function (element) {
    let timezone = localStorage.getItem("timezone")
    let start_ts = localStorage.getItem("start_ts")
    let end_ts = localStorage.getItem("end_ts")

    if (element.id == "start-ts" && start_ts != null) {
        let date = Temporal.Instant.fromEpochMilliseconds(start_ts * 1000).toZonedDateTimeISO(timezone)
        element.value = date.toString().slice(0, 16)
    }

    if (element.id == "end-ts" && end_ts != null) {
        let date = Temporal.Instant.fromEpochMilliseconds(end_ts * 1000).toZonedDateTimeISO(timezone)
        element.value = date.toString().slice(0, 16)
    }
})

document.querySelectorAll("button#ts-set-time").forEach(function (button) {
    button.addEventListener("click", function () {
        if (next_datetime_input == null) {
            return
        }

        let now = Temporal.Now.zonedDateTimeISO(localStorage.getItem("timezone"))

        let button_class = button.className

        let new_time = null

        // ===== Relative time =====
        if (button_class == "ts-set-now") {
            new_time = now
        }

        if (button_class == "ts-set-last-day") {
            new_time = now.subtract({days: 1})
        }

        if (button_class == "ts-set-last-week") {
            new_time = now.subtract({weeks: 1})
        }

        if (button_class == "ts-set-last-month") {
            new_time = now.subtract({months: 1})
        }

        if (button_class == "ts-set-last-year") {
            new_time = now.subtract({years: 1})
        }

        // Current time
        if (button_class == "ts-set-this-day") {
            new_time = now.startOfDay()
        }

        if (button_class == "ts-set-this-month") {
            new_time = now.with({ day: 1 }).startOfDay()
        }

        if (button_class == "ts-set-this-year") {
            new_time = now.with({year: now.year, month: 1, day: 1}).startOfDay()
        }

        // ===== Absolute Time ======
        if (button_class == "ts-set-january") {
            new_time = now.with({month: 1, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-february") {
            new_time = now.with({month: 2, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-march") {
            new_time = now.with({month: 3, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-april") {
            new_time = now.with({month: 4, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-may") {
            new_time = now.with({month: 5, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-june") {
            new_time = now.with({month: 6, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-july") {
            new_time = now.with({month: 7, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-august") {
            new_time = now.with({month: 8, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-september") {
            new_time = now.with({month: 9, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-october") {
            new_time = now.with({month: 10, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-november") {
            new_time = now.with({month: 11, day: 1, hour: 0, minute: 0, second: 0})
        }

        if (button_class == "ts-set-december") {
            new_time = now.with({month: 12, day: 1, hour: 0, minute: 0, second: 0})
        }

        // Clear
        if (button_class == "ts-set-clear") {
            new_time = ""
        }


        if (new_time != null) {
            next_datetime_input.value = new_time.toString().slice(0, 16)

            if (next_datetime_input == start_datetime_input) {
                next_datetime_input = end_datetime_input
                document.querySelector("#end-input-indicator").classList.remove("inactive")
                document.querySelector("#start-input-indicator").classList.add("inactive")
            }

            else {
                next_datetime_input = start_datetime_input
                document.querySelector("#end-input-indicator").classList.add("inactive")
                document.querySelector("#start-input-indicator").classList.remove("inactive")
            }
        }
    })
})

document.querySelectorAll("input#artist-type-artist, input#artist-type-album, input#artist-type-composer").forEach(function (element) {
    let artist_types_ls = localStorage.getItem("artist-types")

    if (artist_types_ls != null) {
        artist_types_ls.split(",").forEach((artist, i) => {
            artist_types[i] = (artist == "1")
        })
    }

    let id = element.id

    if (id == "artist-type-artist") {
        element.checked = artist_types[0]
    }

    if (id == "artist-type-album") {
        element.checked = artist_types[1]
    }

    if (id == "artist-type-composer") {
        element.checked = artist_types[2]
    }

    element.addEventListener("change", function (event) {
        let checked = event.target.checked

        if (id == "artist-type-artist") {
            artist_types[0] = checked
        }

        if (id == "artist-type-album") {
            artist_types[1] = checked
        }

        if (id == "artist-type-composer") {
            artist_types[2] = checked
        }

        localStorage.setItem(
            "artist-types",
            artist_types.map((v) => v ? "1" : "0").join(",")
        )
    })
})

document.getElementById("submit-filter").addEventListener("click", function () {
    let timezone = localStorage.getItem("timezone")

    let start_string = document.getElementById("start-ts").value
    let end_string = document.getElementById("end-ts").value

    console.log(start_string, end_string)

    if (start_string == "") {
        localStorage.removeItem("start_ts")
    } else if (start_string != null) {
        let start_ts = Math.floor(Temporal.PlainDateTime.from(start_string.slice(0, 16)).toZonedDateTime(timezone).epochMilliseconds / 1000)
        localStorage.setItem("start_ts", start_ts)
    }

    if (end_string == "") {
        localStorage.removeItem("end_ts")

    } else if (end_string != null) {
        let end_ts = Math.floor(Temporal.PlainDateTime.from(end_string.slice(0, 16)).toZonedDateTime(timezone).epochMilliseconds / 1000)
        localStorage.setItem("end_ts", end_ts)
    }

    if (Number.isFinite(start_time)) {
        localStorage.setItem("start_time", start_time)
    }

    if (Number.isFinite(end_time)) {
        localStorage.setItem("end_time", end_time)
    }

    let weekdays_arr = new Array
    weekdays.forEach((bool, i) => {
        if (bool) {
            weekdays_arr.push("1")
        } else {
            weekdays_arr.push("0")
        }
    })

    localStorage.setItem("weekdays", weekdays_arr)

    window.location.reload()
})

document.getElementById("clear-filter").addEventListener("click", function () {
    localStorage.removeItem("start_ts")
    localStorage.removeItem("end_ts")
    localStorage.removeItem("start_time")
    localStorage.removeItem("end_time")
    localStorage.removeItem("weekdays")

    window.location.reload()
})

document.getElementById("logout-btn").addEventListener("click", async function () {
    let api = new Api()

    try {
        let logout_response = await api.logout()
        if (!logout_response.ok) {
            throw new Error()
        }
    } catch {
        alert("Logout failed. Your session might not have been fully deleted from the server")
    }

    logout()

    window.location.replace("login.html")
})

setup_timezone_select(document.querySelector(".timezone select"))

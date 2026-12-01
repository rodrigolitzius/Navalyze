import { Api } from "./api.js"
import { build_link_list, artist_link, album_link, track_link } from "./html.js";
import { load_nav_buttons, get_page } from "./load-page-change.js"
import { load_images } from "./util.js";

let api = new Api()

load_nav_buttons(document.querySelector("#nav-buttons"), "recent.html")
let [page_start, page_end] = get_page()

let recent = await api.get_recently_played(page_end-page_start, page_start)
recent = await recent.json()

let recent_html = document.querySelector("#tracks-list")
let images = new Array()

for (const song of recent) {
    let played_date = new Date(song.timestamp * 1000)
    let played_date_string = played_date
        .toLocaleString(undefined, { timeZone: localStorage.getItem("timezone") })

    recent_html.insertAdjacentHTML("beforeend",
        `<a href="${track_link(song.id)}" id="track-entry">
            <div class="track-entry">
                <div class="img-container">
                    <img class="track-img">
                </div>
                <div class="track-contents">
                    <p class="track-title">${song.title}</p>
                    <div class="track-artist link-list"></div>
                    <div class="track-album link-list"></div>
                    <div class="track-time">
                        <p>${played_date_string}</p>
                    </div>
                </div>
            </div>
        </a>`
    )

    images.push({id: song.id, size: 400, container: recent_html.lastElementChild})

    for (const artist of song.artists) {
        build_link_list(
            recent_html.lastElementChild.querySelector(".track-artist"),
            artist.name,
            artist_link(artist.id),
        )
    }

    build_link_list(
        recent_html.lastElementChild.querySelector(".track-album"),
        song.album,
        album_link(song.album_id),
    )
}

load_images(api, images)

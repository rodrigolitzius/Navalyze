import { Api } from "./api.js"
import { build_configurable_graph, build_content_stats, GraphDataSource, track_link } from "./html.js";
import { format_hours, load_images } from "./util.js";
import { CeriousScroll } from '@ceriousdevtech/cerious-scroll';

const api = new Api()

let playlist_id = new URLSearchParams(window.location.search).get("id");

let playlist = await api.get_playlist(playlist_id)
playlist = await playlist.json()

document.title = playlist.name

let header = document.getElementById("img-header")
load_images(api, [{ id: playlist_id, size: 700, container: header }])

let content = header.querySelector(".content")

content.querySelector(".title").textContent = playlist.name

build_content_stats(content.querySelector(".content-stats"), [
    { label: "Plays", value: `${playlist.plays}` },
    { label: "Time played", value: format_hours(playlist.played_hours) },
])

let graph_element = document.getElementById("graph")

build_configurable_graph(
    graph_element.querySelector("canvas"),
    graph_element.querySelector(".graph-type-selection"),
    new class extends GraphDataSource {
        async daily()    { return {[playlist.name]: await api.get_playlist_graph(playlist_id, 48, "daily").then((v) => v.json())} }
        async weekly()   { return {[playlist.name]: await api.get_playlist_graph(playlist_id, 7, "weekly").then((v) => v.json())} }
        async all_time() { return {[playlist.name]: await api.get_playlist_graph(playlist_id, 50, "all_time").then((v) => v.json())} }
        async hourly()   { return {[playlist.name]: await api.get_playlist_graph(playlist_id, 48, "hourly").then((v) => v.json())} }
        async monthly()  { return {[playlist.name]: await api.get_playlist_graph(playlist_id, 12, "monthly").then((v) => v.json())} }
        async yearly()   { return {[playlist.name]: await api.get_playlist_graph(playlist_id, 0, "yearly").then((v) => v.json())} }
    }
)

let track_list = document.getElementById("track-list")
let max = Math.max(...playlist.tracks.map(item => item.stats.played_hours))

const data = playlist.tracks.map((element, index) => ({
    id: element.id,
    name: element.name,
    plays: element.stats.plays,
    played_hours: element.stats.played_hours,
    ratio: element.stats.played_hours/max
}))

function render() {
    scroller.renderViewport(
        track_list.clientHeight,
        track_list,
        (index, element) => {
            element.innerHTML =
            `<div class="track" style="--ratio: ${data[index].ratio};">
                <div class="left">
                    <a class="track-title" href="${track_link(data[index].id)}">${data[index].name}</a>
                    <p class="track-time" title="${data[index].plays} plays">${format_hours(data[index].played_hours)}</p>
                </div>
                <span class="track-bar"</span>
            </div>`;
        }
    )
}

let scroller = new CeriousScroll(track_list, playlist.tracks.length, {onScroll: render})
render()

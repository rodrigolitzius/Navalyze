function local_storage_weekdays_to_string(weekdays) {
    let weekdays_string = new Array
    weekdays.split(",").forEach((day, i) => {
        if (day == "1") {
            weekdays_string.push(`${i}`)
        }
    })
    return weekdays_string.join(",")
}

function local_storage_artist_types_to_string(artist_types) {
    if (!artist_types) {
        return null
    }
    return artist_types.split(",").map((artist, i) => {
        if (artist != "1") { return }
        if (i == 0) { return "artist" }
        else if (i == 1) { return "album" }
        else if (i == 2) { return "composer" }
    }).join(",")
}

class Api {
    new_request(endpoint, params) {
        const token = localStorage.getItem("token")

        const start_ts = localStorage.getItem("start_ts") ?? 0
        const end_ts = localStorage.getItem("end_ts") ?? 9999999999
        const start_time = localStorage.getItem("start_time") ?? 0
        const end_time = localStorage.getItem("end_time") ?? 86399
        const timezone = localStorage.getItem("timezone") ?? ""
        const weekdays = localStorage.getItem("weekdays") ?? "1,1,1,1,1,1,1"

        let weekdays_string = local_storage_weekdays_to_string(weekdays)

        const default_params = new URLSearchParams({
            ...params,
            "a": start_ts,
            "b": end_ts,
            "start_time": start_time,
            "end_time": end_time,
            "tz": timezone,
            "weekdays": weekdays_string
        })

        var request = new Request(`/api/${endpoint}?${default_params}`, {
            headers: { "Authorization": token },

        })

        return request
    }

    async get_all_graph(resolution, type) {
        var request = this.new_request(`time/all`, {res: resolution, graph_type: type})

        return fetch(request)
    }

    async get_playlist_graph(id, resolution, type) {
        var request = this.new_request(`time/playlist/${id}`, {res: resolution, graph_type: type})

        return fetch(request)
    }

    async get_artist_graph(id, resolution, type) {
        var request = this.new_request(`time/artist/${id}`, {res: resolution, graph_type: type})

        return fetch(request)
    }

    async get_album_graph(id, resolution, type) {
        var request = this.new_request(`time/album/${id}`, {res: resolution, graph_type: type})

        return fetch(request)
    }

    async get_languages_graph(resolution, limit, type) {
        var request = this.new_request(`time/languages`, {res: resolution, limit: limit, graph_type: type})

        return fetch(request)
    }

    async get_genres_graph(resolution, limit, type) {
        var request = this.new_request(`time/genres`, {res: resolution, limit: limit, graph_type: type})

        return fetch(request)
    }

    async get_release_types_graph(resolution, limit, type) {
        var request = this.new_request(`time/release-types`, {res: resolution, limit: limit, graph_type: type})

        return fetch(request)
    }

    async get_track_graph(id, resolution, type) {
        var request = this.new_request(`time/track/${id}`, {res: resolution, graph_type: type})

        return fetch(request)
    }

    async auth_check() {
        let request

        try {
            request = await fetch(new Request("/api/update-auth", {
                headers: { "Authorization": localStorage.getItem("token") },
                method: "POST",
            }))
        }
        catch { return false }

        return request.status == 200
    }

    get_cover_art(id, size) {
        var request = this.new_request(`art/${id}`, {size: size})

        return fetch(request)
    }

    get_most_played_artists(limit, offset) {
        let params = { limit: limit, offset: offset ?? 0 }
        let artist_types = local_storage_artist_types_to_string(localStorage.getItem("artist-types"))
        if (artist_types) {
            params.type = artist_types
        }
        var request = this.new_request(`most-played/artists`, params)

        return fetch(request)
    }

    get_most_played_albums(limit, offset) {
        var request = this.new_request(`most-played/albums`, {limit: limit, offset: offset ?? 0})

        return fetch(request)
    }

    get_most_played_tracks(limit, offset) {
        var request = this.new_request(`most-played/tracks`, {limit: limit, offset: offset ?? 0})

        return fetch(request)
    }

    get_most_played_playlists(limit, offset) {
        var request = this.new_request(`most-played/playlists`, {limit: limit, offset: offset ?? 0})

        return fetch(request)
    }

    get_most_played_genres(limit, offset) {
        var request = this.new_request(`most-played/genres`, {limit: limit, offset: offset ?? 0})

        return fetch(request)
    }

    get_stats() {
        var request = this.new_request(`stats`)

        return fetch(request)
    }

    get_recently_played(limit, offset) {
        var request = this.new_request(`recent`, {limit: limit, offset: offset})

        return fetch(request)
    }

    get_playlist(id) {
        var request = this.new_request(`playlist/${id}`)

        return fetch(request)
    }

    get_artist(id, include, limit, offset) {
        let params = {
            include: include,
            offset: offset ?? 0
        };

        if (limit) {
            params.limit = limit
        }

        var request = this.new_request(`artist/${id}`, params)

        return fetch(request)
    }

    get_album(id) {
        var request = this.new_request(`album/${id}`)

        return fetch(request)
    }

    get_track(id) {
        var request = this.new_request(`track/${id}`)

        return fetch(request)
    }

    get_languages(limit) {
        var request = this.new_request(`dist/languages`, {limit: limit})

        return fetch(request)
    }

    get_release_types(limit) {
        var request = this.new_request(`dist/release-types`, {limit: limit})

        return fetch(request)
    }

    get_wrapped(template) {
        let params = { }
        let artist_types = local_storage_artist_types_to_string(localStorage.getItem("artist-types"))
        if (artist_types) {
            params.type = artist_types
        }
        var request = this.new_request(`make-a-wrapped/generate`, {...params, template: template})

        return fetch(request)
    }

    get_templates() {
        var request = this.new_request(`make-a-wrapped/templates`)

        return fetch(request)
    }

    login(username, password, url) {
        var request = new Request("/api/login", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ username: username, password: password, url: url })
        })

        return fetch(request)
    }

    async logout() {
        var request = new Request("/api/logout", {
            headers: { "Authorization": localStorage.getItem("token") },
            method: "POST",
        })

        return await fetch(request)
    }

    get_server_settings() {
        var request = new Request("/api/server-settings", {
            method: "GET",
        })

        return fetch(request)
    }
}

async function get_image_url(api, id, size) {
    const image_response = await api.get_cover_art(id, size)

    if (!image_response.ok) {
        throw new Error(`Fetch failed: Status ${image_response.status}`)
    }

    let image_blob = await image_response.blob();
    return URL.createObjectURL(image_blob);
}

async function get_wrapped_url(api, template) {
    const image_response = await api.get_wrapped(template)

    if (!image_response.ok) {
        throw new Error(`Fetch failed: Status ${image_response.status}`)
    }

    let image_blob = await image_response.blob();
    return URL.createObjectURL(image_blob);
}

export {Api, get_image_url, get_wrapped_url}

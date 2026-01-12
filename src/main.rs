use serde::{Serialize};
use serde_json::{to_writer_pretty};
use std::fs::File;
use rspotify::{prelude::*, scopes, AuthCodePkceSpotify, Credentials, OAuth};
use rspotify::model::{SavedTrack, PlaylistId, UserId, PlayableId};
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
struct Playlist {
    id: String,
    tracks: Vec<SavedTrack>,
}

#[tokio::main]
async fn main() {

    let creds = Credentials::new_pkce("99b5a53d345c45f49706db205c7291d1");

    let oauth = OAuth {
        redirect_uri: "http://127.0.0.1:8888/callback".to_string(),
        scopes: scopes!("user-library-read", "playlist-modify-private"),
        ..OAuth::default()
    };

    let mut spotify = AuthCodePkceSpotify::new(creds.clone(), oauth.clone());

    // Obtaining the access token
    let url = spotify.get_authorize_url(None).unwrap();
    // This function requires the `cli` feature enabled.
    spotify.prompt_for_token(&url).await.unwrap();

    let user_id = spotify.current_user().await.unwrap().id.to_string();

    let mut date_to_playlist: BTreeMap<String, Playlist> = BTreeMap::new();

    let limit = 50;
    let mut offset = 0;

    let first_page = spotify
        .current_user_saved_tracks_manual(None, Some(limit), Some(offset))
        .await
        .unwrap();

    let total = first_page.total;
    println!("Total saved songs: {total:?}");

    offset = total - 50;

    loop {
        let page = spotify
            .current_user_saved_tracks_manual(None, Some(limit), Some(offset))
            .await
            .unwrap();

        for track in page.items {
            let month_year: String = track.added_at.format("%m-%Y").to_string();
            if !date_to_playlist.contains_key(&month_year) {
                let playlist_id = spotify.user_playlist_create(UserId::from_id_or_uri(&user_id).unwrap(), &month_year, Some(false), Some(false), Some("Playlist created by Monthly Catalogger")).await.unwrap().id;
                date_to_playlist.insert(month_year, Playlist { id: playlist_id.to_string(), tracks: Vec::from([track]) });
                // break 'test;
            } else {
                date_to_playlist.get_mut(&month_year).unwrap().tracks.push(track);
            }
        }

        // let date_added: DateTime<Utc> = page.items[0].added_at;
        // let month_year: String = date_added.format("%Y-%m").to_string();

        // println!("new page {}", month_year);

        if offset == 0 {
            break;
        }

        offset = if offset > limit { offset - limit } else { 0 };
    }

    for (_month_year, playlist) in &date_to_playlist {
        // can only add 100 tracks at a time
        let track_slices = playlist.tracks.chunks(100);
        for (_i, slice) in track_slices.enumerate() {
            let track_ids = slice.iter().map(|track| PlayableId::from(track.track.id.clone().unwrap())).collect::<Vec<PlayableId>>();
            spotify.playlist_add_items(PlaylistId::from_id_or_uri(&playlist.id).unwrap(), track_ids, None).await.unwrap();
        }
    }

    // let file = File::create("output.json").unwrap();
    // to_writer_pretty(file, &date_to_playlist).unwrap();
}

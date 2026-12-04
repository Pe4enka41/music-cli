use super::cookies::unix_time;
use super::model::*;
use super::oauth::{Credentials, OAuth, Tokens};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ApiError {
    Denied,
    Http(u16),
    CookiesExpired,
    Network,
    Uncertain,
    Invalid,
    Cancelled,
}

impl ApiError {
    pub fn status(self) -> YtmShelfStatus {
        match self {
            Self::Denied => YtmShelfStatus::AccessDenied,
            Self::Http(401) => YtmShelfStatus::Unauthorized,
            Self::Http(403) => YtmShelfStatus::Forbidden,
            Self::Http(429) => YtmShelfStatus::RateLimited,
            Self::Http(code) => YtmShelfStatus::Http(code),
            Self::CookiesExpired => YtmShelfStatus::CookiesExpired,
            Self::Network => YtmShelfStatus::Network,
            Self::Invalid => YtmShelfStatus::ChangedSchema,
            Self::Uncertain => YtmShelfStatus::Failed("Сервис YouTube не ответил".into()),
            Self::Cancelled => YtmShelfStatus::Failed("Сессия завершена".into()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Refresh {
    Available,
    Running,
    Failed(ApiError, Option<Instant>),
}

struct TokenState {
    tokens: Tokens,
    generation: u64,
    refresh: Refresh,
}

pub struct OAuthSession {
    pub credentials: Credentials,
    state: Mutex<TokenState>,
    refresh_finished: Condvar,
    changed: AtomicBool,
}

impl OAuthSession {
    pub fn new(credentials: Credentials, tokens: Tokens) -> Self {
        Self {
            credentials,
            state: Mutex::new(TokenState {
                tokens,
                generation: 0,
                refresh: Refresh::Available,
            }),
            refresh_finished: Condvar::new(),
            changed: AtomicBool::new(false),
        }
    }

    pub fn tokens(&self) -> Tokens {
        self.state.lock().unwrap().tokens.clone()
    }

    pub fn writable(&self) -> bool {
        self.state.lock().unwrap().tokens.writable()
    }

    pub fn take_changed(&self) -> bool {
        self.changed.swap(false, Ordering::AcqRel)
    }

    fn access(
        &self,
        oauth: &OAuth<'_>,
        after_unauthorized: Option<u64>,
    ) -> Result<(Tokens, u64), ApiError> {
        let state = self.state.lock().unwrap();
        let mut state = self
            .refresh_finished
            .wait_while(state, |state| state.refresh == Refresh::Running)
            .unwrap();
        let needs_refresh = after_unauthorized.map_or_else(
            || state.tokens.expires_at <= unix_time(),
            |previous| state.generation == previous,
        );
        if !needs_refresh {
            return Ok((state.tokens.clone(), state.generation));
        }
        if let Refresh::Failed(error, retry_at) = state.refresh
            && retry_at.is_none_or(|retry_at| Instant::now() < retry_at)
        {
            return Err(error);
        }
        state.refresh = Refresh::Running;
        let old = state.tokens.clone();
        drop(state);
        let refreshed = oauth.refresh(&self.credentials, &old);
        let mut state = self.state.lock().unwrap();
        if let Ok(tokens) = &refreshed {
            state.tokens = tokens.clone();
            state.generation = state.generation.wrapping_add(1);
            state.refresh = Refresh::Available;
            self.changed.store(true, Ordering::Release);
        } else if let Err(error) = &refreshed {
            let retry_at = (!matches!(error, ApiError::Http(401 | 403)))
                .then(|| Instant::now() + Duration::from_secs(2));
            state.refresh = Refresh::Failed(*error, retry_at);
        }
        self.refresh_finished.notify_all();
        refreshed.map(|tokens| (tokens, state.generation))
    }
}

pub struct DataApi<'a> {
    agent: &'a ureq::Agent,
    session: &'a OAuthSession,
    cancelled: &'a AtomicBool,
    oauth: OAuth<'a>,
    base: &'a str,
}

impl<'a> DataApi<'a> {
    pub fn new(
        agent: &'a ureq::Agent,
        session: &'a OAuthSession,
        cancelled: &'a AtomicBool,
    ) -> Self {
        Self {
            agent,
            session,
            cancelled,
            oauth: OAuth::new(agent),
            base: "https://www.googleapis.com/youtube/v3",
        }
    }

    fn check(&self) -> Result<(), ApiError> {
        if self.cancelled.load(Ordering::Acquire) {
            Err(ApiError::Cancelled)
        } else {
            Ok(())
        }
    }

    fn call(
        &self,
        method: &str,
        endpoint: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
    ) -> Result<Value, ApiError> {
        self.check()?;
        let mut url =
            url::Url::parse(&format!("{}/{endpoint}", self.base)).map_err(|_| ApiError::Invalid)?;
        url.query_pairs_mut().extend_pairs(query.iter().copied());
        let send = |tokens: &Tokens| {
            let bearer = format!("Bearer {}", tokens.access_token);
            let mut request = ureq::http::Request::builder()
                .method(method)
                .uri(url.as_str())
                .header("Authorization", bearer);
            let bytes = if let Some(body) = body {
                request = request.header("Content-Type", "application/json");
                serde_json::to_vec(body).map_err(|_| ApiError::Invalid)?
            } else {
                Vec::new()
            };
            let request = request.body(bytes).map_err(|_| ApiError::Invalid)?;
            self.check()?;
            Ok(self.agent.run(request))
        };
        let (tokens, generation) = self.session.access(&self.oauth, None)?;
        if method != "GET" && !tokens.writable() {
            return Err(ApiError::Denied);
        }
        let response = match send(&tokens)? {
            Err(ureq::Error::StatusCode(401)) => {
                self.check()?;
                let (refreshed, _) = self.session.access(&self.oauth, Some(generation))?;
                if method != "GET" && !refreshed.writable() {
                    return Err(ApiError::Denied);
                }
                send(&refreshed)?
            }
            response => response,
        };
        decode(response)
    }

    pub fn account(&self) -> Result<String, ApiError> {
        let root = self.call(
            "GET",
            "channels",
            &[("part", "snippet"), ("mine", "true")],
            None,
        )?;
        root.pointer("/items/0/snippet/title")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(ApiError::Denied)
    }

    pub fn page(
        &self,
        target: &BrowseTarget,
        token: Option<&Continuation>,
    ) -> Result<YtmPage, ApiError> {
        let mut query = vec![("part", "snippet"), ("maxResults", "50")];
        let (endpoint, title) = match target {
            BrowseTarget::Library => {
                query.push(("mine", "true"));
                ("playlists", "Плейлисты YouTube · Data API")
            }
            BrowseTarget::Likes => {
                query.push(("myRating", "like"));
                ("videos", "Лайки YouTube · Data API")
            }
            BrowseTarget::DataPlaylist(id) => {
                query.push(("playlistId", id));
                ("playlistItems", "Плейлист YouTube · Data API")
            }
            _ => return Err(ApiError::Invalid),
        };
        if let Some(token) = token {
            query.push(("pageToken", &token.0));
        }
        let root = self.call("GET", endpoint, &query, None)?;
        let rows = root["items"].as_array().ok_or(ApiError::Invalid)?;
        let items: Vec<_> = rows
            .iter()
            .filter_map(|row| {
                let id = row.get("id")?.as_str()?;
                let snippet = row.get("snippet")?;
                let title = snippet["title"].as_str()?.to_owned();
                let thumbnail = snippet
                    .pointer("/thumbnails/medium/url")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                if endpoint == "playlists" {
                    return valid_id(id).then_some(YtmItem::Collection {
                        title,
                        subtitle: "YouTube · Data API".into(),
                        thumbnail,
                        target: BrowseTarget::DataPlaylist(id.into()),
                        editable: true,
                    });
                }
                let video = if endpoint == "playlistItems" {
                    snippet.pointer("/resourceId/videoId")?.as_str()?
                } else {
                    id
                };
                if !valid_video_id(video) {
                    return None;
                }
                let artist = snippet["videoOwnerChannelTitle"]
                    .as_str()
                    .or_else(|| snippet["channelTitle"].as_str())
                    .unwrap_or("YouTube");
                let mut item = track(video, title, artist.into(), None, thumbnail, None);
                if let YtmItem::Track { occurrence, .. } = &mut item
                    && endpoint == "playlistItems"
                {
                    *occurrence = Some(Occurrence::Data(id.into()));
                }
                Some(item)
            })
            .collect();
        if !rows.is_empty() && items.is_empty() {
            return Err(ApiError::Invalid);
        }
        Ok(YtmPage {
            title: title.into(),
            shelves: vec![YtmShelf {
                title: title.into(),
                items,
                continuation: root["nextPageToken"]
                    .as_str()
                    .map(|s| Continuation(s.into())),
            }],
            ..YtmPage::default()
        })
    }

    pub fn mutate(&self, action: &Mutation) -> Result<(), ApiError> {
        match action {
            Mutation::Create(title) => {
                self.call("POST", "playlists", &[("part", "snippet,status")],
                    Some(&json!({"snippet": {"title": title}, "status": {"privacyStatus": "private"}})))?;
            }
            Mutation::Add {
                playlist: BrowseTarget::DataPlaylist(id),
                video_id,
            } => {
                self.call("POST", "playlistItems", &[("part", "snippet")], Some(&json!({
                    "snippet": {"playlistId": id, "resourceId": {"kind": "youtube#video", "videoId": video_id}}
                })))?;
            }
            Mutation::Remove {
                playlist: BrowseTarget::DataPlaylist(_),
                occurrence: Occurrence::Data(id),
                ..
            } => {
                self.call("DELETE", "playlistItems", &[("id", id)], None)?;
            }
            Mutation::Rate { video_id, liked } => {
                self.call(
                    "POST",
                    "videos/rate",
                    &[
                        ("id", video_id),
                        ("rating", if *liked { "like" } else { "none" }),
                    ],
                    None,
                )?;
            }
            _ => return Err(ApiError::Denied),
        }
        Ok(())
    }
}

pub fn decode(
    result: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<Value, ApiError> {
    let mut response = match result {
        Ok(response) => response,
        Err(ureq::Error::StatusCode(code)) => return Err(ApiError::Http(code)),
        Err(_) => return Err(ApiError::Network),
    };
    let code = response.status().as_u16();
    if !(200..300).contains(&code) {
        return Err(ApiError::Http(code));
    }
    if code == 204
        || response
            .headers()
            .get("content-length")
            .is_some_and(|length| length == "0")
    {
        return Ok(Value::Null);
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(8 * 1024 * 1024)
        .read_to_vec()
        .map_err(|_| ApiError::Network)?;
    if bytes.is_empty() {
        return Ok(Value::Null);
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| ApiError::Invalid)?;
    if let Some(code) = value
        .pointer("/error/code")
        .and_then(Value::as_u64)
        .and_then(|code| u16::try_from(code).ok())
    {
        return Err(ApiError::Http(code));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ytm::{innertube, oauth::WRITE_SCOPE, test_http::server};

    #[test]
    fn unauthorized_read_refreshes_once_and_refresh_can_reduce_scope() {
        let (base, worker) = server(6, |index, request| match index {
            0 => {
                assert_eq!(request.header("Authorization"), Some("Bearer old"));
                (401, Value::Null)
            }
            1 => {
                assert_eq!(request.target, "/token");
                (
                    200,
                    json!({"access_token": "new", "refresh_token": "rotated",
                    "scope": crate::core::ytm::oauth::READ_SCOPE, "expires_in": 3600}),
                )
            }
            2 => {
                assert_eq!(request.header("Authorization"), Some("Bearer new"));
                (
                    200,
                    json!({"items": [{"snippet": {"title": "After refresh"}}]}),
                )
            }
            3 => {
                assert_eq!(request.header("Authorization"), Some("Bearer new"));
                (401, Value::Null)
            }
            4 => {
                assert_eq!(request.target, "/token");
                (200, json!({"access_token": "newer", "expires_in": 3600}))
            }
            _ => {
                assert_eq!(request.header("Authorization"), Some("Bearer newer"));
                (401, Value::Null)
            }
        });
        let agent = innertube::agent();
        let session = OAuthSession::new(
            Credentials {
                client_id: "id".into(),
                client_secret: "secret".into(),
            },
            Tokens {
                access_token: "old".into(),
                refresh_token: Some("initial".into()),
                scope: WRITE_SCOPE.into(),
                expires_at: u64::MAX,
            },
        );
        let cancel = AtomicBool::new(false);
        let api = DataApi {
            agent: &agent,
            session: &session,
            cancelled: &cancel,
            oauth: OAuth::fixture(&agent, &base),
            base: &base,
        };
        assert_eq!(api.account().unwrap(), "After refresh");
        assert!(session.take_changed());
        assert!(!session.take_changed());
        assert_eq!(session.tokens().refresh_token.as_deref(), Some("rotated"));
        assert!(!session.writable());
        assert_eq!(
            api.mutate(&Mutation::Create("Fixture".into())),
            Err(ApiError::Denied)
        );
        assert_eq!(api.account(), Err(ApiError::Http(401)));
        assert_eq!(session.tokens().access_token, "newer");
        worker.join().unwrap();
    }

    #[test]
    fn each_expired_oauth_token_set_refreshes_once_across_parallel_callers() {
        let (base, worker) = server(2, |index, request| {
            assert_eq!(request.target, "/token");
            (
                200,
                json!({"access_token": format!("renewed-{index}"), "expires_in": 3600}),
            )
        });
        let agent = innertube::agent();
        let oauth = OAuth::fixture(&agent, &base);
        let session = OAuthSession::new(
            Credentials {
                client_id: "id".into(),
                client_secret: "secret".into(),
            },
            Tokens {
                access_token: "expired".into(),
                refresh_token: Some("fixture".into()),
                scope: WRITE_SCOPE.into(),
                expires_at: 0,
            },
        );
        for round in 0..2 {
            session.state.lock().unwrap().tokens.expires_at = 0;
            let barrier = std::sync::Barrier::new(6);
            std::thread::scope(|scope| {
                for _ in 0..6 {
                    scope.spawn(|| {
                        barrier.wait();
                        let (tokens, generation) = session.access(&oauth, None).unwrap();
                        assert_eq!(tokens.access_token, format!("renewed-{round}"));
                        assert_eq!(generation, round + 1);
                    });
                }
            });
        }
        worker.join().unwrap();
    }

    #[test]
    fn reads_youtube_collections_and_edits_an_exact_playlist_occurrence() {
        let mut entries = vec!["first", "second"];
        let (base, worker) = server(9, move |index, request| {
            assert_eq!(request.header("Authorization"), Some("Bearer fixture"));
            let params = request.params();
            let endpoint = request.target.split('?').next().unwrap();
            match index {
                0 => {
                    assert_eq!((request.method.as_str(), endpoint), ("GET", "/channels"));
                    assert_eq!(params["mine"], "true");
                    (
                        200,
                        json!({"items": [{"snippet": {"title": "Fixture channel"}}]}),
                    )
                }
                1 => {
                    assert_eq!((request.method.as_str(), endpoint), ("POST", "/playlists"));
                    assert_eq!(request.json()["status"]["privacyStatus"], "private");
                    assert_eq!(request.json()["snippet"]["title"], "Fixture list");
                    (200, json!({"id": "PLfixture"}))
                }
                2 => {
                    assert_eq!((request.method.as_str(), endpoint), ("GET", "/playlists"));
                    assert_eq!(params["mine"], "true");
                    (
                        200,
                        json!({"items": [{"id": "PLfixture", "snippet": {"title": "Fixture list"}}]}),
                    )
                }
                3 | 6 => {
                    assert_eq!(
                        (request.method.as_str(), endpoint),
                        ("GET", "/playlistItems")
                    );
                    assert_eq!(params["playlistId"], "PLfixture");
                    let items: Vec<_> = entries
                        .iter()
                        .map(|id| {
                            json!({"id": id, "snippet": {
                                "title": "Fixture song", "resourceId": {"videoId": "SampleID001"}
                            }})
                        })
                        .collect();
                    (
                        200,
                        json!({"items": items, "nextPageToken": "fixture-next"}),
                    )
                }
                4 => {
                    assert_eq!(
                        (request.method.as_str(), endpoint),
                        ("DELETE", "/playlistItems")
                    );
                    assert_eq!(params["id"], "second");
                    entries.retain(|id| *id != params["id"]);
                    (204, Value::Null)
                }
                5 => {
                    assert_eq!(
                        (request.method.as_str(), endpoint),
                        ("POST", "/playlistItems")
                    );
                    assert_eq!(request.json()["snippet"]["playlistId"], "PLfixture");
                    assert_eq!(
                        request.json()["snippet"]["resourceId"]["videoId"],
                        "SampleID001"
                    );
                    entries.push("third");
                    (200, json!({"id": "third"}))
                }
                7 | 8 => {
                    assert_eq!(
                        (request.method.as_str(), endpoint),
                        ("POST", "/videos/rate")
                    );
                    assert_eq!(params["id"], "SampleID001");
                    assert_eq!(params["rating"], if index == 7 { "like" } else { "none" });
                    (204, Value::Null)
                }
                _ => unreachable!(),
            }
        });
        let agent = innertube::agent();
        let session = OAuthSession::new(
            Credentials {
                client_id: "id".into(),
                client_secret: "secret".into(),
            },
            Tokens {
                access_token: "fixture".into(),
                refresh_token: None,
                scope: WRITE_SCOPE.into(),
                expires_at: u64::MAX,
            },
        );
        let cancel = AtomicBool::new(false);
        let api = DataApi {
            agent: &agent,
            session: &session,
            cancelled: &cancel,
            oauth: OAuth::new(&agent),
            base: &base,
        };
        assert_eq!(api.account().unwrap(), "Fixture channel");
        api.mutate(&Mutation::Create("Fixture list".into()))
            .unwrap();
        let list = api.page(&BrowseTarget::Library, None).unwrap();
        assert!(list.title.contains("Data API"));
        let playlist = BrowseTarget::DataPlaylist("PLfixture".into());
        let page = api.page(&playlist, None).unwrap();
        assert_eq!(
            page.shelves[0].continuation,
            Some(Continuation("fixture-next".into()))
        );
        let YtmItem::Track {
            occurrence: Some(occurrence),
            ..
        } = &page.shelves[0].items[1]
        else {
            panic!()
        };
        api.mutate(&Mutation::Remove {
            playlist: playlist.clone(),
            video_id: "SampleID001".into(),
            occurrence: occurrence.clone(),
        })
        .unwrap();
        api.mutate(&Mutation::Add {
            playlist: playlist.clone(),
            video_id: "SampleID001".into(),
        })
        .unwrap();
        let result = api.page(&playlist, None).unwrap();
        let ids = result.shelves[0]
            .items
            .iter()
            .map(|item| match item {
                YtmItem::Track {
                    occurrence: Some(Occurrence::Data(id)),
                    ..
                } => id.as_str(),
                _ => panic!(),
            })
            .collect::<Vec<_>>();
        assert_eq!(ids, ["first", "third"]);
        for liked in [true, false] {
            api.mutate(&Mutation::Rate {
                video_id: "SampleID001".into(),
                liked,
            })
            .unwrap();
        }
        worker.join().unwrap();
    }
}

use super::App;
use super::transport::OpenIntent;
use crate::core::queue::{QueueEntryId, QueueSource};
use crate::core::types::{Playable, RequestId, SourceTab};
use crate::core::ym::model::{DeviceCode, YmAccountInfo, YmPlaylist, YmSection, YmTrackItem};
use crate::core::ym::worker::{YmRequest, YmResponse};
use crate::ui::text_input::TextField;
use std::collections::{HashMap, HashSet};

pub enum YmAuthDialog {
    DeviceCode {
        request_id: RequestId,
        code: Option<DeviceCode>,
        status: String,
    },
    TokenInput {
        input: TextField,
        status: String,
    },
    AccountMenu,
}

#[derive(Default)]
pub struct YmState {
    pub section: YmSection,
    pub account: Option<YmAccountInfo>,
    pub auth_dialog: Option<YmAuthDialog>,
    pub search: TextField,
    pub search_tracks: Vec<YmTrackItem>,
    pub search_busy: bool,
    pub search_req: Option<RequestId>,

    pub wave_tracks: Vec<YmTrackItem>,
    pub wave_batches: HashMap<u64, String>,
    pub wave_busy: bool,
    pub wave_req: Option<RequestId>,
    pub playing_wave: bool,
    pub wave_queue_id: Option<String>,
    pub wave_empty_attempts: u8,

    pub likes_tracks: Vec<YmTrackItem>,
    pub likes_loaded: bool,
    pub likes_busy: bool,
    pub likes_req: Option<RequestId>,
    pub liked_ids: HashSet<String>,
    pub like_req: Option<(RequestId, YmTrackItem, bool)>,

    pub playlists: Vec<YmPlaylist>,
    pub playlists_loaded: bool,
    pub playlists_busy: bool,
    pub playlists_req: Option<RequestId>,

    pub open_playlist: Option<(u32, String, Vec<YmTrackItem>)>,
    pub playlist_tracks_busy: bool,
    pub playlist_tracks_req: Option<RequestId>,

    pub selected: usize,
    pub scroll: usize,
    pub error: Option<String>,
    pub(super) pending_resolve: Option<(RequestId, QueueEntryId, u64, OpenIntent)>,
    pub(super) session_loaded: bool,
}

impl YmState {
    pub fn is_busy(&self) -> bool {
        match self.section {
            YmSection::Wave => self.wave_busy,
            YmSection::Likes => self.likes_busy,
            YmSection::Playlists => {
                if self.open_playlist.is_some() {
                    self.playlist_tracks_busy
                } else {
                    self.playlists_busy
                }
            }
            YmSection::Search => self.search_busy,
        }
    }

    pub fn current_tracks(&self) -> Option<&[YmTrackItem]> {
        match self.section {
            YmSection::Wave => Some(&self.wave_tracks),
            YmSection::Likes => Some(&self.likes_tracks),
            YmSection::Playlists => self
                .open_playlist
                .as_ref()
                .map(|(_, _, tracks)| tracks.as_slice()),
            YmSection::Search => Some(&self.search_tracks),
        }
    }

    pub fn visible_len(&self) -> usize {
        if self.section == YmSection::Playlists && self.open_playlist.is_none() {
            self.playlists.len()
        } else {
            self.current_tracks().map_or(0, <[YmTrackItem]>::len)
        }
    }

    pub fn clamp_selection(&mut self) {
        let len = self.visible_len();
        if len == 0 {
            self.selected = 0;
            self.scroll = 0;
        } else if self.selected >= len {
            self.selected = len - 1;
        }
    }
}

impl App {
    pub(super) fn init_ym_tab(&mut self) {
        if !self.ym.session_loaded {
            self.ym.session_loaded = true;
            let _ = self.ym_req_tx.send(YmRequest::LoadSession);
            return;
        }
        self.load_ym_section_if_needed();
    }

    pub fn set_ym_section(&mut self, section: YmSection) {
        if section == YmSection::Search {
            self.search_focused = true;
        }
        if self.ym.section == section {
            if section == YmSection::Playlists && self.ym.open_playlist.is_some() {
                self.ym.open_playlist = None;
                self.ym.selected = 0;
                self.ym.scroll = 0;
            }
            return;
        }
        self.ym.section = section;
        self.ym.selected = 0;
        self.ym.scroll = 0;
        self.ym.error = None;
        self.load_ym_section_if_needed();
    }

    pub fn ym_refresh(&mut self) {
        self.ym.error = None;
        match self.ym.section {
            YmSection::Wave => self.request_ym_wave(false),
            YmSection::Likes => {
                self.ym.likes_loaded = false;
                self.request_ym_likes();
            }
            YmSection::Playlists => {
                if let Some((kind, title, _)) = self.ym.open_playlist.clone() {
                    self.request_ym_playlist_tracks(kind, title);
                } else {
                    self.ym.playlists_loaded = false;
                    self.request_ym_playlists();
                }
            }
            YmSection::Search => {
                if !self.ym.search.as_str().trim().is_empty() {
                    self.submit_ym_search();
                }
            }
        }
    }

    fn load_ym_section_if_needed(&mut self) {
        match self.ym.section {
            YmSection::Wave => {
                if self.ym.account.is_some() && self.ym.wave_tracks.is_empty() && !self.ym.wave_busy
                {
                    self.request_ym_wave(false);
                }
            }
            YmSection::Likes => {
                if self.ym.account.is_some() && !self.ym.likes_loaded && !self.ym.likes_busy {
                    self.request_ym_likes();
                }
            }
            YmSection::Playlists => {
                if self.ym.account.is_some() && !self.ym.playlists_loaded && !self.ym.playlists_busy
                {
                    self.request_ym_playlists();
                }
            }
            YmSection::Search => {}
        }
    }

    pub fn move_ym_selection(&mut self, delta: isize) {
        let len = self.ym.visible_len();
        if len == 0 {
            self.ym.selected = 0;
            return;
        }
        let max_idx = len - 1;
        self.ym.selected = (self.ym.selected as isize + delta).clamp(0, max_idx as isize) as usize;
    }

    pub fn ym_back(&mut self) {
        if self.ym.section == YmSection::Playlists && self.ym.open_playlist.is_some() {
            self.ym.open_playlist = None;
            self.ym.selected = 0;
            self.ym.scroll = 0;
        }
    }

    pub fn submit_ym_search(&mut self) {
        let query = self.ym.search.as_str().trim().to_string();
        if query.is_empty() {
            return;
        }
        self.ym.section = YmSection::Search;
        self.ym.selected = 0;
        self.ym.scroll = 0;
        self.ym.error = None;
        self.ym.search_busy = true;
        let request_id = self.alloc_req();
        self.ym.search_req = Some(request_id);
        let _ = self.ym_req_tx.send(YmRequest::Search { request_id, query });
    }

    fn request_ym_wave(&mut self, append: bool) {
        if self.ym.account.is_none() {
            self.ym.error = Some("Войди в Яндекс Музыку (L), чтобы включить «Мою волну»".into());
            return;
        }
        if self.ym.wave_busy {
            return;
        }
        let request_id = self.alloc_req();
        self.ym.wave_busy = true;
        self.ym.wave_req = Some(request_id);
        let batch_id = None;
        let queue_last_track_id = if append {
            self.ym.wave_queue_id.clone()
        } else {
            None
        };
        let _ = self.ym_req_tx.send(YmRequest::LoadWave {
            request_id,
            batch_id,
            queue_last_track_id,
            append,
        });
    }

    fn request_ym_likes(&mut self) {
        if self.ym.account.is_none() {
            self.ym.error = Some("Войди в Яндекс Музыку (L), чтобы открыть лайки".into());
            return;
        }
        let request_id = self.alloc_req();
        self.ym.likes_busy = true;
        self.ym.likes_req = Some(request_id);
        let _ = self.ym_req_tx.send(YmRequest::LoadLikes { request_id });
    }

    pub fn toggle_ym_like(&mut self) {
        let Some(item) = self
            .ym
            .current_tracks()
            .and_then(|tracks| tracks.get(self.ym.selected))
            .cloned()
        else {
            self.set_status("Выбери трек в Яндекс Музыке");
            return;
        };
        self.toggle_ym_like_item(item);
    }

    pub fn toggle_ym_like_current(&mut self) {
        let item = self.queue.current().and_then(|entry| match &entry.source {
            QueueSource::Yandex(item) => Some(item.clone()),
            _ => None,
        });
        match item {
            Some(item) => self.toggle_ym_like_item(item),
            None => self.set_status("Сейчас играет не трек Яндекс Музыки"),
        }
    }

    fn toggle_ym_like_item(&mut self, item: YmTrackItem) {
        if self.ym.account.is_none() {
            self.set_status("Войди в Яндекс Музыку (L), чтобы ставить лайки");
            return;
        }
        if self.ym.like_req.is_some() {
            self.set_status("Лайк уже меняется");
            return;
        }
        let liked = self.ym.section == YmSection::Likes
            || self.ym.liked_ids.contains(&item.api_id());
        let target = !liked;
        let request_id = self.alloc_req();
        self.set_status(format!(
            "{}: {}",
            if target { "Ставлю лайк" } else { "Снимаю лайк" },
            item.title
        ));
        self.ym.like_req = Some((request_id, item.clone(), target));
        let _ = self.ym_req_tx.send(YmRequest::SetLike {
            request_id,
            track_id: item.api_id(),
            liked: target,
        });
    }

    fn request_ym_playlists(&mut self) {
        if self.ym.account.is_none() {
            self.ym.error = Some("Войди в Яндекс Музыку (L), чтобы открыть плейлисты".into());
            return;
        }
        let request_id = self.alloc_req();
        self.ym.playlists_busy = true;
        self.ym.playlists_req = Some(request_id);
        let _ = self.ym_req_tx.send(YmRequest::LoadPlaylists { request_id });
    }

    fn request_ym_playlist_tracks(&mut self, kind: u32, title: String) {
        let request_id = self.alloc_req();
        self.ym.playlist_tracks_busy = true;
        self.ym.playlist_tracks_req = Some(request_id);
        self.ym.open_playlist = Some((kind, title.clone(), Vec::new()));
        self.ym.selected = 0;
        self.ym.scroll = 0;
        let _ = self.ym_req_tx.send(YmRequest::LoadPlaylistTracks {
            request_id,
            kind,
            title,
        });
    }

    pub fn ym_activate(&mut self) {
        if self.ym.section == YmSection::Playlists && self.ym.open_playlist.is_none() {
            if let Some(playlist) = self.ym.playlists.get(self.ym.selected).cloned() {
                self.request_ym_playlist_tracks(playlist.kind, playlist.title);
            }
            return;
        }
        let Some(tracks) = self.ym.current_tracks().map(|slice| slice.to_vec()) else {
            return;
        };
        if tracks.is_empty() {
            return;
        }
        let start = self.ym.selected.min(tracks.len() - 1);
        let is_wave = self.ym.section == YmSection::Wave;
        let was_wave = self.ym.playing_wave;
        self.ym.playing_wave = is_wave;
        if is_wave && !was_wave {
            self.send_ym_wave_feedback("radioStarted", None, None);
        }
        if is_wave {
            self.ym.wave_queue_id = tracks.get(start).map(|item| item.id.to_string());
        }
        let entries: Vec<_> = tracks
            .into_iter()
            .map(|item| (item.track_id(), QueueSource::Yandex(item)))
            .collect();
        self.start_queue(entries, start, true, None, is_wave);
    }

    pub(super) fn resolve_ym_current(
        &mut self,
        entry_id: QueueEntryId,
        item: &YmTrackItem,
        intent: OpenIntent,
    ) {
        let request_id = self.alloc_req();
        self.ym.pending_resolve = Some((request_id, entry_id, self.queue.revision, intent));
        self.set_status(format!("Яндекс Музыка: загрузка «{}»…", item.title));
        let _ = self.ym_req_tx.send(YmRequest::ResolveTrack {
            request_id,
            item: item.clone(),
        });
        if self.ym.playing_wave {
            if self.ym.wave_queue_id.is_none() {
                self.ym.wave_queue_id = Some(item.id.to_string());
            }
            if self.queue.remaining() <= 2 && !self.ym.wave_busy {
                self.request_ym_wave(true);
            }
        }
    }

    pub(super) fn send_ym_wave_feedback(
        &self,
        event: &str,
        item: Option<&YmTrackItem>,
        seconds: Option<f64>,
    ) {
        let batch_id = item.and_then(|item| self.ym.wave_batches.get(&item.id).cloned());
        let _ = self.ym_req_tx.send(YmRequest::WaveFeedback {
            batch_id,
            event_type: event.into(),
            track_id: item.map(|item| item.id.to_string()),
            total_played_seconds: seconds,
        });
    }

    pub fn open_ym_auth_dialog(&mut self) {
        self.hitboxes.invalidate();
        self.search_focused = false;
        if self.ym.account.is_some() {
            self.ym.auth_dialog = Some(YmAuthDialog::AccountMenu);
        } else {
            self.start_ym_device_auth();
        }
    }

    pub fn start_ym_device_auth(&mut self) {
        let request_id = self.alloc_req();
        self.ym.auth_dialog = Some(YmAuthDialog::DeviceCode {
            request_id,
            code: None,
            status: "Запрашиваю код входа Яндекса…".into(),
        });
        let _ = self
            .ym_req_tx
            .send(YmRequest::StartDeviceAuth { request_id });
    }

    pub fn switch_ym_auth_mode(&mut self) {
        match &self.ym.auth_dialog {
            Some(YmAuthDialog::DeviceCode { .. }) => {
                let _ = self.ym_req_tx.send(YmRequest::CancelDeviceAuth);
                self.ym.auth_dialog = Some(YmAuthDialog::TokenInput {
                    input: TextField::default(),
                    status: "Вставь OAuth-токен Яндекс Музыки и нажми Enter".into(),
                });
            }
            Some(YmAuthDialog::TokenInput { .. }) => {
                self.start_ym_device_auth();
            }
            _ => {}
        }
    }

    pub fn submit_ym_auth_dialog(&mut self) {
        enum Action {
            OpenUrl(String, String),
            SignIn(String),
            SignOut,
            None,
        }
        let action = match &mut self.ym.auth_dialog {
            Some(YmAuthDialog::DeviceCode {
                code: Some(code), ..
            }) => Action::OpenUrl(code.verification_url.clone(), code.user_code.clone()),
            Some(YmAuthDialog::TokenInput { input, status }) => {
                let token = input.as_str().trim().to_string();
                *status = "Проверяю токен…".into();
                Action::SignIn(token)
            }
            Some(YmAuthDialog::AccountMenu) => Action::SignOut,
            _ => Action::None,
        };
        match action {
            Action::OpenUrl(url, user_code) => {
                if open_browser_url(&url) {
                    self.set_status(format!(
                        "Открыл браузер: введи код {user_code} и подтверди вход"
                    ));
                } else {
                    self.set_status(format!("Открой {url} и введи код {user_code}"));
                }
            }
            Action::SignIn(token) => {
                let _ = self.ym_req_tx.send(YmRequest::SignInWithToken { token });
            }
            Action::SignOut => {
                let _ = self.ym_req_tx.send(YmRequest::SignOut);
                self.ym.auth_dialog = None;
                self.hitboxes.invalidate();
            }
            Action::None => {}
        }
    }

    pub fn close_ym_auth_dialog(&mut self) {
        if matches!(self.ym.auth_dialog, Some(YmAuthDialog::DeviceCode { .. })) {
            let _ = self.ym_req_tx.send(YmRequest::CancelDeviceAuth);
        }
        self.ym.auth_dialog = None;
        self.hitboxes.invalidate();
    }

    pub(super) fn poll_ym(&mut self) {
        while let Ok(response) = self.ym_res_rx.try_recv() {
            match response {
                YmResponse::SessionRestored(account) => {
                    if account.is_none() {
                        self.ym.liked_ids.clear();
                        self.ym.like_req = None;
                    }
                    self.ym.account = account;
                    if self.active_tab == SourceTab::Yandex {
                        self.load_ym_section_if_needed();
                    }
                }
                YmResponse::DeviceCodeReady { request_id, code } => {
                    if let Some(YmAuthDialog::DeviceCode {
                        request_id: current_id,
                        code: slot,
                        status,
                    }) = &mut self.ym.auth_dialog
                        && *current_id == request_id
                    {
                        *slot = Some(code);
                        *status = "Ожидаю подтверждение в браузере…".into();
                    }
                }
                YmResponse::SignedIn { account, .. } => {
                    let label = account.display_name.clone();
                    let plus = if account.has_plus {
                        " (Плюс)"
                    } else {
                        " (без Плюса — могут быть превью)"
                    };
                    self.ym.account = Some(account);
                    self.ym.auth_dialog = None;
                    self.ym.error = None;
                    self.ym.likes_loaded = false;
                    self.ym.liked_ids.clear();
                    self.ym.like_req = None;
                    self.ym.playlists_loaded = false;
                    self.hitboxes.invalidate();
                    self.set_status(format!("Яндекс Музыка: вошли как {label}{plus}"));
                    if self.active_tab == SourceTab::Yandex {
                        self.load_ym_section_if_needed();
                    }
                }
                YmResponse::SignedOut => {
                    self.ym.account = None;
                    self.ym.wave_tracks.clear();
                    self.ym.wave_batches.clear();
                    self.ym.wave_queue_id = None;
                    self.ym.likes_tracks.clear();
                    self.ym.likes_loaded = false;
                    self.ym.liked_ids.clear();
                    self.ym.like_req = None;
                    self.ym.playlists.clear();
                    self.ym.playlists_loaded = false;
                    self.ym.open_playlist = None;
                    self.ym.playing_wave = false;
                    self.ym.clamp_selection();
                    self.set_status("Яндекс Музыка: вышли из аккаунта");
                }
                YmResponse::AuthError { message, .. } => match &mut self.ym.auth_dialog {
                    Some(YmAuthDialog::DeviceCode { status, .. })
                    | Some(YmAuthDialog::TokenInput { status, .. }) => {
                        *status = message;
                    }
                    _ => self.set_status(message),
                },
                YmResponse::SearchResults {
                    request_id, tracks, ..
                } => {
                    if self.ym.search_req != Some(request_id) {
                        continue;
                    }
                    self.ym.search_busy = false;
                    match tracks {
                        Ok(items) => {
                            self.ym.error = None;
                            self.ym.search_tracks = items;
                            self.ym.selected = 0;
                            self.ym.scroll = 0;
                        }
                        Err(err) => {
                            self.ym.error = Some(err.clone());
                            self.set_status(err);
                        }
                    }
                }
                YmResponse::WaveResults {
                    request_id,
                    append,
                    result,
                } => {
                    if self.ym.wave_req != Some(request_id) {
                        continue;
                    }
                    self.ym.wave_busy = false;
                    match result {
                        Ok((tracks, next_batch)) => {
                            self.ym.error = None;
                            if append {
                                let fresh = fresh_wave_tracks(&self.ym.wave_tracks, tracks);
                                if fresh.is_empty() {
                                    if self.ym.playing_wave
                                        && self.ym.wave_empty_attempts < 2
                                    {
                                        self.ym.wave_empty_attempts += 1;
                                        self.request_ym_wave(true);
                                    }
                                } else {
                                    self.ym.wave_empty_attempts = 0;
                                    if let Some(batch) = next_batch {
                                        for track in &fresh {
                                            self.ym
                                                .wave_batches
                                                .insert(track.id, batch.clone());
                                        }
                                    }
                                    let queue_entries: Vec<_> = fresh
                                        .iter()
                                        .map(|item| {
                                            (item.track_id(), QueueSource::Yandex(item.clone()))
                                        })
                                        .collect();
                                    self.ym.wave_tracks.extend(fresh);
                                    if self.ym.playing_wave && !queue_entries.is_empty() {
                                        self.queue.append(queue_entries);
                                    }
                                }
                            } else {
                                let tracks = fresh_wave_tracks(&[], tracks);
                                self.ym.wave_batches.clear();
                                if let Some(batch) = next_batch {
                                    for track in &tracks {
                                        self.ym.wave_batches.insert(track.id, batch.clone());
                                    }
                                }
                                self.ym.wave_tracks = tracks;
                                self.ym.selected = 0;
                                self.ym.scroll = 0;
                                self.ym.wave_empty_attempts = 0;
                            }
                        }
                        Err(err) => {
                            self.ym.error = Some(err.clone());
                            self.set_status(err);
                        }
                    }
                }
                YmResponse::LikesResults { request_id, result } => {
                    if self.ym.likes_req != Some(request_id) {
                        continue;
                    }
                    self.ym.likes_busy = false;
                    match result {
                        Ok(tracks) => {
                            self.ym.error = None;
                            self.ym.likes_loaded = true;
                            self.ym.liked_ids =
                                tracks.iter().map(YmTrackItem::api_id).collect();
                            self.ym.likes_tracks = tracks;
                            self.ym.clamp_selection();
                        }
                        Err(err) => {
                            self.ym.error = Some(err.clone());
                            self.set_status(err);
                        }
                    }
                }
                YmResponse::LikeChanged {
                    request_id,
                    track_id,
                    liked,
                    result,
                } => {
                    let Some((pending_id, item, _)) = self.ym.like_req.as_ref() else {
                        continue;
                    };
                    if *pending_id != request_id {
                        continue;
                    }
                    let item = item.clone();
                    self.ym.like_req = None;
                    match result {
                        Ok(()) => {
                            if liked {
                                self.ym.liked_ids.insert(track_id.clone());
                                if self.ym.likes_loaded
                                    && !self
                                        .ym
                                        .likes_tracks
                                        .iter()
                                        .any(|track| track.api_id() == track_id)
                                {
                                    self.ym.likes_tracks.insert(0, item.clone());
                                }
                            } else {
                                self.ym.liked_ids.remove(&track_id);
                                self.ym
                                    .likes_tracks
                                    .retain(|track| track.api_id() != track_id);
                                self.ym.clamp_selection();
                            }
                            self.set_status(format!(
                                "{}: {}",
                                if liked { "Лайк поставлен" } else { "Лайк снят" },
                                item.title
                            ));
                        }
                        Err(err) => self.set_status(err),
                    }
                }
                YmResponse::PlaylistsResults { request_id, result } => {
                    if self.ym.playlists_req != Some(request_id) {
                        continue;
                    }
                    self.ym.playlists_busy = false;
                    match result {
                        Ok(playlists) => {
                            self.ym.error = None;
                            self.ym.playlists_loaded = true;
                            self.ym.playlists = playlists;
                            self.ym.clamp_selection();
                        }
                        Err(err) => {
                            self.ym.error = Some(err.clone());
                            self.set_status(err);
                        }
                    }
                }
                YmResponse::PlaylistTracksResults {
                    request_id,
                    kind,
                    title,
                    result,
                } => {
                    if self.ym.playlist_tracks_req != Some(request_id) {
                        continue;
                    }
                    self.ym.playlist_tracks_busy = false;
                    match result {
                        Ok(tracks) => {
                            self.ym.error = None;
                            self.ym.open_playlist = Some((kind, title, tracks));
                            self.ym.selected = 0;
                            self.ym.scroll = 0;
                        }
                        Err(err) => {
                            self.ym.error = Some(err.clone());
                            self.set_status(err);
                        }
                    }
                }
                YmResponse::TrackResolved {
                    request_id,
                    item,
                    result,
                } => {
                    let Some((pending_req, entry_id, revision, intent)) = self.ym.pending_resolve
                    else {
                        continue;
                    };
                    if pending_req != request_id {
                        continue;
                    }
                    self.ym.pending_resolve = None;
                    if revision != self.queue.revision {
                        continue;
                    }
                    let Some(entry) = self.queue.current().cloned() else {
                        continue;
                    };
                    if entry.id != entry_id {
                        continue;
                    }
                    match result {
                        Ok(stream) => {
                            if stream.is_preview {
                                self.set_status(
                                    "Яндекс Музыка: играет 30-сек превью (нужен вход с Яндекс Плюс)",
                                );
                            }
                            if self.ym.playing_wave {
                                self.send_ym_wave_feedback("trackStarted", Some(&item), None);
                            }
                            let meta = item.to_meta(
                                stream.url,
                                stream.ext,
                                stream.codec,
                                stream.bitrate_kbps,
                            );
                            let playable = Playable::from(&meta);
                            self.pending_stream_meta = Some(meta);
                            self.send_playable(&entry, playable, intent);
                        }
                        Err(err) => {
                            self.set_status(err);
                        }
                    }
                }
            }
        }
    }
}

fn fresh_wave_tracks(existing: &[YmTrackItem], incoming: Vec<YmTrackItem>) -> Vec<YmTrackItem> {
    let mut seen: HashSet<u64> = existing.iter().map(|track| track.id).collect();
    incoming
        .into_iter()
        .filter(|track| seen.insert(track.id))
        .collect()
}

fn open_browser_url(url: &str) -> bool {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return false;
    }
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .is_ok()
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn().is_ok()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(id: u64) -> YmTrackItem {
        YmTrackItem {
            id,
            album_id: None,
            title: format!("Track {id}"),
            artist: "Artist".into(),
            album: "Album".into(),
            duration_ms: Some(180_000),
            cover_url: None,
            available: true,
        }
    }

    #[test]
    fn wave_batches_drop_tracks_that_already_exist() {
        let existing = vec![track(1), track(2), track(3)];
        let merged = fresh_wave_tracks(&existing, vec![track(3), track(4), track(5), track(4)]);
        assert_eq!(
            merged.iter().map(|track| track.id).collect::<Vec<_>>(),
            vec![4, 5]
        );
    }
}

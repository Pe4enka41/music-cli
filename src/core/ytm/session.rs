use super::cookies::CookieJar;
use super::data_api::{ApiError, DataApi, OAuthSession};
use super::innertube::{MusicAccount, MusicApi};
use super::model::*;
use super::secrets::StoredSession;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub const COOKIE_EXPIRED: &str = "Сессия YouTube Music истекла. Импортируй cookies заново";
const COOKIE_ACCOUNT_MISMATCH: &str =
    "Для аудио нужен тот же аккаунт. Импортируй cookies из профиля с одним аккаунтом YouTube";
const OAUTH_CAPABILITIES: &str =
    "Библиотека подключена. Для аудио может потребоваться импорт cookies";
const COOKIE_CAPABILITIES: &str = "Аккаунт подтверждён. Доступ к аудио проверяется при запуске";

#[derive(Clone, Default)]
pub enum Session {
    #[default]
    Guest,
    SignedIn(Arc<Account>),
}

pub struct Account {
    pub name: String,
    access: Access,
    cancelled: Arc<AtomicBool>,
    cookies_expired: AtomicBool,
}

enum Access {
    OAuth(OAuthSession),
    Cookies {
        jar: Arc<CookieJar>,
        matches_extractor: bool,
    },
}

impl Session {
    #[cfg(test)]
    pub(crate) fn fixture_cookies(name: &str) -> Self {
        Self::SignedIn(Arc::new(Account {
            name: name.into(),
            access: Access::Cookies {
                jar: Arc::new(CookieJar::fixture()),
                matches_extractor: true,
            },
            cancelled: Arc::new(AtomicBool::new(false)),
            cookies_expired: AtomicBool::new(false),
        }))
    }

    pub fn verify(
        agent: &ureq::Agent,
        stored: StoredSession,
        cancelled: Arc<AtomicBool>,
    ) -> Result<Self, &'static str> {
        let (access, name) = match stored {
            StoredSession::OAuth {
                credentials,
                tokens,
            } => {
                let oauth = OAuthSession::new(credentials, tokens);
                let api = DataApi::new(agent, &oauth, &cancelled);
                let name = api.account().map_err(|_| "YouTube Data API не подтвердил канал. Проверь доступ приложения и разрешения")?;
                api.page(&BrowseTarget::Library, None)
                    .map_err(|_| "YouTube Data API не дал прочитать плейлисты канала")?;
                (Access::OAuth(oauth), name)
            }
            StoredSession::Cookies(jar) => {
                let api = MusicApi::new(agent, Some(&jar), &cancelled);
                let (name, matches_extractor) = verify_cookie_account(&api, &jar)?;
                (
                    Access::Cookies {
                        jar: Arc::new(jar),
                        matches_extractor,
                    },
                    name,
                )
            }
        };
        Ok(Self::SignedIn(Arc::new(Account {
            name,
            access,
            cancelled,
            cookies_expired: AtomicBool::new(false),
        })))
    }

    pub fn stored(&self) -> Option<StoredSession> {
        Some(match &self.account()?.access {
            Access::OAuth(oauth) => StoredSession::OAuth {
                credentials: oauth.credentials.clone(),
                tokens: oauth.tokens(),
            },
            Access::Cookies { jar, .. } => StoredSession::Cookies(jar.as_ref().clone()),
        })
    }

    fn account(&self) -> Option<&Account> {
        match self {
            Self::Guest => None,
            Self::SignedIn(account) => Some(account),
        }
    }

    pub fn label(&self) -> String {
        let Some(account) = self.account() else {
            return "Гость".into();
        };
        let label = match &account.access {
            Access::OAuth(oauth) if oauth.writable() => "YouTube OAuth · чтение и запись",
            Access::OAuth(_) => "YouTube OAuth · чтение",
            Access::Cookies { .. } => "YouTube Music Cookies · библиотека, запись, Моя волна",
        };
        format!("{label} · {}", account.name)
    }

    pub fn take_secret_update(&self) -> bool {
        self.account().is_some_and(
            |account| matches!(&account.access, Access::OAuth(oauth) if oauth.take_changed()),
        )
    }

    pub fn writable(&self) -> bool {
        self.account().is_some_and(|account| match &account.access {
            Access::OAuth(oauth) => oauth.writable(),
            Access::Cookies { .. } => true,
        })
    }

    pub fn cookies(&self) -> Option<Arc<CookieJar>> {
        let Access::Cookies { jar, .. } = &self.account()?.access else {
            return None;
        };
        Some(jar.clone())
    }

    pub fn connection_status(&self) -> Option<&'static str> {
        Some(match &self.account()?.access {
            Access::OAuth(_) => OAUTH_CAPABILITIES,
            Access::Cookies {
                matches_extractor: true,
                ..
            } => COOKIE_CAPABILITIES,
            Access::Cookies {
                matches_extractor: false,
                ..
            } => COOKIE_ACCOUNT_MISMATCH,
        })
    }

    pub fn extractor_cookies(&self) -> Result<Option<Arc<CookieJar>>, &'static str> {
        if self.cookies_expired() {
            return Err(COOKIE_EXPIRED);
        }
        match self.account().map(|account| &account.access) {
            Some(Access::Cookies {
                jar,
                matches_extractor: true,
            }) => Ok(Some(Arc::clone(jar))),
            Some(Access::Cookies { .. }) => Err(COOKIE_ACCOUNT_MISMATCH),
            _ => Ok(None),
        }
    }

    pub fn expire_cookies(&self) {
        if let Some(account) = self.account()
            && matches!(account.access, Access::Cookies { .. })
        {
            account.cookies_expired.store(true, Ordering::Release);
        }
    }

    pub fn cookies_expired(&self) -> bool {
        self.account().is_some_and(|account| {
            account.cookies_expired.load(Ordering::Acquire)
                || matches!(&account.access, Access::Cookies { jar, .. } if !jar.current())
        })
    }

    pub fn active(&self) -> bool {
        self.account()
            .is_none_or(|account| !account.cancelled.load(Ordering::Acquire))
    }

    pub fn cancel(&self) {
        if let Some(account) = self.account() {
            account.cancelled.store(true, Ordering::Release);
        }
    }

    pub fn page(
        &self,
        agent: &ureq::Agent,
        target: &BrowseTarget,
        token: Option<&Continuation>,
    ) -> Result<YtmPage, YtmShelfStatus> {
        static GUEST: AtomicBool = AtomicBool::new(false);
        let Some(account) = self.account() else {
            return MusicApi::new(agent, None, &GUEST).page(target, token);
        };
        if !self.active() {
            return Err(ApiError::Cancelled.status());
        }
        match &account.access {
            Access::OAuth(oauth) if target.needs_account() => {
                DataApi::new(agent, oauth, &account.cancelled)
                    .page(target, token)
                    .map_err(ApiError::status)
            }
            Access::OAuth(_) => MusicApi::new(agent, None, &account.cancelled).page(target, token),
            Access::Cookies { jar, .. } => {
                let api = MusicApi::new(agent, Some(jar), &account.cancelled);
                self.cookie_page(&api, target, token)
            }
        }
    }

    fn cookie_page(
        &self,
        api: &MusicApi<'_>,
        target: &BrowseTarget,
        token: Option<&Continuation>,
    ) -> Result<YtmPage, YtmShelfStatus> {
        let result = api.page(target, token);
        if matches!(result, Err(YtmShelfStatus::CookiesExpired))
            || (matches!(result, Err(YtmShelfStatus::Forbidden))
                && matches!(api.account(true), Err(ApiError::CookiesExpired)))
        {
            self.expire_cookies();
            return Err(YtmShelfStatus::CookiesExpired);
        }
        result
    }

    fn mutate(&self, agent: &ureq::Agent, action: &Mutation) -> Result<(), ApiError> {
        let account = self.account().ok_or(ApiError::Denied)?;
        match &account.access {
            Access::OAuth(oauth) => DataApi::new(agent, oauth, &account.cancelled).mutate(action),
            Access::Cookies { jar, .. } => {
                let result = MusicApi::new(agent, Some(jar), &account.cancelled).mutate(action);
                if matches!(result, Err(ApiError::CookiesExpired)) {
                    self.expire_cookies();
                }
                result
            }
        }
    }

    fn visit_collection(
        &self,
        agent: &ureq::Agent,
        target: &BrowseTarget,
        mut visit: impl FnMut(YtmItem),
    ) -> Result<(), YtmShelfStatus> {
        let mut token: Option<Continuation> = None;
        let mut seen = HashSet::new();
        for _ in 0..100 {
            let page = match self.page(agent, target, token.as_ref()) {
                Ok(page) => page,
                Err(YtmShelfStatus::Empty) if token.is_none() => return Ok(()),
                Err(status) => return Err(status),
            };
            let mut next = None;
            for shelf in page.shelves {
                next = next.or(shelf.continuation);
                for item in shelf.items {
                    visit(item);
                }
            }
            let Some(next) = next else {
                return Ok(());
            };
            if !seen.insert(next.0.clone()) {
                break;
            }
            token = Some(next);
        }
        Err(YtmShelfStatus::Failed(
            "Не удалось прочитать все страницы коллекции".into(),
        ))
    }

    pub fn playlists(
        &self,
        agent: &ureq::Agent,
    ) -> Result<Vec<(String, BrowseTarget)>, YtmShelfStatus> {
        let mut lists = Vec::new();
        self.visit_collection(agent, &BrowseTarget::Library, |item| {
            if let YtmItem::Collection {
                title,
                target,
                editable: true,
                ..
            } = item
                && !lists.iter().any(|(_, existing)| existing == &target)
            {
                lists.push((title, target));
            }
        })?;
        Ok(lists)
    }

    fn snapshot(
        &self,
        agent: &ureq::Agent,
        action: &Mutation,
    ) -> Result<HashSet<String>, YtmShelfStatus> {
        match action {
            Mutation::Create(title) => Ok(self
                .playlists(agent)?
                .into_iter()
                .filter_map(|(name, target)| {
                    if &name != title {
                        return None;
                    }
                    match target {
                        BrowseTarget::Playlist(id) | BrowseTarget::DataPlaylist(id) => Some(id),
                        _ => None,
                    }
                })
                .collect()),
            Mutation::Add { playlist, video_id } => {
                let mut entries = HashSet::new();
                self.visit_collection(agent, playlist, |item| {
                    if let YtmItem::Track {
                        video_id: id,
                        occurrence: Some(occurrence),
                        ..
                    } = item
                        && &id == video_id
                    {
                        let (Occurrence::Music(key) | Occurrence::Data(key)) = occurrence;
                        entries.insert(key);
                    }
                })?;
                Ok(entries)
            }
            _ => Ok(HashSet::new()),
        }
    }

    pub fn edit(
        &self,
        agent: &ureq::Agent,
        action: &Mutation,
        previous: Option<HashSet<String>>,
    ) -> EditResult {
        edit_once(
            action,
            previous,
            || self.snapshot(agent, action),
            || self.mutate(agent, action),
        )
    }
}

fn verify_cookie_account(
    api: &MusicApi<'_>,
    jar: &CookieJar,
) -> Result<(String, bool), &'static str> {
    let account = api.account(true).map_err(|error| match error {
        ApiError::CookiesExpired => COOKIE_EXPIRED,
        ApiError::Network => "Сервис YouTube не ответил. Проверь соединение",
        ApiError::Http(429) => "YouTube ограничил запросы каталога. Попробуй позже",
        _ => "YouTube Music не подтвердил аккаунт. Проверь cookies и номер аккаунта",
    })?;
    let implicit_account = api.account(false);
    let matches_extractor =
        extractor_account_matches(jar, &account, implicit_account.as_ref().ok());
    Ok((account.name, matches_extractor))
}

fn extractor_account_matches(
    jar: &CookieJar,
    selected: &MusicAccount,
    implicit: Option<&MusicAccount>,
) -> bool {
    implicit.is_some_and(|implicit| {
        selected.same_channel(implicit)
            || (jar.uses_default_account() && selected.same_name_without_channel_id(implicit))
    })
}

fn edit_once(
    action: &Mutation,
    previous: Option<HashSet<String>>,
    mut snapshot: impl FnMut() -> Result<HashSet<String>, YtmShelfStatus>,
    mutate: impl FnOnce() -> Result<(), ApiError>,
) -> EditResult {
    let needs_check = matches!(action, Mutation::Create(_) | Mutation::Add { .. });
    let before = if needs_check {
        match snapshot() {
            Ok(before) => before,
            Err(status) => {
                return previous.map_or_else(|| EditResult::Failed(status), EditResult::Uncertain);
            }
        }
    } else {
        HashSet::new()
    };
    if let Some(previous) = previous {
        return if before.difference(&previous).next().is_some() {
            EditResult::Confirmed
        } else {
            // A late server commit can still show up after a successful read.
            EditResult::Uncertain(previous)
        };
    }
    match mutate() {
        Ok(()) => EditResult::Confirmed,
        Err(
            ApiError::Uncertain | ApiError::Network | ApiError::Invalid | ApiError::Http(500..=599),
        ) if needs_check => {
            if snapshot().is_ok_and(|after| after.difference(&before).next().is_some()) {
                EditResult::Confirmed
            } else {
                EditResult::Uncertain(before)
            }
        }
        Err(ApiError::Denied) => EditResult::Failed(YtmShelfStatus::Failed(
            "YouTube отклонил изменение. Проверь права на коллекцию".into(),
        )),
        Err(error) => EditResult::Failed(error.status()),
    }
}

pub enum EditResult {
    Confirmed,
    Uncertain(HashSet<String>),
    Failed(YtmShelfStatus),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn cookie_verification_compares_selected_and_implicit_account_and_detects_revocation() {
        use crate::core::ytm::{innertube, test_http::server};
        use serde_json::json;
        for same_account in [false, true] {
            let (base, worker) = server(4, move |index, request| match index {
                0 | 1 => {
                    let expected = (index == 0).then_some("2");
                    assert_eq!(request.header("X-Goog-AuthUser"), expected);
                    let channel = if index == 0 || same_account {
                        "UCselected"
                    } else {
                        "UCother"
                    };
                    (
                        200,
                        json!({"actions": [{"activeAccountHeaderRenderer": {
                            "accountName": {"simpleText": "Same name"}, "channelId": channel
                        }}]}),
                    )
                }
                2 => (403, json!({})),
                3 => {
                    assert!(request.target.contains("account/account_menu"));
                    (401, json!({}))
                }
                _ => unreachable!(),
            });
            let agent = innertube::agent();
            let cancel = Arc::new(AtomicBool::new(false));
            let jar = CookieJar::fixture();
            let api = MusicApi::new(&agent, Some(&jar), &cancel).at(&base);
            let (name, matches_extractor) = verify_cookie_account(&api, &jar).unwrap();
            assert_eq!(matches_extractor, same_account);
            let session = Session::SignedIn(Arc::new(Account {
                name,
                access: Access::Cookies {
                    jar: Arc::new(jar.clone()),
                    matches_extractor,
                },
                cancelled: cancel.clone(),
                cookies_expired: AtomicBool::new(false),
            }));
            assert_eq!(session.extractor_cookies().is_ok(), same_account);
            assert_eq!(
                session
                    .cookie_page(&api, &BrowseTarget::Search("a".into()), None)
                    .unwrap_err(),
                YtmShelfStatus::CookiesExpired
            );
            assert_eq!(session.extractor_cookies().err(), Some(COOKIE_EXPIRED));
            worker.join().unwrap();
        }
    }

    #[test]
    fn ambiguous_create_or_add_only_reads_on_repeat_until_the_new_id_appears() {
        for action in [
            Mutation::Create("Fixture".into()),
            Mutation::Add {
                playlist: BrowseTarget::Playlist("PLanon".into()),
                video_id: "SampleID001".into(),
            },
        ] {
            let existing = HashSet::from(["old".to_owned()]);
            let visible = HashSet::from(["old".to_owned(), "new".to_owned()]);
            let mut reads = VecDeque::from([Ok(existing.clone()), Ok(existing), Ok(visible)]);
            let mut snapshot = || reads.pop_front().unwrap();
            let first = edit_once(&action, None, &mut snapshot, || Err(ApiError::Uncertain));
            let EditResult::Uncertain(previous) = first else {
                panic!("uncertain response must retain baseline");
            };
            let second = edit_once(&action, Some(previous), &mut snapshot, || {
                panic!("duplicate write")
            });
            assert!(matches!(second, EditResult::Confirmed));
            assert!(reads.is_empty());
        }
    }
}

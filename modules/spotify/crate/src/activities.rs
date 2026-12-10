use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use cadence_host::{BlockEvent, CoreEvent, ModuleStore};
use serde::{Deserialize, Serialize};

use crate::client::is_playlist_uri;
use crate::error::SpotifyError;

const FILE: &str = "playlists.json";
const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Choice {
    uri: String,
    name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    activities: BTreeMap<String, Option<Choice>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityPlaylist {
    pub activity: String,
    pub uri: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Activities {
    store: ModuleStore,
}

fn row(activity: &str, choice: Option<&Choice>) -> ActivityPlaylist {
    ActivityPlaylist {
        activity: activity.to_owned(),
        uri: choice.map(|choice| choice.uri.clone()),
        name: choice.map(|choice| choice.name.clone()),
    }
}

fn activity_name(activity: &str) -> Result<String, SpotifyError> {
    let name = activity.trim();
    if name.is_empty() {
        Err(SpotifyError::InvalidActivity)
    } else {
        Ok(name.to_owned())
    }
}

impl Activities {
    #[must_use]
    pub fn new(store: ModuleStore) -> Self {
        Self { store }
    }

    fn load(&self) -> Result<Document, SpotifyError> {
        let document = self.store.read_json::<Document>(FILE)?.unwrap_or(Document {
            version: VERSION,
            activities: BTreeMap::new(),
        });
        if document.version > VERSION {
            return Err(SpotifyError::Version(document.version));
        }
        Ok(document)
    }

    fn save(&self, document: &Document) -> Result<(), SpotifyError> {
        self.store.write_json(FILE, document)?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<ActivityPlaylist>, SpotifyError> {
        Ok(self
            .load()?
            .activities
            .iter()
            .map(|(activity, choice)| row(activity, choice.as_ref()))
            .collect())
    }

    pub fn seen(&self, activity: &str) -> Result<(), SpotifyError> {
        let name = activity_name(activity)?;
        let mut document = self.load()?;
        if let Entry::Vacant(slot) = document.activities.entry(name) {
            slot.insert(None);
            self.save(&document)?;
        }
        Ok(())
    }

    pub fn set(
        &self,
        activity: &str,
        uri: &str,
        name: &str,
    ) -> Result<ActivityPlaylist, SpotifyError> {
        let activity = activity_name(activity)?;
        if !is_playlist_uri(uri) {
            return Err(SpotifyError::InvalidPlaylist(uri.to_owned()));
        }
        let choice = Choice {
            uri: uri.to_owned(),
            name: name.trim().to_owned(),
        };
        let mut document = self.load()?;
        document
            .activities
            .insert(activity.clone(), Some(choice.clone()));
        self.save(&document)?;
        Ok(row(&activity, Some(&choice)))
    }

    pub fn clear(&self, activity: &str) -> Result<(), SpotifyError> {
        let activity = activity_name(activity)?;
        let mut document = self.load()?;
        document.activities.insert(activity, None);
        self.save(&document)
    }

    pub fn uri_for(&self, activity: &str) -> Result<Option<String>, SpotifyError> {
        Ok(self
            .load()?
            .activities
            .get(activity.trim())
            .and_then(|choice| choice.as_ref().map(|choice| choice.uri.clone())))
    }
}

pub fn autoplay_uri(
    event: &CoreEvent,
    autoplay: bool,
    activities: &Activities,
) -> Result<Option<String>, SpotifyError> {
    let CoreEvent::Block(BlockEvent::Started { name, .. }) = event else {
        return Ok(None);
    };
    activities.seen(name)?;
    if autoplay {
        activities.uri_for(name)
    } else {
        Ok(None)
    }
}

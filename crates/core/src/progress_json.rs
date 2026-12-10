use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::document::{self, DocumentError, is_default};
use crate::planner::{BlockProgress, DayProgress, PushupSet};
use crate::time::Minutes;

pub const PROGRESS_VERSION: u32 = 1;

#[derive(Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct ProgressBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    actual_day_start: Option<Minutes>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    blocks: BTreeMap<usize, BlockProgress>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pushups: Vec<PushupSet>,
    #[serde(skip_serializing_if = "is_default")]
    alarms_raised: AlarmsRaised,
}

#[derive(Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct AlarmsRaised {
    #[serde(skip_serializing_if = "is_default")]
    day_no_longer_fits: bool,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    unconfirmed: BTreeSet<usize>,
}

pub fn parse_progress(text: &str) -> Result<DayProgress, DocumentError> {
    let body: ProgressBody = document::parse(text, PROGRESS_VERSION)?;
    Ok(DayProgress {
        actual_day_start: body.actual_day_start,
        blocks: body.blocks,
        pushups: body.pushups,
        day_no_longer_fits_raised: body.alarms_raised.day_no_longer_fits,
        unconfirmed_raised: body.alarms_raised.unconfirmed,
    })
}

pub fn serialize_progress(progress: &DayProgress) -> Result<String, DocumentError> {
    let body = ProgressBody {
        actual_day_start: progress.actual_day_start,
        blocks: progress.blocks.clone(),
        pushups: progress.pushups.clone(),
        alarms_raised: AlarmsRaised {
            day_no_longer_fits: progress.day_no_longer_fits_raised,
            unconfirmed: progress.unconfirmed_raised.clone(),
        },
    };
    document::serialize(&body, PROGRESS_VERSION)
}

//! The (single, shared) learner profile and its on-disk JSON store.
//! The PHP original kept this in SQLite; the demo is login-free, so one
//! guest profile is enough and a small JSON file keeps the binary dependency-light.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::content::{challenges_for_lesson, unit, LESSONS};

pub const MAX_HEARTS: u32 = 5;
pub const REFILL_COST: u32 = 20;

#[derive(Serialize, Deserialize, Clone)]
pub struct App {
    #[serde(skip)]
    pub data_path: PathBuf,
    pub name: String,
    pub points: u32,
    pub hearts: u32,
    pub is_pro: bool,
    pub active_course_id: Option<u32>,
    pub completed: BTreeSet<u32>,
    #[serde(skip)]
    pub flash: Option<(String, bool)>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            data_path: PathBuf::new(),
            name: "Guest learner".to_string(),
            points: 0,
            hearts: MAX_HEARTS,
            is_pro: false,
            active_course_id: Some(1),
            completed: BTreeSet::new(),
            flash: None,
        }
    }
}

impl App {
    pub fn load(path: PathBuf) -> Self {
        let mut app = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<App>(&text).ok())
            .unwrap_or_default();
        app.data_path = path;
        app
    }

    pub fn save(&self) {
        let Some(parent) = self.data_path.parent() else {
            return;
        };
        if let Err(err) = fs::create_dir_all(parent) {
            eprintln!("could not create {}: {err}", parent.display());
            return;
        }
        let json = match serde_json::to_string_pretty(self) {
            Ok(json) => json,
            Err(err) => {
                eprintln!("could not serialize progress: {err}");
                return;
            }
        };
        let tmp = self.data_path.with_extension("json.tmp");
        if let Err(err) = fs::write(&tmp, json).and_then(|_| fs::rename(&tmp, &self.data_path)) {
            eprintln!("could not write {}: {err}", self.data_path.display());
        }
    }

    pub fn take_flash(&mut self) -> Option<(String, bool)> {
        self.flash.take()
    }

    pub fn set_flash(&mut self, message: impl Into<String>, is_error: bool) {
        self.flash = Some((message.into(), is_error));
    }

    pub fn is_lesson_complete(&self, lesson_id: u32) -> bool {
        let challenges = challenges_for_lesson(lesson_id);
        !challenges.is_empty()
            && challenges.iter().all(|c| self.completed.contains(&c.id))
    }

    /// Lessons of the active course that have questions, in path order.
    fn path_lesson_ids(&self) -> Vec<u32> {
        let Some(course_id) = self.active_course_id else {
            return Vec::new();
        };
        LESSONS
            .iter()
            .filter(|l| {
                unit(l.unit_id).map(|u| u.course_id) == Some(course_id)
                    && !challenges_for_lesson(l.id).is_empty()
            })
            .map(|l| l.id)
            .collect()
    }

    /// The first unfinished lesson of the active course, in course order.
    pub fn active_lesson_id(&self) -> Option<u32> {
        self.path_lesson_ids()
            .into_iter()
            .find(|id| !self.is_lesson_complete(*id))
    }

    /// The only lesson a skip test may target: the next unfinished lesson after
    /// the current one, so passing that test moves the learner forward instead
    /// of completing a lesson they cannot reach yet.
    pub fn skip_target_id(&self) -> Option<u32> {
        let ids = self.path_lesson_ids();
        let current = ids.iter().position(|id| !self.is_lesson_complete(*id))?;
        ids[current + 1..]
            .iter()
            .copied()
            .find(|id| !self.is_lesson_complete(*id))
    }

    /// Percentage 5..=100 like the original (5% floor once started).
    pub fn lesson_progress(&self, lesson_id: u32) -> u32 {
        let challenges = challenges_for_lesson(lesson_id);
        if challenges.is_empty() {
            return 0;
        }
        let done = challenges
            .iter()
            .filter(|c| self.completed.contains(&c.id))
            .count();
        let percent = (done as f64 / challenges.len() as f64 * 100.0).round() as u32;
        percent.max(5)
    }

    /// Clears this lesson's answers so it can be played again. XP already
    /// earned is kept.
    pub fn reset_lesson(&mut self, lesson_id: u32) {
        for challenge in challenges_for_lesson(lesson_id) {
            self.completed.remove(&challenge.id);
        }
    }

    /// Marks every challenge in the lesson done and returns how many were new
    /// (used when a skip test passes).
    pub fn complete_lesson(&mut self, lesson_id: u32) -> usize {
        challenges_for_lesson(lesson_id)
            .into_iter()
            .filter(|challenge| self.completed.insert(challenge.id))
            .count()
    }

    pub fn next_challenge(&self, lesson_id: u32) -> Option<u32> {
        challenges_for_lesson(lesson_id)
            .into_iter()
            .find(|c| !self.completed.contains(&c.id))
            .map(|c| c.id)
    }

    pub fn active_course_image(&self) -> &'static str {
        self.active_course_id
            .and_then(crate::content::course)
            .map(|c| c.image)
            .unwrap_or("/assets/es.svg")
    }

}

// TODO(M4): Noch nicht verdrahtet – Timeline-Cutscenes für Story-Momente
// (Bessi-Intro, Vela-Sichtungen, Endings).
use amigo_engine::amigo_core::timeline::{PlaybackState, Timeline, TimelinePlayer};

/// Cutscene-Manager: Lädt und spielt Timelines für Story-Momente.
pub struct CutsceneManager {
    player: TimelinePlayer,
    /// ID der aktuell laufenden Cutscene (für State-Rückkehr).
    active_id: Option<String>,
}

/// Cutscene-Typen mit erwarteter Dauer und Skippability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutsceneType {
    /// Akt-Übergang (15–30s, skippable nach 3s).
    ActTransition,
    /// Boss-Intro (8–12s, skippable).
    BossIntro,
    /// Welt-Intro (5–8s, skippable).
    WorldIntro,
    /// Finale (60s+, nicht skippable).
    Finale,
}

impl Default for CutsceneManager {
    fn default() -> Self {
        Self::new()
    }
}

impl CutsceneManager {
    pub fn new() -> Self {
        Self {
            player: TimelinePlayer::new(),
            active_id: None,
        }
    }

    /// Startet eine Cutscene mit der gegebenen Timeline.
    pub fn play(&mut self, id: &str, timeline: Timeline) {
        self.active_id = Some(id.to_string());
        self.player.play(timeline);
    }

    /// Update pro Frame. Gibt `true` zurück wenn die Cutscene fertig ist.
    pub fn update(&mut self, dt: f32) -> bool {
        let (state, _events) = self.player.update(dt);
        if state == PlaybackState::Finished {
            self.active_id = None;
            true
        } else {
            false
        }
    }

    /// Skip-Versuch (respektiert Timeline.skippable).
    pub fn try_skip(&mut self) {
        self.player.skip();
    }

    /// Dialog-Fortschritt melden (für WaitingForDialogue-State).
    pub fn advance_dialogue(&mut self) {
        self.player.on_dialogue_complete();
    }

    pub fn is_playing(&self) -> bool {
        self.active_id.is_some()
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active_id.as_deref()
    }

    pub fn playback_state(&self) -> PlaybackState {
        self.player.state()
    }
}
